//! The reader's Bible reading plans: which books the reader is reading
//! through, and which of their chapters are done.
//!
//! They live in `progress.db` so the progress sync carries them between
//! devices. Each plan and each completed chapter is its own row with a
//! revision (`updated_epoch`) and a tombstone (`deleted`), so
//! [`merge_reading_plans`] merges them one by one: a chapter read on the
//! phone and another read on the laptop are both kept, while undoing a
//! chapter or removing a plan carries over as a newer tombstone.
//!
//! Books are the reader's own 0-based index into its 66-book list
//! (Genesis = 0, Matthew = 39), stored as the app gives them.

use rusqlite::{Connection, params};

use crate::bible::Bible;

/// One reading plan: a book and its completed chapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadingPlan {
    /// The reader's 0-based book index.
    pub book: u8,
    /// Completed chapters in chapter order, each with when it was completed
    /// (Unix seconds), or `None` when that is not known.
    pub chapters: Vec<(u16, Option<i64>)>,
}

/// Create the reading-plan tables in `schema` when missing.
pub(crate) fn ensure_reading_plan_tables(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.reading_plans(
            book          INTEGER PRIMARY KEY,
            added_epoch   INTEGER NOT NULL,
            updated_epoch INTEGER NOT NULL,
            deleted       INTEGER NOT NULL DEFAULT 0
         );
         CREATE TABLE IF NOT EXISTS {schema}.reading_plan_chapters(
            book            INTEGER NOT NULL,
            chapter         INTEGER NOT NULL,
            completed_epoch INTEGER,
            updated_epoch   INTEGER NOT NULL,
            deleted         INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (book, chapter)
         );"
    ))
}

/// Merge the attached `sync` schema's reading plans into `progress`: the
/// newer revision of each row wins, and a tombstone wins a tie.
pub(crate) fn merge_reading_plans(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "INSERT INTO progress.reading_plans(book, added_epoch, updated_epoch, deleted)
         SELECT book, added_epoch, updated_epoch, deleted
         FROM sync.reading_plans WHERE true
         ON CONFLICT(book) DO UPDATE SET
            added_epoch=excluded.added_epoch,
            updated_epoch=excluded.updated_epoch,
            deleted=excluded.deleted
         WHERE excluded.updated_epoch > progress.reading_plans.updated_epoch
            OR (excluded.updated_epoch = progress.reading_plans.updated_epoch
                AND excluded.deleted > progress.reading_plans.deleted);

         INSERT INTO progress.reading_plan_chapters(
             book, chapter, completed_epoch, updated_epoch, deleted)
         SELECT book, chapter, completed_epoch, updated_epoch, deleted
         FROM sync.reading_plan_chapters WHERE true
         ON CONFLICT(book, chapter) DO UPDATE SET
            completed_epoch=excluded.completed_epoch,
            updated_epoch=excluded.updated_epoch,
            deleted=excluded.deleted
         WHERE excluded.updated_epoch > progress.reading_plan_chapters.updated_epoch
            OR (excluded.updated_epoch = progress.reading_plan_chapters.updated_epoch
                AND excluded.deleted > progress.reading_plan_chapters.deleted);",
    )
}

/// Every plan not removed, oldest first, with its completed chapters.
pub fn reading_plans(db: &Connection) -> rusqlite::Result<Vec<ReadingPlan>> {
    let mut plans: Vec<ReadingPlan> = db
        .prepare(
            "SELECT book FROM progress.reading_plans
             WHERE deleted = 0 ORDER BY added_epoch, book",
        )?
        .query_map([], |row| {
            Ok(ReadingPlan {
                book: row.get(0)?,
                chapters: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut stmt = db.prepare(
        "SELECT chapter, completed_epoch FROM progress.reading_plan_chapters
         WHERE book = ?1 AND deleted = 0 ORDER BY chapter",
    )?;
    for plan in &mut plans {
        plan.chapters = stmt
            .query_map([plan.book], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
    }
    Ok(plans)
}

// Each write advances the row's revision past the one it replaces, even
// within one wall-clock second, so a later change always wins the merge.

fn write_plan(db: &Connection, book: u8, deleted: bool, now: i64) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO progress.reading_plans(book, added_epoch, updated_epoch, deleted)
         VALUES (?1, ?2, ?2, ?3)
         ON CONFLICT(book) DO UPDATE SET
            added_epoch=CASE WHEN progress.reading_plans.deleted = 1 AND excluded.deleted = 0
                             THEN excluded.added_epoch
                             ELSE progress.reading_plans.added_epoch END,
            deleted=excluded.deleted,
            updated_epoch=MAX(excluded.updated_epoch, progress.reading_plans.updated_epoch + 1)",
        params![book, now, deleted],
    )?;
    Ok(())
}

fn write_chapter(
    db: &Connection,
    book: u8,
    chapter: u16,
    completed_epoch: Option<i64>,
    deleted: bool,
    now: i64,
) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO progress.reading_plan_chapters(
             book, chapter, completed_epoch, updated_epoch, deleted)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(book, chapter) DO UPDATE SET
            completed_epoch=excluded.completed_epoch,
            deleted=excluded.deleted,
            updated_epoch=MAX(
                excluded.updated_epoch,
                progress.reading_plan_chapters.updated_epoch + 1
            )",
        params![book, chapter, completed_epoch, now, deleted],
    )?;
    Ok(())
}

/// Tombstone the live chapters of `book` from `from` on.
fn clear_chapters_from(db: &Connection, book: u8, from: u16, now: i64) -> rusqlite::Result<()> {
    let live: Vec<u16> = db
        .prepare(
            "SELECT chapter FROM progress.reading_plan_chapters
             WHERE book = ?1 AND chapter >= ?2 AND deleted = 0",
        )?
        .query_map(params![book, from], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for chapter in live {
        write_chapter(db, book, chapter, None, true, now)?;
    }
    Ok(())
}

fn plan_is_live(db: &Connection, book: u8) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM progress.reading_plans WHERE book = ?1 AND deleted = 0)",
        [book],
        |row| row.get(0),
    )
}

fn in_transaction<T>(
    db: &Connection,
    body: impl FnOnce() -> rusqlite::Result<T>,
) -> rusqlite::Result<T> {
    db.execute_batch("SAVEPOINT reading_plans")?;
    match body() {
        Ok(value) => {
            db.execute_batch("RELEASE reading_plans")?;
            Ok(value)
        }
        Err(error) => {
            let _ = db.execute_batch("ROLLBACK TO reading_plans; RELEASE reading_plans");
            Err(error)
        }
    }
}

/// Start a plan for `book`. A new plan starts with no chapters read, even
/// where an earlier, removed plan for the book had some. Adding a plan that
/// is already there changes nothing.
pub fn add_reading_plan(db: &Connection, book: u8, now: i64) -> rusqlite::Result<()> {
    in_transaction(db, || {
        if plan_is_live(db, book)? {
            return Ok(());
        }
        clear_chapters_from(db, book, 0, now)?;
        write_plan(db, book, false, now)
    })
}

/// Remove the plan for `book` and forget its chapters.
pub fn remove_reading_plan(db: &Connection, book: u8, now: i64) -> rusqlite::Result<()> {
    in_transaction(db, || {
        clear_chapters_from(db, book, 0, now)?;
        write_plan(db, book, true, now)
    })
}

/// Mark `chapter` of `book` read at `completed_epoch`.
pub fn complete_reading_chapter(
    db: &Connection,
    book: u8,
    chapter: u16,
    completed_epoch: i64,
    now: i64,
) -> rusqlite::Result<()> {
    write_chapter(db, book, chapter, Some(completed_epoch), false, now)
}

/// Make `next` the next chapter to read in `book`: every chapter before it
/// counts as read (keeping completion times already known) and none from it
/// on does. One past the book's last chapter marks the whole book read.
pub fn set_reading_plan_next(
    db: &Connection,
    book: u8,
    next: u16,
    now: i64,
) -> rusqlite::Result<()> {
    in_transaction(db, || {
        clear_chapters_from(db, book, next, now)?;
        for chapter in 1..next {
            db.execute(
                "INSERT INTO progress.reading_plan_chapters(
                     book, chapter, completed_epoch, updated_epoch, deleted)
                 VALUES (?1, ?2, NULL, ?3, 0)
                 ON CONFLICT(book, chapter) DO UPDATE SET
                    completed_epoch=NULL, deleted=0,
                    updated_epoch=MAX(
                        excluded.updated_epoch,
                        progress.reading_plan_chapters.updated_epoch + 1
                    )
                 WHERE progress.reading_plan_chapters.deleted = 1",
                params![book, chapter, now],
            )?;
        }
        Ok(())
    })
}

/// Bring in plans kept outside `progress.db` by an older app version. Only
/// what is missing is added: a plan or chapter already here, removed or not,
/// is left as it is, so importing twice changes nothing.
pub fn import_reading_plans(
    db: &Connection,
    plans: &[ReadingPlan],
    now: i64,
) -> rusqlite::Result<()> {
    in_transaction(db, || {
        for plan in plans {
            db.execute(
                "INSERT INTO progress.reading_plans(book, added_epoch, updated_epoch, deleted)
                 VALUES (?1, ?2, ?2, 0) ON CONFLICT(book) DO NOTHING",
                params![plan.book, now],
            )?;
            if !plan_is_live(db, plan.book)? {
                continue;
            }
            for &(chapter, completed_epoch) in &plan.chapters {
                db.execute(
                    "INSERT INTO progress.reading_plan_chapters(
                         book, chapter, completed_epoch, updated_epoch, deleted)
                     VALUES (?1, ?2, ?3, ?4, 0) ON CONFLICT(book, chapter) DO NOTHING",
                    params![plan.book, chapter, completed_epoch, now],
                )?;
            }
        }
        Ok(())
    })
}

impl Bible {
    /// See [`reading_plans`].
    pub fn reading_plans(&self) -> rusqlite::Result<Vec<ReadingPlan>> {
        reading_plans(self.conn())
    }

    /// See [`add_reading_plan`].
    pub fn add_reading_plan(&self, book: u8, now: i64) -> rusqlite::Result<()> {
        add_reading_plan(self.conn(), book, now)
    }

    /// See [`remove_reading_plan`].
    pub fn remove_reading_plan(&self, book: u8, now: i64) -> rusqlite::Result<()> {
        remove_reading_plan(self.conn(), book, now)
    }

    /// See [`complete_reading_chapter`].
    pub fn complete_reading_chapter(
        &self,
        book: u8,
        chapter: u16,
        completed_epoch: i64,
        now: i64,
    ) -> rusqlite::Result<()> {
        complete_reading_chapter(self.conn(), book, chapter, completed_epoch, now)
    }

    /// See [`set_reading_plan_next`].
    pub fn set_reading_plan_next(&self, book: u8, next: u16, now: i64) -> rusqlite::Result<()> {
        set_reading_plan_next(self.conn(), book, next, now)
    }

    /// See [`import_reading_plans`].
    pub fn import_reading_plans(&self, plans: &[ReadingPlan], now: i64) -> rusqlite::Result<()> {
        import_reading_plans(self.conn(), plans, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress_sync::merge_progress_files;

    fn progress_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("ATTACH DATABASE ':memory:' AS progress")
            .unwrap();
        ensure_reading_plan_tables(&db, "progress").unwrap();
        db
    }

    fn plan(book: u8, chapters: &[(u16, Option<i64>)]) -> ReadingPlan {
        ReadingPlan {
            book,
            chapters: chapters.to_vec(),
        }
    }

    #[test]
    fn plans_record_completed_chapters() {
        let db = progress_db();
        add_reading_plan(&db, 39, 10).unwrap();
        add_reading_plan(&db, 0, 11).unwrap();
        complete_reading_chapter(&db, 0, 2, 50, 12).unwrap();
        complete_reading_chapter(&db, 0, 1, 40, 12).unwrap();
        assert_eq!(
            reading_plans(&db).unwrap(),
            vec![plan(39, &[]), plan(0, &[(1, Some(40)), (2, Some(50))])]
        );
    }

    #[test]
    fn set_next_keeps_known_times_and_drops_later_chapters() {
        let db = progress_db();
        add_reading_plan(&db, 0, 10).unwrap();
        complete_reading_chapter(&db, 0, 2, 20, 10).unwrap();
        complete_reading_chapter(&db, 0, 5, 30, 10).unwrap();
        set_reading_plan_next(&db, 0, 4, 11).unwrap();
        assert_eq!(
            reading_plans(&db).unwrap(),
            vec![plan(0, &[(1, None), (2, Some(20)), (3, None)])]
        );
    }

    #[test]
    fn a_removed_plan_starts_afresh_when_added_again() {
        let db = progress_db();
        add_reading_plan(&db, 0, 10).unwrap();
        complete_reading_chapter(&db, 0, 1, 10, 10).unwrap();
        remove_reading_plan(&db, 0, 10).unwrap();
        assert!(reading_plans(&db).unwrap().is_empty());
        add_reading_plan(&db, 0, 10).unwrap();
        assert_eq!(reading_plans(&db).unwrap(), vec![plan(0, &[])]);
    }

    #[test]
    fn import_adds_only_what_is_missing() {
        let db = progress_db();
        add_reading_plan(&db, 0, 10).unwrap();
        complete_reading_chapter(&db, 0, 1, 15, 10).unwrap();
        add_reading_plan(&db, 1, 10).unwrap();
        remove_reading_plan(&db, 1, 11).unwrap();
        import_reading_plans(
            &db,
            &[
                plan(0, &[(1, Some(99)), (2, None)]),
                plan(1, &[(1, None)]),
                plan(2, &[(3, Some(7))]),
            ],
            20,
        )
        .unwrap();
        assert_eq!(
            reading_plans(&db).unwrap(),
            vec![
                plan(0, &[(1, Some(15)), (2, None)]),
                plan(2, &[(3, Some(7))])
            ]
        );
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("haqor-reading-plans-{name}-{}", std::process::id()))
    }

    /// Two devices' progress files, as the sync server merges them.
    fn device_file(path: &std::path::Path, edit: impl FnOnce(&Connection)) {
        let _ = std::fs::remove_file(path);
        let db = Connection::open_in_memory().unwrap();
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [path.to_string_lossy().as_ref()],
        )
        .unwrap();
        crate::tutor::init_progress_schema(&db).unwrap();
        edit(&db);
    }

    fn read_file(path: &std::path::Path) -> Vec<ReadingPlan> {
        let db = Connection::open_in_memory().unwrap();
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [path.to_string_lossy().as_ref()],
        )
        .unwrap();
        reading_plans(&db).unwrap()
    }

    #[test]
    fn chapters_read_on_two_devices_both_sync() {
        let phone = temp_path("phone.db");
        let laptop = temp_path("laptop.db");
        device_file(&phone, |db| {
            add_reading_plan(db, 0, 100).unwrap();
            complete_reading_chapter(db, 0, 1, 110, 110).unwrap();
            complete_reading_chapter(db, 0, 2, 120, 120).unwrap();
            add_reading_plan(db, 18, 130).unwrap();
        });
        device_file(&laptop, |db| {
            add_reading_plan(db, 0, 100).unwrap();
            complete_reading_chapter(db, 0, 3, 125, 125).unwrap();
        });
        merge_progress_files(&laptop, &phone).unwrap();
        assert_eq!(
            read_file(&laptop),
            vec![
                plan(0, &[(1, Some(110)), (2, Some(120)), (3, Some(125))]),
                plan(18, &[]),
            ]
        );
        let _ = std::fs::remove_file(&phone);
        let _ = std::fs::remove_file(&laptop);
    }

    #[test]
    fn a_later_removal_or_undo_wins_the_merge() {
        let canonical = temp_path("canonical.db");
        let incoming = temp_path("incoming.db");
        device_file(&canonical, |db| {
            add_reading_plan(db, 0, 100).unwrap();
            add_reading_plan(db, 1, 100).unwrap();
            complete_reading_chapter(db, 0, 1, 100, 100).unwrap();
            complete_reading_chapter(db, 0, 2, 100, 100).unwrap();
            complete_reading_chapter(db, 1, 1, 100, 100).unwrap();
        });
        // The other device saw the same state, then undid chapter 2 and
        // removed the second plan.
        std::fs::copy(&canonical, &incoming).unwrap();
        let db = Connection::open_in_memory().unwrap();
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [incoming.to_string_lossy().as_ref()],
        )
        .unwrap();
        set_reading_plan_next(&db, 0, 2, 200).unwrap();
        remove_reading_plan(&db, 1, 200).unwrap();
        drop(db);
        merge_progress_files(&canonical, &incoming).unwrap();
        assert_eq!(read_file(&canonical), vec![plan(0, &[(1, Some(100))])]);
        let _ = std::fs::remove_file(&canonical);
        let _ = std::fs::remove_file(&incoming);
    }
}
