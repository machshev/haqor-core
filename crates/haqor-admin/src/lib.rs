//! Minimal local HTTP server for editing `data/lexicon_overrides.json`.

use std::collections::HashSet;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use rusqlite::Connection;
use serde_json::{Value, json};

pub use haqor_sync_server::client::Remote;

const EDITOR: &str = include_str!("editor.html");
const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
const APP_ID: &str = "org.haqor";
const LEGACY_APP_ID: &str = "com.example.haqor";

mod issue_tui;

/// Which phone reviews a queue handles: the lexicon's or the chapter
/// questions', which share the synced review records.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Queue {
    Lexicon,
    Questions,
}

impl Queue {
    fn holds(self, record: &haqor_core::lexicon_review::LexiconReviewRecord) -> bool {
        (record.entry_kind == "question") == (self == Queue::Questions)
    }

    fn noun(self) -> &'static str {
        match self {
            Queue::Lexicon => "lexicon",
            Queue::Questions => "question",
        }
    }
}

fn question_reports(progress: &Path) -> Result<Vec<haqor_core::tutor::IssueReport>> {
    haqor_core::lexicon_review::read_file(progress)?
        .into_iter()
        .filter(|record| Queue::Questions.holds(record))
        .map(|record| {
            let context_json = serde_json::to_string(&json!({
                "question": record.entry_id,
                "sourceHash": record.source_hash,
                "approved": record.approved,
                "file": "data/games/chapters (search by id)",
            }))?;
            Ok(haqor_core::tutor::IssueReport {
                id: record.id,
                report_type: if record.approved {
                    "question approval"
                } else {
                    "question note"
                }
                .into(),
                note: if record.approved {
                    format!("Approve chapter question {} as reviewed", record.entry_id)
                } else {
                    format!("{}: {}", record.entry_id, record.note)
                },
                context_json,
                created_epoch: record.created_epoch,
                updated_epoch: record.updated_epoch,
            })
        })
        .collect()
}

fn lexicon_reports(progress: &Path) -> Result<Vec<haqor_core::tutor::IssueReport>> {
    haqor_core::lexicon_review::read_file(progress)?
        .into_iter()
        .filter(|record| Queue::Lexicon.holds(record))
        .map(|record| {
            let context_json = serde_json::to_string(&json!({
                "entry": record.entry_id,
                "kind": record.entry_kind,
                "sourceHash": record.source_hash,
                "target": record.target_kind,
                "targetKey": record.target_key,
                "approved": record.approved,
                "file": if record.entry_kind == "name" {
                    format!("data/lexicon/names/{}.json", record.entry_id)
                } else {
                    format!("data/lexicon/{}.json", record.entry_id)
                },
            }))?;
            Ok(haqor_core::tutor::IssueReport {
                id: record.id,
                report_type: if record.approved {
                    "lexicon approval"
                } else {
                    "lexicon note"
                }
                .into(),
                note: if record.approved {
                    "Approve bundled entry as reviewed".into()
                } else {
                    record.note
                },
                context_json,
                created_epoch: record.created_epoch,
                updated_epoch: record.updated_epoch,
            })
        })
        .collect()
}

/// Apply a phone approval only when the checkout still contains precisely the
/// entry the reviewer saw. A changed entry stays pending for another review.
fn apply_lexicon_approval(
    record: &haqor_core::lexicon_review::LexiconReviewRecord,
    dir: &Path,
) -> Result<()> {
    if !record.approved {
        return Ok(());
    }
    if !record
        .entry_id
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        bail!("invalid lexicon entry id {}", record.entry_id);
    }
    let folder = if record.entry_kind == "name" {
        dir.join("names")
    } else {
        dir.to_path_buf()
    };
    let file = folder.join(format!("{}.json", record.entry_id));
    let source =
        std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))?;
    if haqor_core::lexicon_review::source_hash(&source) != record.source_hash {
        bail!(
            "{} changed since the phone review; leave its approval pending",
            file.display()
        );
    }
    let date = chrono::DateTime::from_timestamp(record.updated_epoch, 0)
        .context("invalid approval timestamp")?
        .date_naive()
        .to_string();
    let parsed: Value = serde_json::from_str(&source)?;
    let status = parsed["status"].as_str().context("entry has no status")?;
    let signed = match status {
        "draft" => {
            let old = "\"status\": \"draft\",";
            if !source.contains(old) {
                bail!("{} has an unexpected status format", file.display());
            }
            source.replacen(
                old,
                &format!("\"status\": \"reviewed\",\n  \"reviewed\": \"{date}\","),
                1,
            )
        }
        "reviewed" => {
            let old_date = parsed["reviewed"]
                .as_str()
                .context("reviewed entry has no date")?;
            let old = format!("\"reviewed\": \"{old_date}\"");
            if !source.contains(&old) {
                bail!("{} has an unexpected reviewed format", file.display());
            }
            source.replacen(&old, &format!("\"reviewed\": \"{date}\""), 1)
        }
        _ => bail!("{} has an invalid status", file.display()),
    };
    let temporary = file.with_extension("json.mobile-review.tmp");
    std::fs::write(&temporary, signed)?;
    if let Err(error) = std::fs::rename(&temporary, &file) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("replacing {}", file.display()));
    }
    Ok(())
}

fn reports(queue: Queue, progress: &Path) -> Result<Vec<haqor_core::tutor::IssueReport>> {
    match queue {
        Queue::Lexicon => lexicon_reports(progress),
        Queue::Questions => question_reports(progress),
    }
}

/// Apply a phone approval of a chapter question only when the checkout
/// still holds exactly the version approved.
fn apply_question_approval(
    record: &haqor_core::lexicon_review::LexiconReviewRecord,
    dir: &Path,
) -> Result<()> {
    if !record.approved {
        return Ok(());
    }
    let date = chrono::DateTime::from_timestamp(record.updated_epoch, 0)
        .context("invalid approval timestamp")?
        .date_naive()
        .to_string();
    haqor_core::chapter_quiz::sign_off(dir, &record.entry_id, &record.source_hash, &date)
}

fn review_queue_file(
    queue: Queue,
    progress: &Path,
    dir: &Path,
    remote: Option<&Remote>,
) -> Result<usize> {
    let noun = queue.noun();
    let title = match queue {
        Queue::Lexicon => " Lexicon reviews ",
        Queue::Questions => " Question reviews ",
    };
    issue_tui::review(reports(queue, progress)?, title, |action, _current| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
        let (resolved, message) = match action {
            issue_tui::Action::Pull => {
                if let Some(remote) = remote {
                    let snapshot = download_remote_snapshot(remote, &format!("{noun} reviews"))?;
                    std::fs::write(progress, snapshot)?;
                }
                (0, format!("Pulled {noun} reviews"))
            }
            issue_tui::Action::Edit { id, note } => {
                if !haqor_core::lexicon_review::update_note_file(progress, &id, &note, now)? {
                    bail!("review note {id} is no longer active or is an approval");
                }
                if let Some(remote) = remote {
                    let merged = post_sync_snapshot(remote, &std::fs::read(progress)?)?;
                    std::fs::write(progress, merged)?;
                }
                (0, format!("Updated {noun} review note"))
            }
            issue_tui::Action::Sync(ids) => {
                let records = haqor_core::lexicon_review::read_file(progress)?;
                let mut count = 0;
                for id in &ids {
                    let record = records
                        .iter()
                        .find(|record| &record.id == id)
                        .with_context(|| format!("review {id} is no longer active"))?;
                    match queue {
                        Queue::Lexicon => apply_lexicon_approval(record, dir)?,
                        Queue::Questions => apply_question_approval(record, dir)?,
                    }
                    let changed = if record.approved {
                        haqor_core::lexicon_review::mark_handled_file(progress, id, now)?
                    } else {
                        haqor_core::lexicon_review::resolve_file(progress, id, now)?
                    };
                    if changed {
                        count += 1;
                    }
                }
                if let Some(remote) = remote {
                    let merged = post_sync_snapshot(remote, &std::fs::read(progress)?)?;
                    std::fs::write(progress, merged)?;
                    let still_active = haqor_core::lexicon_review::read_file(progress)?;
                    if ids
                        .iter()
                        .any(|id| still_active.iter().any(|record| &record.id == id))
                    {
                        bail!(
                            "sync server did not retain resolved {} reviews; update and restart it",
                            noun
                        );
                    }
                }
                (count, format!("Handled {count} {noun} review(s)"))
            }
        };
        Ok(issue_tui::ActionResult {
            reports: reports(queue, progress)?,
            resolved,
            message,
        })
    })
}

pub fn review_lexicon(progress: &Path, lexicon: &Path) -> Result<usize> {
    review_queue_file(Queue::Lexicon, progress, lexicon, None)
}

pub fn review_lexicon_from_server(remote: &Remote, lexicon: &Path) -> Result<usize> {
    review_queue_from_server(Queue::Lexicon, remote, lexicon)
}

/// Handle phone approvals and notes on the chapter questions of `games`
/// (`data/games`), from a progress database.
pub fn review_questions(progress: &Path, games: &Path) -> Result<usize> {
    review_queue_file(Queue::Questions, progress, games, None)
}

pub fn review_questions_from_server(remote: &Remote, games: &Path) -> Result<usize> {
    review_queue_from_server(Queue::Questions, remote, games)
}

fn review_queue_from_server(queue: Queue, remote: &Remote, dir: &Path) -> Result<usize> {
    let snapshot = download_remote_snapshot(remote, &format!("{} reviews", queue.noun()))?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temporary = std::env::temp_dir().join(format!(
        "haqor-admin-review-{}-{}-{nonce}.db",
        queue.noun(),
        std::process::id()
    ));
    std::fs::write(&temporary, snapshot)?;
    if !haqor_core::lexicon_review::has_reviews_file(&temporary)? {
        let _ = std::fs::remove_file(&temporary);
        bail!(
            "sync server has no lexicon review table; update and restart it, then sync the phone again"
        );
    }
    let result = review_queue_file(queue, &temporary, dir, Some(remote));
    let _ = std::fs::remove_file(&temporary);
    result
}

#[cfg(test)]
mod lexicon_review_tests {
    use super::*;

    #[test]
    fn approval_updates_only_the_exact_file_seen_on_phone() -> Result<()> {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let dir = std::env::temp_dir().join(format!("haqor-admin-approval-{nonce}"));
        std::fs::create_dir(&dir)?;
        let file = dir.join("anan.json");
        let source =
            "{\n  \"id\": \"anan\",\n  \"status\": \"draft\",\n  \"updated\": \"2026-11-15\"\n}\n";
        std::fs::write(&file, source)?;
        let record = haqor_core::lexicon_review::LexiconReviewRecord {
            id: "approval:root:anan".into(),
            entry_id: "anan".into(),
            entry_kind: "root".into(),
            source_hash: haqor_core::lexicon_review::source_hash(source),
            target_kind: "entry".into(),
            target_key: String::new(),
            note: String::new(),
            approved: true,
            created_epoch: 1_792_000_000,
            updated_epoch: 1_792_000_000,
            handled: false,
            deleted: false,
        };
        std::fs::write(&file, source.replace("draft", "reviewed"))?;
        assert!(apply_lexicon_approval(&record, &dir).is_err());
        std::fs::write(&file, source)?;
        apply_lexicon_approval(&record, &dir)?;
        let result = std::fs::read_to_string(&file)?;
        assert!(result.contains("\"status\": \"reviewed\""));
        assert!(result.contains("\"reviewed\": \"2026-10-14\""));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}

/// The server credentials the Flutter app keeps in its platform preferences.
/// They are read only for a remote invocation and are never printed.
pub type AppSyncSettings = Remote;

/// Summary of mobile lexicon corrections merged into the local overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PullGlossOverridesResult {
    /// All valid corrections currently stored in synced progress data.
    pub total: usize,
    /// Corrections whose target overlay row was added by this merge.
    pub new: usize,
}

fn xdg_data_home() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("XDG_DATA_HOME").filter(|path| !path.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let home = std::env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".local/share"))
}

fn shared_preferences_path(data_home: &Path, app_id: &str) -> PathBuf {
    data_home.join(app_id).join("shared_preferences.json")
}

/// Read the settings from Haqor's XDG data directory. During the application
/// ID migration, fall back to Flutter's former template ID only when the new
/// settings file does not yet exist, so existing LAN sync credentials survive
/// the upgrade.
pub fn read_default_app_sync_settings() -> Result<AppSyncSettings> {
    read_app_sync_settings_from_data_home(&xdg_data_home()?)
}

fn read_app_sync_settings_from_data_home(data_home: &Path) -> Result<AppSyncSettings> {
    let current = shared_preferences_path(data_home, APP_ID);
    if current.exists() {
        return read_app_sync_settings(current);
    }
    let legacy = shared_preferences_path(data_home, LEGACY_APP_ID);
    if legacy.exists() {
        return read_app_sync_settings(legacy);
    }
    read_app_sync_settings(current)
}

/// Read the sync endpoint the Haqor app has already been configured to use.
/// Flutter's Linux shared-preference backend prefixes its keys with `flutter.`.
pub fn read_app_sync_settings(path: impl AsRef<Path>) -> Result<AppSyncSettings> {
    let path = path.as_ref();
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("reading app preferences {}", path.display()))?;
    let preferences: Value = serde_json::from_str(&raw)
        .with_context(|| format!("parsing app preferences {}", path.display()))?;
    let text = |keys: &[&str], label: &str| -> Result<String> {
        keys.iter()
            .find_map(|key| preferences.get(*key).and_then(Value::as_str))
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .with_context(|| {
                format!(
                    "{label} is not configured in {}; supply explicit --server and --token instead",
                    path.display()
                )
            })
    };
    let optional = |keys: &[&str]| text(keys, "").ok();
    // Apps that joined with a link keep every address, one per line, under
    // `progress_sync_server_urls`; older ones keep a single address.
    let servers = text(
        &[
            "flutter.progress_sync_server_urls",
            "progress_sync_server_urls",
            "flutter.progress_sync_server_url",
            "progress_sync_server_url",
        ],
        "sync server URL",
    )?
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty())
    .map(ToOwned::to_owned)
    .collect();
    Ok(AppSyncSettings {
        servers,
        pin: optional(&["flutter.progress_sync_cert_pin", "progress_sync_cert_pin"]),
        token: text(
            &["flutter.progress_sync_token", "progress_sync_token"],
            "sync token",
        )?,
    })
}

/// Pull mobile lexicon corrections from the canonical sync database into the
/// hand-maintained overlay. Tutor corrections update `word_glosses`, while
/// word-info corrections update `lexicon_entries` root/header gloss rows and,
/// when supplied, their matching `word_glosses` interlinear rows.
pub fn pull_gloss_overrides(progress: &Path, overlay: &Path) -> Result<PullGlossOverridesResult> {
    let corrections = haqor_core::progress_sync::read_gloss_overrides_file(progress)
        .with_context(|| format!("reading tutor corrections from {}", progress.display()))?;
    let lexicon_corrections = haqor_core::progress_sync::read_lexicon_entry_overrides_file(
        progress,
    )
    .with_context(|| format!("reading word-info corrections from {}", progress.display()))?;
    let valid_corrections: Vec<_> = corrections
        .iter()
        .filter(|correction| {
            let valid = !correction.surface.trim().is_empty() && !correction.gloss.trim().is_empty();
            if !valid {
                eprintln!(
                    "Skipping invalid synced tutor gloss for surface {}: surface and gloss must not be empty",
                    correction.surface
                );
            }
            valid
        })
        .collect();
    let mut value = haqor_core::lexicon_overlay::load(overlay)?;
    let word_gloss_rows = value["word_glosses"]
        .as_array_mut()
        .context("overlay `word_glosses` must be an array")?;
    let existing_word_glosses: HashSet<_> = word_gloss_rows
        .iter()
        .filter_map(|row| row["surface"].as_str())
        .collect();
    let mut new = valid_corrections
        .iter()
        .filter(|correction| !existing_word_glosses.contains(correction.surface.as_str()))
        .count();
    for correction in &valid_corrections {
        let row = word_gloss_rows
            .iter_mut()
            .find(|row| row["surface"].as_str() == Some(&correction.surface));
        let row = match row {
            Some(row) => row,
            None => {
                word_gloss_rows
                    .push(json!({"surface": correction.surface, "gloss": correction.gloss}));
                word_gloss_rows.last_mut().expect("just pushed a row")
            }
        };
        let object = row
            .as_object_mut()
            .context("overlay word gloss row must be an object")?;
        object.insert("gloss".to_string(), Value::String(correction.gloss.clone()));
        if correction.note.is_empty() {
            object.remove("note");
        } else {
            object.insert("note".to_string(), Value::String(correction.note.clone()));
        }
    }
    for correction in &lexicon_corrections {
        if !correction.reader_gloss.is_empty() {
            let row = word_gloss_rows
                .iter_mut()
                .find(|row| row["surface"].as_str() == Some(&correction.surface));
            let row = match row {
                Some(row) => row,
                None => {
                    word_gloss_rows.push(json!({"surface": correction.surface}));
                    word_gloss_rows.last_mut().expect("just pushed a row")
                }
            };
            let object = row
                .as_object_mut()
                .context("overlay word gloss row must be an object")?;
            object.insert(
                "gloss".to_string(),
                Value::String(correction.reader_gloss.clone()),
            );
        }
    }
    let rows = value["lexicon_entries"]
        .as_array_mut()
        .context("overlay `lexicon_entries` must be an array")?;
    let existing_lexicon_entries: HashSet<_> = rows
        .iter()
        .filter_map(|row| row["surface"].as_str())
        .collect();
    new += lexicon_corrections
        .iter()
        .filter(|correction| !existing_lexicon_entries.contains(correction.surface.as_str()))
        .count();
    for correction in &lexicon_corrections {
        let row = rows
            .iter_mut()
            .find(|row| row["surface"].as_str() == Some(&correction.surface));
        let row = match row {
            Some(row) => row,
            None => {
                rows.push(json!({"surface": correction.surface}));
                rows.last_mut().expect("just pushed a row")
            }
        };
        let object = row
            .as_object_mut()
            .context("overlay lexicon entry row must be an object")?;
        object.insert("root".to_string(), Value::String(correction.root.clone()));
        object.insert("gloss".to_string(), Value::String(correction.gloss.clone()));
    }
    haqor_core::lexicon_overlay::save(overlay, &value)?;
    Ok(PullGlossOverridesResult {
        total: valid_corrections.len() + lexicon_corrections.len(),
        new,
    })
}

/// Fetch the canonical progress snapshot from an authenticated LAN sync server
/// and merge its mobile lexicon corrections into the local overlay JSON.
pub fn pull_gloss_overrides_from_server(
    remote: &Remote,
    overlay: &Path,
) -> Result<PullGlossOverridesResult> {
    with_remote_progress(remote, "glosses", |progress| {
        pull_gloss_overrides(progress, overlay)
    })
}

/// Mark malformed blank tutor-gloss rows deleted in the canonical sync database.
///
/// The returned server snapshot is checked before reporting success, so an older
/// server that fails to retain tombstones cannot silently leave the bad rows live.
pub fn clear_invalid_gloss_overrides_from_server(remote: &Remote) -> Result<usize> {
    let snapshot = download_remote_snapshot(remote, "synced tutor glosses")?;
    if !haqor_core::progress_sync::is_sqlite_snapshot(&snapshot) {
        bail!("sync server returned an invalid progress snapshot");
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temporary = std::env::temp_dir().join(format!(
        "haqor-admin-clear-invalid-glosses-{}-{nonce}.db",
        std::process::id()
    ));
    std::fs::write(&temporary, snapshot)
        .with_context(|| format!("writing temporary sync snapshot {}", temporary.display()))?;
    let result = (|| {
        let count = clear_invalid_gloss_overrides_file(&temporary)?;
        if count == 0 {
            return Ok(0);
        }
        eprintln!("Clearing {count} invalid synced tutor gloss override(s) on the server");
        let merged = post_sync_snapshot(remote, &std::fs::read(&temporary)?)?;
        if !haqor_core::progress_sync::is_sqlite_snapshot(&merged) {
            bail!("sync server returned an invalid progress snapshot");
        }
        std::fs::write(&temporary, merged)?;
        if invalid_gloss_override_count(&temporary)? != 0 {
            bail!(
                "the sync server did not retain invalid-gloss tombstones; update and restart haqor-sync-server before retrying"
            );
        }
        Ok(count)
    })();
    let _ = std::fs::remove_file(&temporary);
    result
}

fn clear_invalid_gloss_overrides_file(progress: &Path) -> Result<usize> {
    let db = Connection::open(progress)
        .with_context(|| format!("opening synced progress database {}", progress.display()))?;
    let exists: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='gloss_overrides')",
        [],
        |row| row.get(0),
    )?;
    if !exists {
        return Ok(0);
    }
    let has_deleted: bool = db
        .prepare("PRAGMA table_info(gloss_overrides)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .iter()
        .any(|column| column == "deleted");
    if !has_deleted {
        db.execute_batch(
            "ALTER TABLE gloss_overrides ADD COLUMN deleted INTEGER NOT NULL DEFAULT 0",
        )?;
    }
    let next_epoch: i64 = db.query_row(
        "SELECT MAX(COALESCE(MAX(updated_epoch) + 1, 0), ?1) FROM gloss_overrides",
        [SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64],
        |row| row.get(0),
    )?;
    Ok(db.execute(
        "UPDATE gloss_overrides SET deleted = 1, updated_epoch = ?1
         WHERE deleted = 0 AND (TRIM(surface) = '' OR TRIM(gloss) = '')",
        [next_epoch],
    )?)
}

fn invalid_gloss_override_count(progress: &Path) -> Result<usize> {
    let db = Connection::open_with_flags(progress, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let exists: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='gloss_overrides')",
        [],
        |row| row.get(0),
    )?;
    if !exists {
        return Ok(0);
    }
    let has_deleted: bool = db
        .prepare("PRAGMA table_info(gloss_overrides)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .iter()
        .any(|column| column == "deleted");
    let active_filter = if has_deleted { "deleted = 0 AND " } else { "" };
    let count: i64 = db.query_row(
        &format!(
            "SELECT COUNT(*) FROM gloss_overrides WHERE {active_filter}(TRIM(surface) = '' OR TRIM(gloss) = '')"
        ),
        [],
        |row| row.get(0),
    )?;
    usize::try_from(count).context("invalid gloss override count exceeds usize")
}

/// Export the synchronised mobile bug/idea log as deterministic, pretty JSON.
pub fn pull_issue_reports(progress: &Path, output: &Path) -> Result<usize> {
    if !haqor_core::progress_sync::has_issue_reports_file(progress)
        .with_context(|| format!("checking issue-report support in {}", progress.display()))?
    {
        bail!(
            "the synced progress snapshot has no issue_reports table; the running \
             haqor-sync-server is out of date. Update and restart it, then sync \
             the app again; reports remain saved on the device"
        );
    }
    let reports = haqor_core::progress_sync::read_issue_reports_file(progress)
        .with_context(|| format!("reading issue reports from {}", progress.display()))?;
    let rows = reports
        .iter()
        .map(|report| {
            let context: Value = serde_json::from_str(&report.context_json)
                .with_context(|| format!("parsing context for issue report {}", report.id))?;
            Ok(json!({
                "id": report.id,
                "type": report.report_type,
                "note": report.note,
                "createdEpoch": report.created_epoch,
                "updatedEpoch": report.updated_epoch,
                "context": context,
            }))
        })
        .collect::<Result<Vec<_>>>()?;
    let rendered = serde_json::to_string_pretty(&json!({"issueReports": rows}))? + "\n";
    let file_name = output
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("issue_reports.json");
    let temporary = output.with_file_name(format!(".{file_name}.{}.tmp", std::process::id()));
    std::fs::write(&temporary, rendered.as_bytes())
        .with_context(|| format!("writing temporary issue log {}", temporary.display()))?;
    if let Err(error) = std::fs::rename(&temporary, output) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("replacing issue log {}", output.display()));
    }
    Ok(reports.len())
}

/// Fetch the canonical progress snapshot from the LAN server and export its
/// issue/idea log to a local JSON file.
pub fn pull_issue_reports_from_server(remote: &Remote, output: &Path) -> Result<usize> {
    with_remote_progress(remote, "issues", |progress| {
        pull_issue_reports(progress, output)
    })
}

/// Run an interactive terminal review of the issue log in a local progress
/// snapshot. Pressing `s` in the review marks selected reports resolved in
/// that snapshot; tombstones prevent stale devices from restoring them.
pub fn review_issue_reports(progress: &Path, output: &Path) -> Result<usize> {
    let reports = haqor_core::progress_sync::read_issue_reports_file(progress)
        .with_context(|| format!("reading issue reports from {}", progress.display()))?;
    issue_tui::review(
        reports,
        " App issue reports ",
        |action, _current| match action {
            issue_tui::Action::Pull => {
                let count = pull_issue_reports(progress, output)?;
                Ok(issue_tui::ActionResult {
                    reports: haqor_core::progress_sync::read_issue_reports_file(progress)?,
                    resolved: 0,
                    message: format!("Pulled {count} issue report(s) to {}", output.display()),
                })
            }
            issue_tui::Action::Edit { id, note } => {
                let updated_epoch = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
                let changed = haqor_core::progress_sync::update_issue_report_note_file(
                    progress,
                    &id,
                    &note,
                    updated_epoch,
                )?;
                if changed == 0 {
                    bail!("issue report {id} is no longer active");
                }
                Ok(issue_tui::ActionResult {
                    reports: haqor_core::progress_sync::read_issue_reports_file(progress)?,
                    resolved: 0,
                    message: "Updated issue report note locally".to_string(),
                })
            }
            issue_tui::Action::Sync(selected) => {
                let updated_epoch = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
                let count = haqor_core::progress_sync::resolve_issue_reports_file(
                    progress,
                    &selected,
                    updated_epoch,
                )
                .with_context(|| format!("resolving issue reports in {}", progress.display()))?;
                Ok(issue_tui::ActionResult {
                    reports: haqor_core::progress_sync::read_issue_reports_file(progress)?,
                    resolved: count,
                    message: format!("Resolved {count} issue report(s) locally"),
                })
            }
        },
    )
}

/// Review the server's live issue log, then upload the selected resolution
/// tombstones through the normal authenticated progress-sync route.
pub fn review_issue_reports_from_server(remote: &Remote, output: &Path) -> Result<usize> {
    eprintln!(
        "Downloading app issue reports from {}",
        remote.servers.join(" or ")
    );
    let snapshot = download_remote_snapshot(remote, "app issue reports")?;
    if !haqor_core::progress_sync::is_sqlite_snapshot(&snapshot) {
        bail!("sync server returned an invalid progress snapshot");
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temporary = std::env::temp_dir().join(format!(
        "haqor-admin-review-issues-{}-{nonce}.db",
        std::process::id()
    ));
    std::fs::write(&temporary, snapshot)
        .with_context(|| format!("writing temporary sync snapshot {}", temporary.display()))?;
    let result = (|| {
        let reports = haqor_core::progress_sync::read_issue_reports_file(&temporary)?;
        issue_tui::review(
            reports,
            " App issue reports ",
            |action, current| match action {
                issue_tui::Action::Pull => {
                    let snapshot = download_remote_snapshot(remote, "app issue reports")?;
                    std::fs::write(&temporary, snapshot)?;
                    let count = pull_issue_reports(&temporary, output)?;
                    Ok(issue_tui::ActionResult {
                        reports: haqor_core::progress_sync::read_issue_reports_file(&temporary)?,
                        resolved: 0,
                        message: format!("Pulled {count} issue report(s) to {}", output.display()),
                    })
                }
                issue_tui::Action::Edit { id, note } => {
                    let updated_epoch =
                        SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
                    let changed = haqor_core::progress_sync::update_issue_report_note_file(
                        &temporary,
                        &id,
                        &note,
                        updated_epoch,
                    )?;
                    if changed == 0 {
                        bail!("issue report {id} is no longer active");
                    }
                    let merged = post_sync_snapshot(remote, &std::fs::read(&temporary)?)?;
                    if !haqor_core::progress_sync::is_sqlite_snapshot(&merged) {
                        bail!("sync server returned an invalid progress snapshot");
                    }
                    std::fs::write(&temporary, merged)?;
                    Ok(issue_tui::ActionResult {
                        reports: haqor_core::progress_sync::read_issue_reports_file(&temporary)?,
                        resolved: 0,
                        message: "Updated and synced issue report note".to_string(),
                    })
                }
                issue_tui::Action::Sync(selected) => {
                    let updated_epoch =
                        SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
                    haqor_core::progress_sync::resolve_issue_reports_file(
                        &temporary,
                        &selected,
                        updated_epoch,
                    )?;
                    eprintln!(
                        "Syncing {} resolved app issue report(s) back to the server",
                        selected.len()
                    );
                    let merged = post_sync_snapshot(remote, &std::fs::read(&temporary)?)?;
                    if !haqor_core::progress_sync::is_sqlite_snapshot(&merged) {
                        bail!("sync server returned an invalid progress snapshot");
                    }
                    std::fs::write(&temporary, merged)?;
                    let merged_reports =
                        haqor_core::progress_sync::read_issue_reports_file(&temporary)?;
                    if selected.iter().any(|id| {
                        current.iter().any(|report| report.id == *id)
                            && merged_reports.iter().any(|report| report.id == *id)
                    }) {
                        bail!(
                            "the sync server did not retain resolved issue reports; update and restart \
                         haqor-sync-server before resolving reports"
                        );
                    }
                    Ok(issue_tui::ActionResult {
                        reports: merged_reports,
                        resolved: selected.len(),
                        message: format!("Synced {} resolved issue report(s)", selected.len()),
                    })
                }
            },
        )
    })();
    let _ = std::fs::remove_file(&temporary);
    result
}

fn download_remote_snapshot(remote: &Remote, purpose: &str) -> Result<Vec<u8>> {
    eprintln!("Downloading {purpose} from {}", remote.servers.join(" or "));
    let snapshot = match fetch_sync_snapshot(remote) {
        Ok(snapshot) => snapshot,
        Err(error) if error.to_string().contains("404 Not Found") => {
            eprintln!(
                "Sync server does not support snapshot downloads; using its compatible sync route"
            );
            post_sync_snapshot(remote, &empty_progress_snapshot()?)?
        }
        Err(error) => return Err(error),
    };
    if !haqor_core::progress_sync::is_sqlite_snapshot(&snapshot) {
        bail!("sync server returned an invalid progress snapshot");
    }
    Ok(snapshot)
}

fn with_remote_progress<T>(
    remote: &Remote,
    purpose: &str,
    operation: impl FnOnce(&Path) -> Result<T>,
) -> Result<T> {
    eprintln!(
        "Pulling synced {purpose} from {}",
        remote.servers.join(" or ")
    );
    let snapshot = match fetch_sync_snapshot(remote) {
        Ok(snapshot) => snapshot,
        Err(error) if error.to_string().contains("404 Not Found") => {
            eprintln!(
                "Sync server does not support snapshot downloads; using its compatible sync route"
            );
            let empty_snapshot = empty_progress_snapshot()?;
            post_sync_snapshot(remote, &empty_snapshot)?
        }
        Err(error) => return Err(error),
    };
    if !haqor_core::progress_sync::is_sqlite_snapshot(&snapshot) {
        bail!("sync server returned an invalid progress snapshot");
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temporary = std::env::temp_dir().join(format!(
        "haqor-admin-pull-{purpose}-{}-{nonce}.db",
        std::process::id(),
    ));
    std::fs::write(&temporary, snapshot)
        .with_context(|| format!("writing temporary sync snapshot {}", temporary.display()))?;
    let result = operation(&temporary);
    let _ = std::fs::remove_file(&temporary);
    result
}

fn fetch_sync_snapshot(remote: &Remote) -> Result<Vec<u8>> {
    Ok(remote.request("GET", None)?.0)
}

/// An empty, fully initialized snapshot safely exercises a pre-download sync
/// server's POST route: merging it cannot change any learner data, and the
/// server returns its canonical snapshot in response.
fn empty_progress_snapshot() -> Result<Vec<u8>> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let temporary = std::env::temp_dir().join(format!(
        "haqor-admin-empty-progress-{}-{nonce}.db",
        std::process::id()
    ));
    let result = (|| {
        let db = Connection::open_in_memory()?;
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [temporary.to_string_lossy().as_ref()],
        )?;
        haqor_core::tutor::init_progress_schema(&db)?;
        drop(db);
        std::fs::read(&temporary).context("reading empty progress snapshot")
    })();
    let _ = std::fs::remove_file(&temporary);
    result
}

fn post_sync_snapshot(remote: &Remote, snapshot: &[u8]) -> Result<Vec<u8>> {
    Ok(remote.request("POST", Some(snapshot))?.0)
}

pub fn serve(bind: SocketAddr, overlay: PathBuf, lexicon: PathBuf, hebrew: PathBuf) -> Result<()> {
    if !bind.ip().is_loopback() {
        bail!(
            "refusing to expose the unauthenticated overlay editor on non-loopback address {bind}"
        );
    }
    haqor_core::lexicon_overlay::load(&overlay)?;
    read_lexicon(&lexicon)?;
    read_ambiguous(&hebrew)?;
    let listener =
        TcpListener::bind(bind).with_context(|| format!("binding admin server to {bind}"))?;
    eprintln!("Overlay editor: http://{bind}");
    eprintln!("Editing: {}", overlay.display());
    eprintln!("Browsing: {}", lexicon.display());
    eprintln!("Reviewing: {}", hebrew.display());
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let path = overlay.clone();
                let lexicon = lexicon.clone();
                let hebrew = hebrew.clone();
                std::thread::spawn(move || {
                    if let Err(error) = handle(stream, &path, &lexicon, &hebrew) {
                        eprintln!("overlay editor request failed: {error:#}");
                    }
                });
            }
            Err(error) => eprintln!("overlay editor connection failed: {error}"),
        }
    }
    Ok(())
}

fn handle(mut stream: TcpStream, overlay: &Path, lexicon: &Path, hebrew: &Path) -> Result<()> {
    let (method, target, body) = read_request(&mut stream)?;
    match (method.as_str(), target.as_str()) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", EDITOR),
        ("GET", "/api/overlay") => match std::fs::read_to_string(overlay) {
            Ok(body) => respond(&mut stream, 200, "application/json; charset=utf-8", &body),
            Err(error) => error_response(&mut stream, 500, &error.to_string()),
        },
        ("GET", "/api/lexicon") => match read_lexicon(lexicon) {
            Ok(value) => respond(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &value.to_string(),
            ),
            Err(error) => error_response(&mut stream, 500, &format!("{error:#}")),
        },
        ("GET", "/api/ambiguous") => match read_ambiguous(hebrew) {
            Ok(value) => respond(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &value.to_string(),
            ),
            Err(error) => error_response(&mut stream, 500, &format!("{error:#}")),
        },
        ("PUT", "/api/overlay") => match serde_json::from_slice(&body)
            .context("request body is not valid JSON")
            .and_then(|value| haqor_core::lexicon_overlay::save(overlay, &value))
        {
            Ok(_) => respond(
                &mut stream,
                200,
                "application/json; charset=utf-8",
                &json!({"ok": true}).to_string(),
            ),
            Err(error) => error_response(&mut stream, 400, &format!("{error:#}")),
        },
        _ => error_response(&mut stream, 404, "not found"),
    }
}

fn read_ambiguous(path: &Path) -> Result<serde_json::Value> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("opening Hebrew database {}", path.display()))?;
    let mut statement = db.prepare(
        "WITH chosen AS (
           SELECT surface_id FROM surface
           WHERE n_candidates > 1 AND lexical_class IS NULL AND language IS NULL
           ORDER BY occurrences DESC, surface_id LIMIT 500
         )
         SELECT s.surface_id, s.text, s.occurrences, a.analysis_id, 'verb',
                a.root, a.binyan, a.form, a.pgn, a.prefix, a.vav_consecutive,
                a.obj_suffix, a.attested, '', '', ''
         FROM chosen c JOIN surface s USING(surface_id) JOIN analyses a USING(surface_id)
         UNION ALL
         SELECT s.surface_id, s.text, s.occurrences, n.analysis_id, 'noun',
                '', '', '', '', n.prefix, 0, '', 1, n.stem, n.kind, n.label
         FROM chosen c JOIN surface s USING(surface_id) JOIN noun_analyses n USING(surface_id)
         ORDER BY 3 DESC, 1, 5 DESC, 4",
    )?;
    let mut surfaces: Vec<serde_json::Value> = Vec::new();
    let mut identities = HashSet::new();
    let mapped = statement.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            json!({"analysis_id": row.get::<_, i64>(3)?, "analysis_type": row.get::<_, String>(4)?,
          "root": row.get::<_, String>(5)?, "binyan": row.get::<_, String>(6)?,
          "form": row.get::<_, String>(7)?, "pgn": row.get::<_, String>(8)?,
          "prefix": row.get::<_, String>(9)?, "vav_consecutive": row.get::<_, i64>(10)? != 0,
          "obj_suffix": row.get::<_, String>(11)?, "attested": row.get::<_, i64>(12)? != 0,
          "stem": row.get::<_, String>(13)?, "kind": row.get::<_, String>(14)?,
          "label": row.get::<_, String>(15)?}),
        ))
    })?;
    for row in mapped {
        let (id, text, occurrences, analysis) = row?;
        if surfaces.last().and_then(|v| v["surface_id"].as_i64()) != Some(id) {
            surfaces.push(json!({"surface_id": id, "surface": text, "occurrences": occurrences, "analyses": []}));
            identities.clear();
        }
        let fields: &[&str] = if analysis["analysis_type"] == "noun" {
            &["analysis_type", "stem", "kind", "label", "prefix"]
        } else {
            &[
                "analysis_type",
                "root",
                "binyan",
                "form",
                "pgn",
                "prefix",
                "vav_consecutive",
                "obj_suffix",
            ]
        };
        let identity = fields
            .iter()
            .map(|field| analysis[*field].to_string())
            .collect::<Vec<_>>()
            .join("\u{1f}");
        if !identities.insert(identity) {
            continue;
        }
        surfaces.last_mut().unwrap()["analyses"]
            .as_array_mut()
            .unwrap()
            .push(analysis);
    }
    Ok(json!({"surfaces": surfaces}))
}

fn read_lexicon(path: &Path) -> Result<serde_json::Value> {
    let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("opening lexicon database {}", path.display()))?;
    let mut rows = Vec::new();
    {
        let mut statement = db.prepare(
            "SELECT 'BDB', bdb_id, word, root, gloss FROM bdb
             WHERE word IS NOT NULL AND word <> '' AND gloss IS NOT NULL AND gloss <> ''
             UNION ALL
             SELECT 'Strong', 'H' || strong, word, '', gloss FROM english
             WHERE word IS NOT NULL AND word <> '' AND gloss IS NOT NULL AND gloss <> ''
             ORDER BY 3, 1, 2",
        )?;
        let mapped = statement.query_map([], |row| {
            Ok(json!({
                "source": row.get::<_, String>(0)?,
                "id": row.get::<_, String>(1)?,
                "surface": row.get::<_, String>(2)?,
                "root": row.get::<_, String>(3)?,
                "gloss": row.get::<_, String>(4)?,
            }))
        })?;
        for row in mapped {
            rows.push(row?);
        }
    }
    Ok(json!({"entries": rows}))
}

fn read_request(stream: &mut TcpStream) -> Result<(String, String, Vec<u8>)> {
    let mut data = Vec::new();
    let mut chunk = [0_u8; 8192];
    let header_end;
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            bail!("connection closed before request headers");
        }
        data.extend_from_slice(&chunk[..read]);
        if data.len() > MAX_REQUEST_BYTES {
            bail!("request exceeds {MAX_REQUEST_BYTES} bytes");
        }
        if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = end + 4;
            break;
        }
    }
    let headers =
        std::str::from_utf8(&data[..header_end]).context("request headers are not UTF-8")?;
    let mut lines = headers.split("\r\n");
    let mut request_line = lines.next().unwrap_or_default().split_whitespace();
    let method = request_line
        .next()
        .context("missing HTTP method")?
        .to_string();
    let target = request_line
        .next()
        .context("missing request target")?
        .split('?')
        .next()
        .unwrap()
        .to_string();
    let content_length = lines
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map(|(_, value)| value.trim().parse::<usize>())
        .transpose()
        .context("invalid Content-Length")?
        .unwrap_or(0);
    if header_end + content_length > MAX_REQUEST_BYTES {
        bail!("request exceeds {MAX_REQUEST_BYTES} bytes");
    }
    while data.len() < header_end + content_length {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            bail!("connection closed before request body");
        }
        data.extend_from_slice(&chunk[..read]);
    }
    Ok((
        method,
        target,
        data[header_end..header_end + content_length].to_vec(),
    ))
}

fn error_response(stream: &mut TcpStream, status: u16, message: &str) -> Result<()> {
    respond(
        stream,
        status,
        "application/json; charset=utf-8",
        &json!({"ok": false, "error": message}).to_string(),
    )
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) -> Result<()> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "Internal Server Error",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_exposes_structured_overlay_controls() {
        assert!(EDITOR.contains("Add lexicon entry"));
        assert!(EDITOR.contains("Add word gloss"));
        assert!(EDITOR.contains("Proper name"));
        assert!(EDITOR.contains("Imported glosses"));
        assert!(EDITOR.contains("Create overlay"));
        assert!(EDITOR.contains("Ambiguous analyses"));
        assert!(!EDITOR.contains("Lexicon overlay JSON"));
    }

    fn request(path: &Path, lexicon: &Path, request: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let overlay = path.to_owned();
        let lexicon = lexicon.to_owned();
        let hebrew = lexicon.clone();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            handle(stream, &overlay, &lexicon, &hebrew).unwrap();
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        server.join().unwrap();
        response
    }

    #[test]
    #[ignore = "requires loopback sockets, which some build sandboxes disable"]
    fn api_reads_and_validates_saves() {
        let path = std::env::temp_dir().join(format!("haqor-admin-{}.json", std::process::id()));
        let original = json!({"lexicon_entries": [], "word_glosses": [], "primary_analyses": []});
        std::fs::write(&path, serde_json::to_string(&original).unwrap()).unwrap();
        let lexicon =
            std::env::temp_dir().join(format!("haqor-admin-lexicon-{}.db", std::process::id()));
        let db = Connection::open(&lexicon).unwrap();
        db.execute_batch(
            "CREATE TABLE bdb(bdb_id TEXT, word TEXT, root TEXT, gloss TEXT);
             CREATE TABLE english(strong INTEGER, word TEXT, gloss TEXT);
             INSERT INTO bdb VALUES ('a.b', 'אָב', 'אב', 'father');",
        )
        .unwrap();
        drop(db);

        let response = request(
            &path,
            &lexicon,
            "GET /api/overlay HTTP/1.1\r\nHost: localhost\r\n\r\n".into(),
        );
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.contains("word_glosses"));

        let invalid = r#"{"lexicon_entries":[],"word_glosses":[{}]}"#;
        let response = request(
            &path,
            &lexicon,
            format!(
                "PUT /api/overlay HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{invalid}",
                invalid.len()
            ),
        );
        assert!(response.starts_with("HTTP/1.1 400 Bad Request"));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&path).unwrap())
                .unwrap(),
            original
        );
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(lexicon).unwrap();
    }

    #[test]
    fn lexicon_catalogue_reads_imported_glosses() {
        let path =
            std::env::temp_dir().join(format!("haqor-admin-catalogue-{}.db", std::process::id()));
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE bdb(bdb_id TEXT, word TEXT, root TEXT, gloss TEXT);
             CREATE TABLE english(strong INTEGER, word TEXT, gloss TEXT);
             INSERT INTO bdb VALUES ('a.b', 'אָב', 'אב', 'father');
             INSERT INTO english VALUES (1, 'אָב', 'father');",
        )
        .unwrap();
        drop(db);
        let value = read_lexicon(&path).unwrap();
        assert_eq!(value["entries"].as_array().unwrap().len(), 2);
        assert_eq!(value["entries"][0]["surface"], "אָב");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn ambiguity_catalogue_includes_noun_candidates() {
        let path =
            std::env::temp_dir().join(format!("haqor-admin-ambiguity-{}.db", std::process::id()));
        let db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE surface(surface_id INTEGER, text TEXT, occurrences INTEGER,
                n_candidates INTEGER, lexical_class TEXT, language TEXT);
             CREATE TABLE analyses(analysis_id INTEGER, surface_id INTEGER, root TEXT,
                binyan TEXT, form TEXT, pgn TEXT, prefix TEXT, vav_consecutive INTEGER,
                obj_suffix TEXT, attested INTEGER);
             CREATE TABLE noun_analyses(analysis_id INTEGER, surface_id INTEGER, stem TEXT,
                kind TEXT, label TEXT, prefix TEXT);
             INSERT INTO surface VALUES (1, 'אִישׁ', 10, 2, NULL, NULL);
             INSERT INTO analyses VALUES (1, 1, 'איש', 'Qal', 'Imperative', '2ms', '', 0, '', 1);
             INSERT INTO noun_analyses VALUES (2, 1, 'אִישׁ', 'Masculine', 'Irregular (man)', '');
             INSERT INTO noun_analyses VALUES (3, 1, 'אִישׁ', 'Masculine', 'Irregular (man)', '');",
        )
        .unwrap();
        drop(db);
        let value = read_ambiguous(&path).unwrap();
        let analyses = value["surfaces"][0]["analyses"].as_array().unwrap();
        assert!(analyses.iter().any(|a| a["analysis_type"] == "verb"));
        assert!(analyses.iter().any(|a| a["analysis_type"] == "noun"));
        assert_eq!(analyses.len(), 2, "equivalent noun rows are deduplicated");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn pull_merges_mobile_glosses_without_losing_name_metadata() -> Result<()> {
        let base = std::env::temp_dir().join(format!("haqor-admin-pull-{}", std::process::id()));
        let overlay = base.with_extension("json");
        let progress = base.with_extension("db");
        let _ = std::fs::remove_file(&overlay);
        let _ = std::fs::remove_file(&progress);
        std::fs::write(
            &overlay,
            r#"{"lexicon_entries":[],"word_glosses":[{"surface":"דָּבָר","gloss":"word","is_name":true}],"primary_analyses":[]}"#,
        )?;
        let db = Connection::open(&progress)?;
        db.execute_batch(
            "CREATE TABLE gloss_overrides(surface TEXT PRIMARY KEY, gloss TEXT NOT NULL,
                note TEXT NOT NULL DEFAULT '', updated_epoch INTEGER NOT NULL);
             INSERT INTO gloss_overrides VALUES ('דָּבָר', 'matter', 'In this context.', 1);
             INSERT INTO gloss_overrides VALUES ('טוֹב', 'good', '', 2);
             INSERT INTO gloss_overrides VALUES ('שָׁבוּר', '', '', 3);
             CREATE TABLE lexicon_entry_overrides(
                surface TEXT PRIMARY KEY, root TEXT NOT NULL DEFAULT '',
                gloss TEXT NOT NULL, reader_gloss TEXT NOT NULL DEFAULT '',
                updated_epoch INTEGER NOT NULL);
             INSERT INTO lexicon_entry_overrides
                VALUES ('דָּבָר', 'דבר', 'speech, word', 'thing', 4);",
        )?;
        drop(db);

        assert_eq!(
            pull_gloss_overrides(&progress, &overlay)?,
            PullGlossOverridesResult { total: 3, new: 2 }
        );
        let value: Value = serde_json::from_str(&std::fs::read_to_string(&overlay)?)?;
        let rows = value["word_glosses"].as_array().unwrap();
        assert_eq!(rows[0]["gloss"], "thing");
        assert_eq!(rows[0]["note"], "In this context.");
        assert_eq!(rows[0]["is_name"], true);
        assert_eq!(rows[1]["surface"], "טוֹב");
        assert!(rows[1].get("note").is_none());
        assert!(rows.iter().all(|row| row["surface"] != "שָׁבוּר"));
        let entry = &value["lexicon_entries"][0];
        assert_eq!(entry["surface"], "דָּבָר");
        assert_eq!(entry["root"], "דבר");
        assert_eq!(entry["gloss"], "speech, word");
        assert_eq!(
            pull_gloss_overrides(&progress, &overlay)?,
            PullGlossOverridesResult { total: 3, new: 0 }
        );
        std::fs::remove_file(overlay)?;
        std::fs::remove_file(progress)?;
        Ok(())
    }

    #[test]
    fn clear_invalid_glosses_marks_only_blank_rows_deleted() -> Result<()> {
        let progress = std::env::temp_dir().join(format!(
            "haqor-admin-clear-invalid-glosses-{}.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&progress);
        let db = Connection::open(&progress)?;
        db.execute_batch(
            "CREATE TABLE gloss_overrides(
                surface TEXT PRIMARY KEY, gloss TEXT NOT NULL, note TEXT NOT NULL DEFAULT '',
                updated_epoch INTEGER NOT NULL
             );
             INSERT INTO gloss_overrides VALUES ('טוֹב', 'good', '', 1);
             INSERT INTO gloss_overrides VALUES ('אֵל', '', '', 2);
             INSERT INTO gloss_overrides VALUES ('', 'blank surface', '', 3);",
        )?;
        drop(db);

        assert_eq!(invalid_gloss_override_count(&progress)?, 2);
        assert_eq!(clear_invalid_gloss_overrides_file(&progress)?, 2);
        assert_eq!(invalid_gloss_override_count(&progress)?, 0);
        let db = Connection::open(&progress)?;
        assert_eq!(
            db.query_row(
                "SELECT deleted FROM gloss_overrides WHERE surface = 'טוֹב'",
                [],
                |row| row.get::<_, i64>(0),
            )?,
            0
        );
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM gloss_overrides WHERE deleted = 1",
                [],
                |row| { row.get::<_, i64>(0) }
            )?,
            2
        );
        std::fs::remove_file(progress)?;
        Ok(())
    }

    #[test]
    fn pull_exports_issue_reports_with_structured_context() -> Result<()> {
        let base =
            std::env::temp_dir().join(format!("haqor-admin-pull-issues-{}", std::process::id()));
        let progress = base.with_extension("db");
        let output = base.with_extension("json");
        let _ = std::fs::remove_file(&progress);
        let _ = std::fs::remove_file(&output);
        let db = Connection::open(&progress)?;
        db.execute_batch(
            "CREATE TABLE issue_reports(
                id TEXT PRIMARY KEY, report_type TEXT NOT NULL, note TEXT NOT NULL,
                context_json TEXT NOT NULL, created_epoch INTEGER NOT NULL,
                updated_epoch INTEGER NOT NULL);
             INSERT INTO issue_reports VALUES (
                'phone-1', 'bug', 'Wrong answer shown',
                '{\"source\":\"tutor_card\",\"card\":{\"kind\":\"review_word\"}}',
                100, 100);",
        )?;
        drop(db);

        assert_eq!(pull_issue_reports(&progress, &output)?, 1);
        let value: Value = serde_json::from_str(&std::fs::read_to_string(&output)?)?;
        let report = &value["issueReports"][0];
        assert_eq!(report["id"], "phone-1");
        assert_eq!(report["type"], "bug");
        assert_eq!(report["context"]["source"], "tutor_card");
        assert_eq!(report["context"]["card"]["kind"], "review_word");

        std::fs::remove_file(progress)?;
        std::fs::remove_file(output)?;
        Ok(())
    }

    #[test]
    fn pull_issues_rejects_a_legacy_server_snapshot() -> Result<()> {
        let base = std::env::temp_dir().join(format!(
            "haqor-admin-pull-legacy-issues-{}",
            std::process::id()
        ));
        let progress = base.with_extension("db");
        let output = base.with_extension("json");
        let _ = std::fs::remove_file(&progress);
        let _ = std::fs::remove_file(&output);
        Connection::open(&progress)?
            .execute_batch("CREATE TABLE legacy_progress(value INTEGER NOT NULL);")?;

        let error = pull_issue_reports(&progress, &output).unwrap_err();
        assert!(error.to_string().contains("sync-server is out of date"));
        assert!(!output.exists());

        std::fs::remove_file(progress)?;
        Ok(())
    }

    #[test]
    fn reads_flutter_sync_settings_without_exposing_the_token() -> Result<()> {
        let preferences = std::env::temp_dir().join(format!(
            "haqor-admin-preferences-{}-{}.json",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        std::fs::write(
            &preferences,
            r#"{"flutter.progress_sync_server_url":" http://192.168.1.10:8788 ","flutter.progress_sync_token":" secret "}"#,
        )?;
        assert_eq!(
            read_app_sync_settings(&preferences)?,
            AppSyncSettings {
                servers: vec!["http://192.168.1.10:8788".to_string()],
                pin: None,
                token: "secret".to_string(),
            }
        );
        std::fs::remove_file(preferences)?;
        Ok(())
    }

    #[test]
    fn reads_every_joined_address_and_the_certificate_pin() -> Result<()> {
        let preferences = std::env::temp_dir().join(format!(
            "haqor-admin-preferences-multi-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &preferences,
            r#"{"flutter.progress_sync_server_url":"https://10.0.0.2:8788",
                "flutter.progress_sync_server_urls":"https://10.0.0.2:8788\nhttps://sync-host.lan:8788\n",
                "flutter.progress_sync_cert_pin":"ab12",
                "flutter.progress_sync_token":"secret"}"#,
        )?;
        assert_eq!(
            read_app_sync_settings(&preferences)?,
            AppSyncSettings {
                servers: vec![
                    "https://10.0.0.2:8788".to_string(),
                    "https://sync-host.lan:8788".to_string()
                ],
                pin: Some("ab12".to_string()),
                token: "secret".to_string(),
            }
        );
        std::fs::remove_file(preferences)?;
        Ok(())
    }

    #[test]
    fn empty_snapshot_fallback_preserves_server_progress() -> Result<()> {
        let base =
            std::env::temp_dir().join(format!("haqor-admin-empty-snapshot-{}", std::process::id()));
        let canonical = base.with_extension("canonical.db");
        let incoming = base.with_extension("incoming.db");
        let _ = std::fs::remove_file(&canonical);
        let _ = std::fs::remove_file(&incoming);
        let db = Connection::open_in_memory()?;
        db.execute(
            "ATTACH DATABASE ?1 AS progress",
            [canonical.to_string_lossy().as_ref()],
        )?;
        haqor_core::tutor::init_progress_schema(&db)?;
        db.execute(
            "INSERT INTO progress.gloss_overrides(surface, gloss, note, updated_epoch)
             VALUES ('דָּבָר', 'word', '', 1)",
            [],
        )?;
        drop(db);

        std::fs::write(&incoming, empty_progress_snapshot()?)?;
        haqor_core::progress_sync::merge_progress_files(&canonical, &incoming)?;
        let canonical_db = Connection::open(&canonical)?;
        assert_eq!(
            canonical_db.query_row(
                "SELECT gloss FROM gloss_overrides WHERE surface = 'דָּבָר'",
                [],
                |row| row.get::<_, String>(0),
            )?,
            "word"
        );
        std::fs::remove_file(canonical)?;
        std::fs::remove_file(incoming)?;
        Ok(())
    }

    #[test]
    fn default_settings_follow_xdg_data_home_and_migrate_the_template_id() -> Result<()> {
        let data_home = std::env::temp_dir().join(format!(
            "haqor-admin-xdg-{}-{}",
            std::process::id(),
            std::thread::current().name().unwrap_or("test")
        ));
        let legacy = shared_preferences_path(&data_home, LEGACY_APP_ID);
        std::fs::create_dir_all(legacy.parent().unwrap())?;
        std::fs::write(
            &legacy,
            r#"{"flutter.progress_sync_server_url":"http://sync:8788","flutter.progress_sync_token":"token"}"#,
        )?;
        assert_eq!(
            read_app_sync_settings_from_data_home(&data_home)?,
            AppSyncSettings {
                servers: vec!["http://sync:8788".to_string()],
                pin: None,
                token: "token".to_string(),
            }
        );
        assert_eq!(
            shared_preferences_path(&data_home, APP_ID),
            data_home.join("org.haqor/shared_preferences.json")
        );
        std::fs::remove_dir_all(data_home)?;
        Ok(())
    }
}
