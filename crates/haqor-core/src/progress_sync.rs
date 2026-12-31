//! Snapshot and merge support for a learner's writable `progress.db`.
//!
//! The corpus databases are identical, read-only app assets.  Only the small
//! progress database is synchronised.  A merge is deliberately monotonic: a
//! card state with the most recently recorded review wins, while one-time
//! concepts and activity records are unioned.  This lets two devices make
//! progress offline and converge when they next meet the LAN server.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::Connection;

use crate::tutor::{GlossOverride, IssueReport, LexiconEntryOverride, init_progress_schema};

/// SQLite's file header. Checking it before attaching keeps a bad HTTP body
/// from becoming an opaque "file is not a database" error later on.
pub const SQLITE_HEADER: &[u8] = b"SQLite format 3\0";

/// `meta` key holding the epoch of the last tutor reset (see
/// [`crate::tutor::Bible::reset_tutor`]). A merge drops tutor rows last
/// touched before it, so a reset is not undone by a device (or the server)
/// that still holds the old progress.
pub(crate) const TUTOR_RESET_KEY: &str = "tutor.reset_epoch";

/// The reset epoch recorded in `schema`'s `meta`; 0 if it was never reset.
pub(crate) fn reset_epoch(db: &Connection, schema: &str) -> rusqlite::Result<i64> {
    use rusqlite::OptionalExtension;
    Ok(db
        .query_row(
            &format!("SELECT CAST(value AS INTEGER) FROM {schema}.meta WHERE key = ?1"),
            [TUTOR_RESET_KEY],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(0))
}

/// Apply the newest tutor reset to both sides of a merge: rows last updated
/// before it are removed, and the running `intro.*` counters of a side that
/// predates it are dropped along with them (they cannot be dated).
fn apply_tutor_reset(db: &Connection) -> rusqlite::Result<()> {
    let local = reset_epoch(db, "progress")?;
    let remote = reset_epoch(db, "sync")?;
    let reset = local.max(remote);
    if reset == 0 {
        return Ok(());
    }
    for schema in ["progress", "sync"] {
        db.execute_batch(&format!(
            "DELETE FROM {schema}.glyph_srs WHERE updated_epoch < {reset};
             DELETE FROM {schema}.word_srs WHERE updated_epoch < {reset};
             DELETE FROM {schema}.form_srs WHERE updated_epoch < {reset};
             DELETE FROM {schema}.suffix_srs WHERE updated_epoch < {reset};
             DELETE FROM {schema}.concepts_seen WHERE introduced_epoch < {reset};
             DELETE FROM {schema}.concepts_unlocked WHERE unlocked_epoch < {reset};
             DELETE FROM {schema}.marks_seen WHERE introduced_epoch < {reset};
             DELETE FROM {schema}.reviews WHERE epoch < {reset};"
        ))?;
    }
    for (schema, side) in [("progress", local), ("sync", remote)] {
        if side < reset {
            db.execute_batch(&format!(
                "DELETE FROM {schema}.meta WHERE key IN ('intro.letters', 'intro.words')"
            ))?;
        }
    }
    if local < reset {
        // The verse readability cache was built from the rows just dropped.
        db.execute_batch("DELETE FROM progress.meta WHERE key = 'readability_progress_v'")?;
    }
    db.execute(
        "INSERT INTO progress.meta(key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        rusqlite::params![TUTOR_RESET_KEY, reset.to_string()],
    )?;
    Ok(())
}

/// Write a transactionally consistent copy of the attached `progress` schema
/// to `destination`. `destination` must not already exist.
pub fn export_progress_snapshot(db: &Connection, destination: &Path) -> rusqlite::Result<()> {
    db.execute(
        "VACUUM progress INTO ?1",
        [destination.to_string_lossy().as_ref()],
    )?;
    Ok(())
}

/// Merge a progress snapshot into the already-attached `progress` schema.
///
/// The supplied file is opened read/write only long enough to add a harmless
/// migration column for snapshots made by older app versions. Callers normally
/// pass a private temporary file received from the sync server.
pub fn merge_progress_snapshot(db: &Connection, snapshot: &Path) -> rusqlite::Result<()> {
    db.execute(
        "ATTACH DATABASE ?1 AS sync",
        [snapshot.to_string_lossy().as_ref()],
    )?;
    let result = merge_attached_snapshot(db);
    let detach = db.execute_batch("DETACH DATABASE sync");
    result.and(detach)
}

/// Merge `incoming` into a canonical on-disk progress database. Used by the
/// LAN server; it creates and migrates the canonical database on first use.
pub fn merge_progress_files(canonical: &Path, incoming: &Path) -> rusqlite::Result<()> {
    let db = Connection::open_in_memory()?;
    db.execute(
        "ATTACH DATABASE ?1 AS progress",
        [canonical.to_string_lossy().as_ref()],
    )?;
    init_progress_schema(&db)?;
    merge_progress_snapshot(&db, incoming)
}

pub(crate) fn has_column(
    db: &Connection,
    schema: &str,
    table: &str,
    column: &str,
) -> rusqlite::Result<bool> {
    let mut stmt = db.prepare(&format!("PRAGMA {schema}.table_info({table})"))?;
    stmt.query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map(|columns| columns.iter().any(|name| name == column))
}

fn ensure_updated_epochs(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    for table in ["glyph_srs", "word_srs", "form_srs", "suffix_srs"] {
        if !has_column(db, schema, table, "updated_epoch")? {
            db.execute_batch(&format!(
                "ALTER TABLE {schema}.{table} ADD COLUMN updated_epoch INTEGER NOT NULL DEFAULT 0"
            ))?;
        }
    }
    Ok(())
}

fn ensure_gloss_overrides(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.gloss_overrides(
            surface TEXT PRIMARY KEY,
            gloss TEXT NOT NULL,
            note TEXT NOT NULL DEFAULT '',
            updated_epoch INTEGER NOT NULL,
            deleted INTEGER NOT NULL DEFAULT 0
        )"
    ))?;
    if !has_column(db, schema, "gloss_overrides", "deleted")? {
        db.execute_batch(&format!(
            "ALTER TABLE {schema}.gloss_overrides \
             ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0"
        ))?;
    }
    Ok(())
}

fn ensure_issue_reports(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.issue_reports(
            id            TEXT PRIMARY KEY,
            report_type   TEXT NOT NULL,
            note          TEXT NOT NULL,
            context_json  TEXT NOT NULL,
            created_epoch INTEGER NOT NULL,
            updated_epoch INTEGER NOT NULL,
            deleted       INTEGER NOT NULL DEFAULT 0
        )"
    ))?;
    if !has_column(db, schema, "issue_reports", "deleted")? {
        db.execute_batch(&format!(
            "ALTER TABLE {schema}.issue_reports \
             ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0"
        ))?;
    }
    Ok(())
}

fn ensure_lexicon_reviews(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.lexicon_reviews(
            id            TEXT PRIMARY KEY,
            entry_id      TEXT NOT NULL,
            entry_kind    TEXT NOT NULL,
            source_hash   TEXT NOT NULL,
            target_kind   TEXT NOT NULL,
            target_key    TEXT NOT NULL DEFAULT '',
            note          TEXT NOT NULL DEFAULT '',
            approved      INTEGER NOT NULL DEFAULT 0,
            created_epoch INTEGER NOT NULL,
            updated_epoch INTEGER NOT NULL,
            handled       INTEGER NOT NULL DEFAULT 0,
            deleted       INTEGER NOT NULL DEFAULT 0
        )"
    ))?;
    if !has_column(db, schema, "lexicon_reviews", "handled")? {
        db.execute_batch(&format!(
            "ALTER TABLE {schema}.lexicon_reviews ADD COLUMN handled INTEGER NOT NULL DEFAULT 0"
        ))?;
    }
    Ok(())
}

fn ensure_lexicon_entry_overrides(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.lexicon_entry_overrides(
            surface       TEXT PRIMARY KEY,
            root          TEXT NOT NULL DEFAULT '',
            gloss         TEXT NOT NULL,
            reader_gloss  TEXT NOT NULL DEFAULT '',
            updated_epoch INTEGER NOT NULL
        )"
    ))?;
    if !has_column(db, schema, "lexicon_entry_overrides", "reader_gloss")? {
        db.execute_batch(&format!(
            "ALTER TABLE {schema}.lexicon_entry_overrides \
             ADD COLUMN reader_gloss TEXT NOT NULL DEFAULT ''"
        ))?;
    }
    Ok(())
}

fn ensure_study_state(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.study_state(
            id                  INTEGER PRIMARY KEY CHECK (id = 1),
            workspaces_json     TEXT    NOT NULL,
            active_workspace_id TEXT,
            updated_epoch       INTEGER NOT NULL
        )"
    ))
}

fn ensure_commentary_notes(db: &Connection, schema: &str) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS {schema}.commentary_notes(
            id            TEXT    PRIMARY KEY,
            note_json     TEXT    NOT NULL,
            updated_epoch INTEGER NOT NULL,
            deleted       INTEGER NOT NULL DEFAULT 0
        )"
    ))
}

/// Tables of documents the app owns, each merged by its revision alone.
const REVISION_TABLES: [&str; 2] = ["presiding_services", "diary_records"];

fn merge_attached_snapshot(db: &Connection) -> rusqlite::Result<()> {
    // Presiding stores a whole template or dated meeting per id. Revisions
    // sort by fixed-width UTC microseconds then a per-edit random suffix.
    // An empty document is a retained deletion, not an absent record.
    // The diary (own duties, talk notes) keeps its records the same way.
    for schema in ["progress", "sync"] {
        for table in REVISION_TABLES {
            db.execute_batch(&format!(
                "CREATE TABLE IF NOT EXISTS {schema}.{table}(
                    id TEXT PRIMARY KEY, revision TEXT NOT NULL, document TEXT NOT NULL
                )"
            ))?;
        }
    }
    ensure_updated_epochs(db, "progress")?;
    ensure_updated_epochs(db, "sync")?;
    ensure_gloss_overrides(db, "progress")?;
    ensure_gloss_overrides(db, "sync")?;
    ensure_lexicon_entry_overrides(db, "progress")?;
    ensure_lexicon_entry_overrides(db, "sync")?;
    ensure_issue_reports(db, "progress")?;
    ensure_issue_reports(db, "sync")?;
    ensure_lexicon_reviews(db, "progress")?;
    ensure_lexicon_reviews(db, "sync")?;
    ensure_study_state(db, "progress")?;
    ensure_study_state(db, "sync")?;
    ensure_commentary_notes(db, "progress")?;
    ensure_commentary_notes(db, "sync")?;
    crate::memorise::ensure_memory_tables(db, "progress")?;
    crate::memorise::ensure_memory_tables(db, "sync")?;
    crate::reading_plans::ensure_reading_plan_tables(db, "progress")?;
    crate::reading_plans::ensure_reading_plan_tables(db, "sync")?;
    db.execute_batch("BEGIN IMMEDIATE")?;
    let result = (|| {
        apply_tutor_reset(db)?;
        // `updated_epoch` is the normal conflict resolution key. The `reps`
        // fallback keeps older snapshots useful, even though they predate the
        // timestamp column.
        db.execute_batch(
            "INSERT INTO progress.glyph_srs(
                 glyph, ease, interval_days, due_epoch, reps, lapses,
                 introduced_epoch, last_grade, updated_epoch)
             SELECT glyph, ease, interval_days, due_epoch, reps, lapses,
                    introduced_epoch, last_grade, updated_epoch
             FROM sync.glyph_srs WHERE true
             ON CONFLICT(glyph) DO UPDATE SET
                ease=excluded.ease, interval_days=excluded.interval_days,
                due_epoch=excluded.due_epoch, reps=excluded.reps,
                lapses=excluded.lapses, last_grade=excluded.last_grade,
                updated_epoch=excluded.updated_epoch
             WHERE excluded.updated_epoch > progress.glyph_srs.updated_epoch
                OR (excluded.updated_epoch = progress.glyph_srs.updated_epoch
                    AND excluded.reps > progress.glyph_srs.reps);

             INSERT INTO progress.word_srs(
                 surface, surface_id, ease, interval_days, due_epoch, reps,
                 lapses, introduced_epoch, last_grade, updated_epoch)
             SELECT surface, surface_id, ease, interval_days, due_epoch, reps,
                    lapses, introduced_epoch, last_grade, updated_epoch
             FROM sync.word_srs WHERE true
             ON CONFLICT(surface) DO UPDATE SET
                surface_id=excluded.surface_id, ease=excluded.ease,
                interval_days=excluded.interval_days, due_epoch=excluded.due_epoch,
                reps=excluded.reps, lapses=excluded.lapses,
                last_grade=excluded.last_grade, updated_epoch=excluded.updated_epoch
             WHERE excluded.updated_epoch > progress.word_srs.updated_epoch
                OR (excluded.updated_epoch = progress.word_srs.updated_epoch
                    AND excluded.reps > progress.word_srs.reps);

             INSERT INTO progress.form_srs(
                 surface, surface_id, ease, interval_days, due_epoch, reps,
                 lapses, introduced_epoch, last_grade, updated_epoch)
             SELECT surface, surface_id, ease, interval_days, due_epoch, reps,
                    lapses, introduced_epoch, last_grade, updated_epoch
             FROM sync.form_srs WHERE true
             ON CONFLICT(surface) DO UPDATE SET
                surface_id=excluded.surface_id, ease=excluded.ease,
                interval_days=excluded.interval_days, due_epoch=excluded.due_epoch,
                reps=excluded.reps, lapses=excluded.lapses,
                last_grade=excluded.last_grade, updated_epoch=excluded.updated_epoch
             WHERE excluded.updated_epoch > progress.form_srs.updated_epoch
                OR (excluded.updated_epoch = progress.form_srs.updated_epoch
                    AND excluded.reps > progress.form_srs.reps);

             INSERT INTO progress.suffix_srs(
                 key, ease, interval_days, due_epoch, reps, lapses,
                 introduced_epoch, last_grade, updated_epoch)
             SELECT key, ease, interval_days, due_epoch, reps, lapses,
                    introduced_epoch, last_grade, updated_epoch
             FROM sync.suffix_srs WHERE true
             ON CONFLICT(key) DO UPDATE SET
                ease=excluded.ease, interval_days=excluded.interval_days,
                due_epoch=excluded.due_epoch, reps=excluded.reps,
                lapses=excluded.lapses, last_grade=excluded.last_grade,
                updated_epoch=excluded.updated_epoch
             WHERE excluded.updated_epoch > progress.suffix_srs.updated_epoch
                OR (excluded.updated_epoch = progress.suffix_srs.updated_epoch
                    AND excluded.reps > progress.suffix_srs.reps);

             INSERT INTO progress.concepts_seen(concept, introduced_epoch)
             SELECT concept, introduced_epoch FROM sync.concepts_seen WHERE true
             ON CONFLICT(concept) DO UPDATE SET introduced_epoch=MIN(
                progress.concepts_seen.introduced_epoch, excluded.introduced_epoch);
             INSERT INTO progress.concepts_unlocked(concept, unlocked_epoch)
             SELECT concept, unlocked_epoch FROM sync.concepts_unlocked WHERE true
             ON CONFLICT(concept) DO UPDATE SET unlocked_epoch=MIN(
                progress.concepts_unlocked.unlocked_epoch, excluded.unlocked_epoch);
             INSERT INTO progress.marks_seen(mark, introduced_epoch)
             SELECT mark, introduced_epoch FROM sync.marks_seen WHERE true
             ON CONFLICT(mark) DO UPDATE SET introduced_epoch=MIN(
                progress.marks_seen.introduced_epoch, excluded.introduced_epoch);

             INSERT INTO progress.reviews(epoch, day, track, grade)
             SELECT r.epoch, r.day, r.track, r.grade FROM sync.reviews r
             WHERE NOT EXISTS (
                SELECT 1 FROM progress.reviews p WHERE p.epoch=r.epoch
                  AND p.day=r.day AND p.track=r.track AND p.grade=r.grade);

             INSERT INTO progress.meta(key, value)
             SELECT key, value FROM sync.meta WHERE key IN ('intro.letters', 'intro.words')
             ON CONFLICT(key) DO UPDATE SET value=MAX(
                CAST(progress.meta.value AS INTEGER), CAST(excluded.value AS INTEGER));",
        )?;
        db.execute_batch(
            "INSERT INTO progress.gloss_overrides(
                 surface, gloss, note, updated_epoch, deleted)
             SELECT surface, gloss, note, updated_epoch, deleted
             FROM sync.gloss_overrides WHERE true
             ON CONFLICT(surface) DO UPDATE SET
                gloss=excluded.gloss, note=excluded.note,
                updated_epoch=excluded.updated_epoch, deleted=excluded.deleted
             WHERE excluded.updated_epoch > progress.gloss_overrides.updated_epoch;",
        )?;
        db.execute_batch(
            "INSERT INTO progress.issue_reports(
                 id, report_type, note, context_json, created_epoch, updated_epoch, deleted)
             SELECT id, report_type, note, context_json, created_epoch, updated_epoch, deleted
             FROM sync.issue_reports WHERE true
             ON CONFLICT(id) DO UPDATE SET
                report_type=excluded.report_type, note=excluded.note,
                context_json=excluded.context_json,
                created_epoch=MIN(
                    progress.issue_reports.created_epoch,
                    excluded.created_epoch
                ),
                updated_epoch=excluded.updated_epoch,
                deleted=excluded.deleted
             WHERE excluded.updated_epoch > progress.issue_reports.updated_epoch
                OR (excluded.updated_epoch = progress.issue_reports.updated_epoch
                    AND excluded.deleted > progress.issue_reports.deleted);",
        )?;
        db.execute_batch(
            "INSERT INTO progress.lexicon_reviews(
                 id, entry_id, entry_kind, source_hash, target_kind, target_key,
                 note, approved, created_epoch, updated_epoch, handled, deleted)
             SELECT id, entry_id, entry_kind, source_hash, target_kind, target_key,
                    note, approved, created_epoch, updated_epoch, handled, deleted
             FROM sync.lexicon_reviews WHERE true
             ON CONFLICT(id) DO UPDATE SET
                entry_id=excluded.entry_id, entry_kind=excluded.entry_kind,
                source_hash=excluded.source_hash, target_kind=excluded.target_kind,
                target_key=excluded.target_key, note=excluded.note,
                approved=excluded.approved,
                created_epoch=MIN(progress.lexicon_reviews.created_epoch,
                                  excluded.created_epoch),
                updated_epoch=excluded.updated_epoch, handled=excluded.handled,
                deleted=excluded.deleted
             WHERE excluded.updated_epoch > progress.lexicon_reviews.updated_epoch
                OR (excluded.updated_epoch = progress.lexicon_reviews.updated_epoch
                    AND (excluded.deleted > progress.lexicon_reviews.deleted
                         OR excluded.handled > progress.lexicon_reviews.handled));",
        )?;
        db.execute_batch(
            "INSERT INTO progress.lexicon_entry_overrides(
                 surface, root, gloss, reader_gloss, updated_epoch)
             SELECT surface, root, gloss, reader_gloss, updated_epoch
             FROM sync.lexicon_entry_overrides WHERE true
             ON CONFLICT(surface) DO UPDATE SET
                root=excluded.root, gloss=excluded.gloss,
                reader_gloss=excluded.reader_gloss,
                updated_epoch=excluded.updated_epoch
             WHERE excluded.updated_epoch >
                   progress.lexicon_entry_overrides.updated_epoch;",
        )?;
        db.execute_batch(
            "INSERT INTO progress.study_state(
                 id, workspaces_json, active_workspace_id, updated_epoch)
             SELECT id, workspaces_json, active_workspace_id, updated_epoch
             FROM sync.study_state WHERE true
             ON CONFLICT(id) DO UPDATE SET
                workspaces_json=excluded.workspaces_json,
                active_workspace_id=excluded.active_workspace_id,
                updated_epoch=excluded.updated_epoch
             WHERE excluded.updated_epoch > progress.study_state.updated_epoch;",
        )?;
        // Each note merges on its own, the newer revision winning and a
        // deletion winning a tie.
        db.execute_batch(
            "INSERT INTO progress.commentary_notes(id, note_json, updated_epoch, deleted)
             SELECT id, note_json, updated_epoch, deleted
             FROM sync.commentary_notes WHERE true
             ON CONFLICT(id) DO UPDATE SET
                note_json=excluded.note_json,
                updated_epoch=excluded.updated_epoch,
                deleted=excluded.deleted
             WHERE excluded.updated_epoch > progress.commentary_notes.updated_epoch
                OR (excluded.updated_epoch = progress.commentary_notes.updated_epoch
                    AND excluded.deleted > progress.commentary_notes.deleted);",
        )?;
        for table in REVISION_TABLES {
            db.execute_batch(&format!(
                "INSERT INTO progress.{table}(id, revision, document)
                 SELECT id, revision, document FROM sync.{table} WHERE true
                 ON CONFLICT(id) DO UPDATE SET
                    revision=excluded.revision, document=excluded.document
                 WHERE excluded.revision > progress.{table}.revision;"
            ))?;
        }
        crate::memorise::merge_memory(db)?;
        crate::reading_plans::merge_reading_plans(db)?;
        Ok(())
    })();
    match result {
        Ok(()) => db.execute_batch("COMMIT"),
        Err(error) => {
            let _ = db.execute_batch("ROLLBACK");
            Err(error)
        }
    }
}

/// Check a received HTTP body before writing it as a SQLite snapshot.
pub fn is_sqlite_snapshot(bytes: &[u8]) -> bool {
    bytes.starts_with(SQLITE_HEADER)
}

/// Read the pending mobile tutor corrections from a canonical sync database.
/// A pre-admin database simply has no corrections yet.
pub fn read_gloss_overrides_file(path: &Path) -> rusqlite::Result<Vec<GlossOverride>> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let exists: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='gloss_overrides')",
        [],
        |r| r.get(0),
    )?;
    if !exists {
        return Ok(Vec::new());
    }
    let active_filter = if has_column(&db, "main", "gloss_overrides", "deleted")? {
        "WHERE deleted = 0"
    } else {
        ""
    };
    let mut statement = db.prepare(&format!(
        "SELECT surface, gloss, note, updated_epoch FROM gloss_overrides
         {active_filter} ORDER BY updated_epoch, surface"
    ))?;
    statement
        .query_map([], |r| {
            Ok(GlossOverride {
                surface: r.get(0)?,
                gloss: r.get(1)?,
                note: r.get(2)?,
                updated_epoch: r.get(3)?,
            })
        })?
        .collect()
}

/// Read the app issue/idea log from a canonical sync database. Older sync
/// databases simply return an empty log.
pub fn read_issue_reports_file(path: &Path) -> rusqlite::Result<Vec<IssueReport>> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if !has_issue_reports(&db)? {
        return Ok(Vec::new());
    }
    let active_filter = if has_column(&db, "main", "issue_reports", "deleted")? {
        " WHERE deleted = 0"
    } else {
        ""
    };
    let mut statement = db.prepare(&format!(
        "SELECT id, report_type, note, context_json, created_epoch, updated_epoch
         FROM issue_reports{active_filter} ORDER BY created_epoch, id",
    ))?;
    statement
        .query_map([], |row| {
            Ok(IssueReport {
                id: row.get(0)?,
                report_type: row.get(1)?,
                note: row.get(2)?,
                context_json: row.get(3)?,
                created_epoch: row.get(4)?,
                updated_epoch: row.get(5)?,
            })
        })?
        .collect()
}

/// Mark issue reports as resolved in a writable progress snapshot. Resolved
/// rows remain as tombstones so a stale phone snapshot cannot reintroduce them
/// during the next normal progress sync.
pub fn resolve_issue_reports_file(
    path: &Path,
    ids: &[String],
    updated_epoch: i64,
) -> rusqlite::Result<usize> {
    let mut db = Connection::open(path)?;
    ensure_issue_reports(&db, "main")?;
    let transaction = db.transaction()?;
    let mut resolved = 0;
    for id in ids {
        resolved += transaction.execute(
            "UPDATE issue_reports
             SET deleted = 1, updated_epoch = MAX(updated_epoch + 1, ?2)
             WHERE id = ?1 AND deleted = 0",
            rusqlite::params![id, updated_epoch],
        )?;
    }
    transaction.commit()?;
    Ok(resolved)
}

/// Update the note on an active issue report in a writable progress snapshot.
/// The newer timestamp makes the edit win when the snapshot is merged.
pub fn update_issue_report_note_file(
    path: &Path,
    id: &str,
    note: &str,
    updated_epoch: i64,
) -> rusqlite::Result<usize> {
    let db = Connection::open(path)?;
    ensure_issue_reports(&db, "main")?;
    let changed = db.execute(
        "UPDATE issue_reports
         SET note = ?2, updated_epoch = MAX(updated_epoch + 1, ?3)
         WHERE id = ?1 AND deleted = 0",
        rusqlite::params![id, note, updated_epoch],
    )?;
    Ok(changed)
}

fn has_issue_reports(db: &Connection) -> rusqlite::Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='issue_reports')",
        [],
        |row| row.get(0),
    )
}

/// Whether a progress snapshot was created by a core version that knows how
/// to store issue reports. This lets admin tooling distinguish a genuinely
/// empty report log from an old sync server that silently discarded the table.
pub fn has_issue_reports_file(path: &Path) -> rusqlite::Result<bool> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    has_issue_reports(&db)
}

fn issue_report_revisions_file(path: &Path) -> rusqlite::Result<HashMap<String, i64>> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    if !has_issue_reports(&db)? {
        return Ok(HashMap::new());
    }
    let mut statement = db.prepare("SELECT id, updated_epoch FROM issue_reports")?;
    statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Count uploaded issue reports that the server's merged response did not
/// acknowledge at the same or a newer revision. Ordinary learning progress can
/// still be merged locally before callers surface this compatibility failure.
pub fn unmerged_issue_report_count(uploaded: &Path, merged: &Path) -> rusqlite::Result<usize> {
    // A newer server-side tombstone is an acknowledgement too. It means the
    // report was resolved elsewhere, so the following merge should remove the
    // stale active copy from this device rather than report a false data-loss
    // error forever.
    let merged_updates = issue_report_revisions_file(merged)?;
    Ok(read_issue_reports_file(uploaded)?
        .into_iter()
        .filter(|report| {
            merged_updates
                .get(&report.id)
                .is_none_or(|updated| *updated < report.updated_epoch)
        })
        .count())
}

/// Read mobile word-info root/header corrections from a canonical sync DB.
pub fn read_lexicon_entry_overrides_file(
    path: &Path,
) -> rusqlite::Result<Vec<LexiconEntryOverride>> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let exists: bool = db.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM sqlite_master
            WHERE type='table' AND name='lexicon_entry_overrides'
        )",
        [],
        |row| row.get(0),
    )?;
    if !exists {
        return Ok(Vec::new());
    }
    let reader_gloss = has_column(&db, "main", "lexicon_entry_overrides", "reader_gloss")?;
    let query = if reader_gloss {
        "SELECT surface, root, gloss, reader_gloss, updated_epoch
         FROM lexicon_entry_overrides ORDER BY updated_epoch, surface"
    } else {
        "SELECT surface, root, gloss, '', updated_epoch
         FROM lexicon_entry_overrides ORDER BY updated_epoch, surface"
    };
    let mut statement = db.prepare(query)?;
    statement
        .query_map([], |row| {
            Ok(LexiconEntryOverride {
                surface: row.get(0)?,
                root: row.get(1)?,
                gloss: row.get(2)?,
                reader_gloss: row.get(3)?,
                updated_epoch: row.get(4)?,
            })
        })?
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;
    use std::fs;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("haqor-sync-{name}-{}", std::process::id()))
    }

    #[test]
    fn later_review_wins_and_concepts_are_unioned() -> rusqlite::Result<()> {
        let canonical = temp_path("canonical.db");
        let incoming = temp_path("incoming.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, grade, updated, concept) in [
            (&canonical, 2, 100_i64, "intro_rtl"),
            (&incoming, 0, 200_i64, "intro_vowels"),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.word_srs(surface, surface_id, ease, interval_days,
                    due_epoch, reps, lapses, introduced_epoch, last_grade, updated_epoch)
                 VALUES ('דָּבָר', 7, 2.5, 1, 1, 3, 0, 1, ?1, ?2)",
                params![grade, updated],
            )?;
            db.execute(
                "INSERT INTO progress.concepts_seen(concept, introduced_epoch) VALUES (?1, 1)",
                [concept],
            )?;
        }
        merge_progress_files(&canonical, &incoming)?;
        let db = Connection::open(&canonical)?;
        assert_eq!(
            db.query_row(
                "SELECT last_grade FROM word_srs WHERE surface='דָּבָר'",
                [],
                |r| r.get::<_, i64>(0)
            )?,
            0
        );
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM concepts_seen", [], |r| r
                .get::<_, i64>(0))?,
            2
        );
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn export_creates_a_standalone_sqlite_snapshot() -> anyhow::Result<()> {
        let source = temp_path("export-source.db");
        let snapshot = temp_path("export-snapshot.db");
        let _ = fs::remove_file(&source);
        let _ = fs::remove_file(&snapshot);
        let db = Connection::open_in_memory()?;
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [source.to_string_lossy().as_ref()],
        )?;
        init_progress_schema(&db)?;
        db.execute(
            "INSERT INTO progress.concepts_seen(concept, introduced_epoch) VALUES ('intro_rtl', 1)",
            [],
        )?;
        export_progress_snapshot(&db, &snapshot)?;
        assert!(is_sqlite_snapshot(&fs::read(&snapshot)?));
        let copy = Connection::open(&snapshot)?;
        assert_eq!(
            copy.query_row("SELECT COUNT(*) FROM concepts_seen", [], |r| r
                .get::<_, i64>(0))?,
            1
        );
        let _ = fs::remove_file(&source);
        let _ = fs::remove_file(&snapshot);
        Ok(())
    }

    #[test]
    fn newer_gloss_override_wins_and_is_readable_from_the_canonical_db() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-gloss.db");
        let incoming = temp_path("incoming-gloss.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, gloss, updated) in [
            (&canonical, "older", 100_i64),
            (&incoming, "newer", 200_i64),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.gloss_overrides(surface, gloss, note, updated_epoch)
                 VALUES ('דָּבָר', ?1, '', ?2)",
                params![gloss, updated],
            )?;
        }
        merge_progress_files(&canonical, &incoming)?;
        assert_eq!(
            read_gloss_overrides_file(&canonical)?,
            vec![GlossOverride {
                surface: "דָּבָר".to_string(),
                gloss: "newer".to_string(),
                note: String::new(),
                updated_epoch: 200,
            }]
        );
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn gloss_override_tombstone_syncs_and_is_not_exported_for_review() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-gloss-delete.db");
        let incoming = temp_path("incoming-gloss-delete.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, deleted, updated) in [(&canonical, 0_i64, 100_i64), (&incoming, 1_i64, 200_i64)]
        {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.gloss_overrides(
                     surface, gloss, note, updated_epoch, deleted)
                 VALUES ('דָּבָר', ?1, '', ?2, ?3)",
                params![if deleted == 0 { "matter" } else { "" }, updated, deleted],
            )?;
        }

        merge_progress_files(&canonical, &incoming)?;
        assert!(read_gloss_overrides_file(&canonical)?.is_empty());
        let db = Connection::open(&canonical)?;
        assert_eq!(
            db.query_row(
                "SELECT deleted FROM gloss_overrides WHERE surface = 'דָּבָר'",
                [],
                |row| row.get::<_, i64>(0),
            )?,
            1
        );
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn issue_reports_are_unioned_and_newer_edits_win() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-issues.db");
        let incoming = temp_path("incoming-issues.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, id, note, created, updated) in [
            (&canonical, "device-a-1", "old note", 100_i64, 100_i64),
            (&incoming, "device-a-1", "new note", 100_i64, 200_i64),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.issue_reports(
                     id, report_type, note, context_json, created_epoch, updated_epoch)
                 VALUES (?1, 'bug', ?2, '{\"source\":\"tutor\"}', ?3, ?4)",
                params![id, note, created, updated],
            )?;
        }
        {
            let db = Connection::open(&incoming)?;
            db.execute(
                "INSERT INTO issue_reports(
                     id, report_type, note, context_json, created_epoch, updated_epoch)
                 VALUES ('device-b-1', 'idea', 'another report',
                         '{\"source\":\"word_info\"}', 150, 150)",
                [],
            )?;
        }

        merge_progress_files(&canonical, &incoming)?;
        let reports = read_issue_reports_file(&canonical)?;
        assert_eq!(reports.len(), 2);
        assert_eq!(reports[0].id, "device-a-1");
        assert_eq!(reports[0].note, "new note");
        assert_eq!(reports[0].updated_epoch, 200);
        assert_eq!(reports[1].id, "device-b-1");
        assert_eq!(reports[1].report_type, "idea");

        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn resolved_issue_report_tombstone_syncs_and_hides_the_report() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-issue-delete.db");
        let incoming = temp_path("incoming-issue-delete.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for path in [&canonical, &incoming] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.issue_reports(
                     id, report_type, note, context_json, created_epoch, updated_epoch)
                 VALUES ('phone-1', 'bug', 'already fixed', '{}', 100, 100)",
                [],
            )?;
        }

        assert_eq!(
            resolve_issue_reports_file(&incoming, &["phone-1".to_string()], 200)?,
            1
        );
        merge_progress_files(&canonical, &incoming)?;
        assert!(read_issue_reports_file(&canonical)?.is_empty());
        let db = Connection::open(&canonical)?;
        assert_eq!(
            db.query_row(
                "SELECT deleted FROM issue_reports WHERE id = 'phone-1'",
                [],
                |row| row.get::<_, i64>(0),
            )?,
            1
        );

        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn equal_revision_tombstone_wins_and_acknowledges_a_stale_active_report() -> anyhow::Result<()>
    {
        let canonical = temp_path("canonical-equal-issue-delete.db");
        let incoming = temp_path("incoming-equal-issue-delete.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, deleted) in [(&canonical, 1), (&incoming, 0)] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.issue_reports(
                     id, report_type, note, context_json, created_epoch, updated_epoch, deleted)
                 VALUES ('phone-1', 'bug', 'already fixed', '{}', 100, 100, ?1)",
                [deleted],
            )?;
        }

        assert_eq!(unmerged_issue_report_count(&incoming, &canonical)?, 0);
        merge_progress_files(&incoming, &canonical)?;
        assert!(read_issue_reports_file(&incoming)?.is_empty());
        let db = Connection::open(&incoming)?;
        assert_eq!(
            db.query_row(
                "SELECT deleted FROM issue_reports WHERE id = 'phone-1'",
                [],
                |row| row.get::<_, i64>(0),
            )?,
            1
        );

        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn issue_report_note_update_is_newer_and_visible() -> anyhow::Result<()> {
        let path = temp_path("issue-note-edit.db");
        let _ = fs::remove_file(&path);
        let db = Connection::open_in_memory()?;
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [path.to_string_lossy().as_ref()],
        )?;
        init_progress_schema(&db)?;
        db.execute(
            "INSERT INTO progress.issue_reports(
                 id, report_type, note, context_json, created_epoch, updated_epoch)
             VALUES ('report-1', 'bug', 'old note', '{}', 100, 100)",
            [],
        )?;

        assert_eq!(
            update_issue_report_note_file(&path, "report-1", "new note", 200)?,
            1
        );
        let reports = read_issue_reports_file(&path)?;
        assert_eq!(reports[0].note, "new note");
        assert_eq!(reports[0].updated_epoch, 200);
        let _ = fs::remove_file(&path);
        Ok(())
    }

    #[test]
    fn old_server_snapshot_does_not_acknowledge_issue_reports() -> anyhow::Result<()> {
        let uploaded = temp_path("uploaded-issues.db");
        let legacy_response = temp_path("legacy-response.db");
        let _ = fs::remove_file(&uploaded);
        let _ = fs::remove_file(&legacy_response);
        {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [uploaded.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.issue_reports(
                     id, report_type, note, context_json, created_epoch, updated_epoch)
                 VALUES ('phone-1', 'bug', 'Missing report', '{}', 100, 100)",
                [],
            )?;
        }
        Connection::open(&legacy_response)?
            .execute_batch("CREATE TABLE legacy_progress(value INTEGER NOT NULL);")?;

        assert!(has_issue_reports_file(&uploaded)?);
        assert!(!has_issue_reports_file(&legacy_response)?);
        assert_eq!(unmerged_issue_report_count(&uploaded, &legacy_response)?, 1);

        merge_progress_files(&legacy_response, &uploaded)?;
        assert!(has_issue_reports_file(&legacy_response)?);
        assert_eq!(unmerged_issue_report_count(&uploaded, &legacy_response)?, 0);
        let _ = fs::remove_file(&uploaded);
        let _ = fs::remove_file(&legacy_response);
        Ok(())
    }

    #[test]
    fn lexicon_entry_overrides_sync_and_are_readable() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-lexicon-entry.db");
        let incoming = temp_path("incoming-lexicon-entry.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, root, gloss, updated) in [
            (&canonical, "דבר", "word", 100_i64),
            (&incoming, "דבר", "matter", 200_i64),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.lexicon_entry_overrides(
                     surface, root, gloss, updated_epoch)
                 VALUES ('דָּבָר', ?1, ?2, ?3)",
                params![root, gloss, updated],
            )?;
        }

        merge_progress_files(&canonical, &incoming)?;
        assert_eq!(
            read_lexicon_entry_overrides_file(&canonical)?,
            vec![LexiconEntryOverride {
                surface: "דָּבָר".to_string(),
                root: "דבר".to_string(),
                gloss: "matter".to_string(),
                reader_gloss: "".to_string(),
                updated_epoch: 200,
            }]
        );

        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn presiding_merges_independent_meetings_and_retains_deletions() -> anyhow::Result<()> {
        let server = temp_path("presiding-server.db");
        let phone = temp_path("presiding-phone.db");
        let laptop = temp_path("presiding-laptop.db");
        for path in [&phone, &laptop] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
        }
        // A pre-presiding snapshot still merges and acquires the table.
        merge_progress_files(&server, &laptop)?;
        let desktop = Connection::open(&laptop)?;
        desktop.execute_batch(
            "INSERT INTO presiding_services VALUES
            ('sunday','100-a','meeting'), ('lecture','100-a','template');",
        )?;
        merge_progress_files(&server, &laptop)?;
        merge_progress_files(&phone, &server)?;
        let mobile = Connection::open(&phone)?;
        mobile.execute_batch(
            "UPDATE presiding_services SET revision='110-a', document='assigned'
            WHERE id='sunday';
            UPDATE presiding_services SET revision='111-a', document='' WHERE id='lecture';",
        )?;
        desktop.execute_batch("INSERT INTO presiding_services VALUES ('class','112-b','new');")?;
        merge_progress_files(&server, &phone)?;
        merge_progress_files(&server, &laptop)?;
        merge_progress_files(&laptop, &server)?;
        let mut stmt = desktop.prepare("SELECT document FROM presiding_services ORDER BY id")?;
        let docs = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(docs, ["new", "", "assigned"]);
        for path in [&server, &phone, &laptop] {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    #[test]
    fn diary_records_merge_by_revision_and_retain_deletions() -> anyhow::Result<()> {
        let server = temp_path("diary-server.db");
        let phone = temp_path("diary-phone.db");
        let db = Connection::open_in_memory()?;
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [phone.to_string_lossy().as_ref()],
        )?;
        init_progress_schema(&db)?;
        // A snapshot from before the diary still merges and gains the table.
        merge_progress_files(&server, &phone)?;
        let canonical = Connection::open(&server)?;
        canonical.execute_batch(
            "INSERT INTO diary_records VALUES ('a','100-a','kept'), ('b','100-a','old');",
        )?;
        db.execute_batch(
            "INSERT INTO progress.diary_records VALUES ('a','099-z','stale'), ('b','101-a','');",
        )?;
        merge_progress_files(&server, &phone)?;
        let mut stmt = canonical.prepare("SELECT document FROM diary_records ORDER BY id")?;
        let docs = stmt
            .query_map([], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(docs, ["kept", ""]);
        for path in [&server, &phone] {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    #[test]
    fn newer_study_document_wins() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-study.db");
        let incoming = temp_path("incoming-study.db");
        // Word bookmarks and chapter/verse/phrase references survive sync intact.
        let document = r#"[{"id":"new","name":"Study","words":[{"root":"ברא","surface":"בָּרָא"},{"root":"ברא","surface":"בָּרָא","kind":"form","note":"Perfect","color":4287679225}],"passages":[{"book":0,"chapter":1,"verse":1,"wholeChapter":true},{"book":0,"chapter":1,"verse":2,"endVerse":5},{"book":0,"chapter":1,"verse":3,"startWord":1,"endWord":3},{"book":0,"chapter":1,"verse":4,"endChapter":2,"endVerse":2,"startWord":2,"endWord":0,"note":"Phrase","group":"g","order":3,"color":4287679225}]}]"#;
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        for (path, json, active, updated) in [
            (&canonical, r#"[{"id":"old"}]"#, "old", 100_i64),
            (&incoming, document, "new", 200_i64),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.study_state(
                     id, workspaces_json, active_workspace_id, updated_epoch)
                 VALUES (1, ?1, ?2, ?3)",
                params![json, active, updated],
            )?;
        }

        merge_progress_files(&canonical, &incoming)?;
        let db = Connection::open(&canonical)?;
        assert_eq!(
            db.query_row(
                "SELECT workspaces_json, active_workspace_id, updated_epoch
                 FROM study_state WHERE id = 1",
                [],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?
                ))
            )?,
            (document.to_string(), "new".to_string(), 200)
        );

        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn commentary_notes_merge_one_by_one() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-commentary.db");
        let incoming = temp_path("incoming-commentary.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        // Each device edited a different note; the incoming one also deleted
        // a third at the revision the canonical one last saved it at.
        for (path, rows) in [
            (
                &canonical,
                vec![
                    ("a", r#"{"text":"a new"}"#, 200_i64, 0_i64),
                    ("b", r#"{"text":"b old"}"#, 100, 0),
                    ("c", r#"{"text":"c"}"#, 150, 0),
                ],
            ),
            (
                &incoming,
                vec![
                    ("a", r#"{"text":"a old"}"#, 100, 0),
                    ("b", r#"{"text":"b new"}"#, 200, 0),
                    ("c", "{}", 150, 1),
                    ("d", r#"{"text":"d"}"#, 50, 0),
                ],
            ),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            for (id, json, updated, deleted) in rows {
                db.execute(
                    "INSERT INTO progress.commentary_notes(
                         id, note_json, updated_epoch, deleted)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![id, json, updated, deleted],
                )?;
            }
        }

        merge_progress_files(&canonical, &incoming)?;
        let db = Connection::open(&canonical)?;
        let mut stmt =
            db.prepare("SELECT id, note_json, deleted FROM commentary_notes ORDER BY id")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let expected: Vec<(String, String, i64)> = vec![
            ("a".into(), r#"{"text":"a new"}"#.into(), 0),
            ("b".into(), r#"{"text":"b new"}"#.into(), 0),
            ("c".into(), "{}".into(), 1),
            ("d".into(), r#"{"text":"d"}"#.into(), 0),
        ];
        assert_eq!(rows, expected);
        drop(stmt);
        drop(db);

        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn memorisation_progress_merges_by_recency_and_unions_answers() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-memory.db");
        let incoming = temp_path("incoming-memory.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        // The same passage on both devices, deleted on the newer one; the
        // same verse, further along on the newer one; one answer each.
        for (path, deleted, stage, updated) in [
            (&canonical, 0_i64, 1_i64, 100_i64),
            (&incoming, 1_i64, 4_i64, 200_i64),
        ] {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            db.execute(
                "INSERT INTO progress.memory_passage(id, book, start_chapter, start_verse,
                     end_chapter, end_verse, title, created_epoch, updated_epoch, deleted)
                 VALUES ('p1', 27, 23, 1, 23, 6, '', 50, ?1, ?2)",
                params![updated, deleted],
            )?;
            db.execute(
                "INSERT INTO progress.memory_verse(book, chapter, verse, stage, ease,
                     interval_days, due_epoch, reps, lapses, introduced_epoch,
                     last_review_epoch, last_grade, updated_epoch)
                 VALUES (27, 23, 1, ?1, 2.5, 0, ?2, 0, 0, 50, ?2, 2, ?2)",
                params![stage, updated],
            )?;
            db.execute(
                "INSERT INTO progress.memory_review(epoch, day, book, chapter, verse,
                     stage, grade, xp, graduated, passage_id)
                 VALUES (?1, 0, 27, 23, 1, ?2, 2, 10, 0, 'p1')",
                params![updated, stage],
            )?;
            db.execute(
                "INSERT INTO progress.memory_layout(book, chapter, verse, line_starts,
                     section_start, updated_epoch)
                 VALUES (27, 23, 1, ?1, NULL, ?2)",
                params![if updated == 200 { "2,5" } else { "3" }, updated],
            )?;
            db.execute(
                "INSERT INTO progress.memory_passage_run(passage_id, due_epoch,
                     interval_days, last_run_epoch, updated_epoch)
                 VALUES ('p1', ?1, ?2, 0, ?1)",
                params![updated, updated / 100],
            )?;
        }
        merge_progress_files(&canonical, &incoming)?;
        // Merging the same snapshot twice must not duplicate answers.
        merge_progress_files(&canonical, &incoming)?;
        let db = Connection::open(&canonical)?;
        let one = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0));
        assert_eq!(
            one("SELECT deleted FROM memory_passage WHERE id = 'p1'")?,
            1
        );
        assert_eq!(one("SELECT stage FROM memory_verse")?, 4);
        assert_eq!(one("SELECT COUNT(*) FROM memory_review")?, 2);
        assert_eq!(one("SELECT SUM(xp) FROM memory_review")?, 20);
        assert_eq!(one("SELECT interval_days FROM memory_passage_run")?, 2);
        assert_eq!(
            db.query_row("SELECT line_starts FROM memory_layout", [], |r| r
                .get::<_, String>(0))?,
            "2,5"
        );
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    #[test]
    fn memory_answers_that_share_a_second_are_all_kept() -> anyhow::Result<()> {
        let canonical = temp_path("canonical-collide.db");
        let incoming = temp_path("incoming-collide.db");
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        // Rows that collide on (epoch, book, chapter, verse, stage, grade):
        // `copies` identical answers, then `marks` completion markers for
        // different passages. The canonical log holds two answers and one
        // marker; the incoming snapshot three answers and two markers.
        for (path, copies, marks) in [(&canonical, 2, &["a"][..]), (&incoming, 3, &["a", "b"][..])]
        {
            let db = Connection::open_in_memory()?;
            db.execute(
                "ATTACH DATABASE ?1 AS progress",
                [path.to_string_lossy().as_ref()],
            )?;
            init_progress_schema(&db)?;
            for _ in 0..copies {
                db.execute(
                    "INSERT INTO progress.memory_review(epoch, day, book, chapter, verse,
                         stage, grade, xp, graduated, passage_id)
                     VALUES (500, 0, 27, 23, 1, 2, 2, 10, 0, 'p1')",
                    [],
                )?;
            }
            for id in marks {
                db.execute(
                    "INSERT INTO progress.memory_review(epoch, day, book, chapter, verse,
                         stage, grade, xp, graduated, passage_id)
                     VALUES (500, 0, 27, 23, 1, -1, -1, 0, 0, ?1)",
                    [format!("complete:{id}")],
                )?;
            }
        }
        merge_progress_files(&canonical, &incoming)?;
        // Merging again must not duplicate anything.
        merge_progress_files(&canonical, &incoming)?;
        let db = Connection::open(&canonical)?;
        let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0));
        assert_eq!(
            count("SELECT COUNT(*) FROM memory_review WHERE passage_id = 'p1'")?,
            3
        );
        assert_eq!(
            count("SELECT COUNT(*) FROM memory_review WHERE passage_id LIKE 'complete:%'")?,
            2
        );
        let _ = fs::remove_file(&canonical);
        let _ = fs::remove_file(&incoming);
        Ok(())
    }

    /// A `Bible` over a file-backed `progress.db` at `path`, or `None` when the
    /// corpus data is not checked out.
    fn open_bible_with_progress(path: &Path) -> Option<crate::bible::Bible> {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            return None;
        }
        let bible = crate::bible::Bible::open(&data).expect("open data dbs");
        bible.attach_progress(path).expect("attach progress");
        Some(bible)
    }

    /// One word card, one concept and one review, all last touched at `epoch`.
    fn add_tutor_rows(db: &Connection, epoch: i64, surface: &str) -> rusqlite::Result<()> {
        db.execute(
            "INSERT INTO progress.word_srs(surface, surface_id, ease, interval_days,
                due_epoch, reps, lapses, introduced_epoch, last_grade, updated_epoch)
             VALUES (?1, 7, 2.5, 1, 1, 3, 0, 1, 2, ?2)",
            params![surface, epoch],
        )?;
        db.execute(
            "INSERT INTO progress.concepts_seen(concept, introduced_epoch) VALUES (?1, ?2)",
            params![surface, epoch],
        )?;
        db.execute(
            "INSERT INTO progress.reviews(epoch, day, track, grade) VALUES (?1, 0, 'word', 2)",
            [epoch],
        )?;
        db.execute(
            "INSERT INTO progress.meta(key, value) VALUES ('intro.words', '5')
             ON CONFLICT(key) DO UPDATE SET value = '5'",
            [],
        )?;
        Ok(())
    }

    fn tutor_row_counts(db: &Connection) -> rusqlite::Result<(i64, i64, i64, i64)> {
        let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0));
        Ok((
            count("SELECT COUNT(*) FROM progress.word_srs")?,
            count("SELECT COUNT(*) FROM progress.concepts_seen")?,
            count("SELECT COUNT(*) FROM progress.reviews")?,
            count("SELECT COUNT(*) FROM progress.meta WHERE key = 'intro.words'")?,
        ))
    }

    #[test]
    fn tutor_reset_is_not_undone_by_a_stale_snapshot() -> anyhow::Result<()> {
        let progress = temp_path("reset-local.db");
        let stale = temp_path("reset-stale.db");
        let _ = fs::remove_file(&progress);
        let _ = fs::remove_file(&stale);
        let Some(bible) = open_bible_with_progress(&progress) else {
            return Ok(());
        };
        add_tutor_rows(bible.conn(), 100, "old")?;
        // Another device (or the server) still holds this progress.
        export_progress_snapshot(bible.conn(), &stale)?;
        bible.reset_tutor(1000)?;
        assert_eq!(tutor_row_counts(bible.conn())?, (0, 0, 0, 0));

        merge_progress_snapshot(bible.conn(), &stale)?;
        assert_eq!(tutor_row_counts(bible.conn())?, (0, 0, 0, 0));
        assert_eq!(reset_epoch(bible.conn(), "progress")?, 1000);

        // Work done after the reset survives the same merge, before or after.
        add_tutor_rows(bible.conn(), 1001, "new")?;
        let _ = fs::remove_file(&stale);
        export_progress_snapshot(bible.conn(), &stale)?;
        merge_progress_snapshot(bible.conn(), &stale)?;
        assert_eq!(tutor_row_counts(bible.conn())?, (1, 1, 1, 1));

        drop(bible);
        let _ = fs::remove_file(&progress);
        let _ = fs::remove_file(&stale);
        Ok(())
    }

    #[test]
    fn tutor_reset_reaches_the_server_and_other_devices() -> anyhow::Result<()> {
        let phone = temp_path("reset-phone.db");
        let laptop = temp_path("reset-laptop.db");
        let server = temp_path("reset-server.db");
        let upload = temp_path("reset-upload.db");
        let reply = temp_path("reset-reply.db");
        for path in [&phone, &laptop, &server, &upload, &reply] {
            let _ = fs::remove_file(path);
        }
        let Some(phone_bible) = open_bible_with_progress(&phone) else {
            return Ok(());
        };
        let laptop_bible = open_bible_with_progress(&laptop).expect("data present");
        for bible in [&phone_bible, &laptop_bible] {
            add_tutor_rows(bible.conn(), 100, "old")?;
        }
        // Both devices synced the old progress to the server.
        export_progress_snapshot(phone_bible.conn(), &upload)?;
        merge_progress_files(&server, &upload)?;
        let server_rows = |db: &Connection| {
            db.query_row("SELECT COUNT(*) FROM word_srs", [], |r| r.get::<_, i64>(0))
        };
        assert_eq!(server_rows(&Connection::open(&server)?)?, 1);

        // The phone resets and syncs: the server adopts the reset.
        phone_bible.reset_tutor(1000)?;
        let _ = fs::remove_file(&upload);
        export_progress_snapshot(phone_bible.conn(), &upload)?;
        merge_progress_files(&server, &upload)?;
        let canonical = Connection::open(&server)?;
        assert_eq!(server_rows(&canonical)?, 0);
        drop(canonical);

        // The laptop never reset. Its stale upload cannot resurrect anything...
        let _ = fs::remove_file(&upload);
        export_progress_snapshot(laptop_bible.conn(), &upload)?;
        merge_progress_files(&server, &upload)?;
        assert_eq!(server_rows(&Connection::open(&server)?)?, 0);

        // ...and the server's reply makes it drop the old progress too.
        fs::copy(&server, &reply)?;
        merge_progress_snapshot(laptop_bible.conn(), &reply)?;
        assert_eq!(tutor_row_counts(laptop_bible.conn())?, (0, 0, 0, 0));
        assert_eq!(reset_epoch(laptop_bible.conn(), "progress")?, 1000);

        drop((phone_bible, laptop_bible));
        for path in [&phone, &laptop, &server, &upload, &reply] {
            let _ = fs::remove_file(path);
        }
        Ok(())
    }
}
