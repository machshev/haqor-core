//! An ecclesia's programme of meetings, shared by the learners who belong to it.
//!
//! Each ecclesia is a directory, `<ecclesias>/<id>/`, beside the users
//! directory. `ecclesia.json` holds its name and members, and
//! `programme.json` its meetings, one record for each. A record is a
//! document the app owns and this server does not read, with a revision that
//! sorts by time; the newer revision wins, and an empty document is a
//! retained deletion. The directories are read on every request, so
//! membership changes need no restart.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::{list_users, validate_user_name, write_atomic};

pub const MAX_REQUEST_BYTES: usize = 8 * 1024 * 1024;
const MAX_ID_BYTES: usize = 200;
const MAX_DOCUMENT_BYTES: usize = 64 * 1024;
const MAX_RECORDS: usize = 20_000;
/// Digits of a revision: microseconds since 1970, zero-padded so that
/// revisions sort as text.
const REVISION_DIGITS: usize = 20;

/// Records by id, each a revision and a document.
pub type Records = BTreeMap<String, (String, String)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Editor,
    Reader,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Editor => "editor",
            Role::Reader => "reader",
        }
    }

    fn parse(text: &str) -> Result<Self> {
        match text {
            "editor" => Ok(Role::Editor),
            "reader" => Ok(Role::Reader),
            _ => bail!("unknown role {text:?}"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Ecclesia {
    pub name: String,
    pub members: BTreeMap<String, Role>,
}

/// The ecclesias directory that goes with a users directory.
pub fn dir_beside(users_dir: &Path) -> PathBuf {
    users_dir.with_file_name("ecclesias")
}

fn read_ecclesia(dir: &Path) -> Result<Option<Ecclesia>> {
    let path = dir.join("ecclesia.json");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).with_context(|| format!("reading {}", path.display())),
    };
    let value: Value =
        serde_json::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    let mut members = BTreeMap::new();
    for (member, role) in value["members"].as_object().into_iter().flatten() {
        members.insert(
            member.clone(),
            Role::parse(role.as_str().unwrap_or_default())
                .with_context(|| format!("reading {}", path.display()))?,
        );
    }
    Ok(Some(Ecclesia {
        name: value["name"].as_str().unwrap_or_default().to_string(),
        members,
    }))
}

fn read_records(dir: &Path) -> Result<Records> {
    let path = dir.join("programme.json");
    match fs::read(&path) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).with_context(|| format!("reading {}", path.display()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Records::new()),
        Err(error) => Err(error).with_context(|| format!("reading {}", path.display())),
    }
}

/// Create the ecclesia `id` or change its name and members.
pub fn update(
    users_dir: &Path,
    id: &str,
    name: Option<&str>,
    editors: &[String],
    readers: &[String],
    removed: &[String],
) -> Result<Ecclesia> {
    validate_user_name(id).context("the ecclesia's short name")?;
    let learners = list_users(users_dir)?;
    let dir = dir_beside(users_dir).join(id);
    let existing = read_ecclesia(&dir)?;
    let changed = existing.is_none()
        || name.is_some()
        || !(editors.is_empty() && readers.is_empty() && removed.is_empty());
    let mut ecclesia = existing.unwrap_or(Ecclesia {
        name: id.to_string(),
        members: BTreeMap::new(),
    });
    if let Some(name) = name {
        ensure!(!name.trim().is_empty(), "--name is empty");
        ecclesia.name = name.trim().to_string();
    }
    for (members, role) in [(readers, Role::Reader), (editors, Role::Editor)] {
        for member in members {
            ensure!(
                learners.contains(member),
                "there is no learner {member:?}; add them with `join` first"
            );
            ecclesia.members.insert(member.clone(), role);
        }
    }
    for member in removed {
        ensure!(
            ecclesia.members.remove(member).is_some(),
            "{member:?} does not belong to {id}"
        );
    }
    if changed {
        fs::create_dir_all(&dir)
            .with_context(|| format!("creating ecclesia directory {}", dir.display()))?;
        let members: BTreeMap<_, _> = ecclesia
            .members
            .iter()
            .map(|(member, role)| (member, role.as_str()))
            .collect();
        let document = json!({ "name": ecclesia.name, "members": members });
        write_atomic(
            &dir.join("ecclesia.json"),
            format!("{document:#}\n").as_bytes(),
        )?;
    }
    Ok(ecclesia)
}

fn valid_revision(revision: &str) -> bool {
    revision.split_once('-').is_some_and(|(ticks, nonce)| {
        ticks.len() == REVISION_DIGITS
            && ticks.bytes().all(|b| b.is_ascii_digit())
            && !nonce.is_empty()
            && nonce.len() <= 64
            && nonce.bytes().all(|b| b.is_ascii_alphanumeric())
    })
}

/// Read a request's records by ecclesia, refusing any that would spoil a
/// programme for its other members.
pub fn parse_changes(body: &[u8]) -> Result<BTreeMap<String, Records>> {
    let changes: BTreeMap<String, Records> =
        serde_json::from_slice(body).context("expected programmes as JSON")?;
    for (id, (revision, document)) in changes.values().flatten() {
        ensure!(
            !id.is_empty() && id.len() <= MAX_ID_BYTES,
            "invalid record id"
        );
        ensure!(valid_revision(revision), "invalid revision for {id}");
        ensure!(
            document.len() <= MAX_DOCUMENT_BYTES,
            "record {id} is too large"
        );
        ensure!(
            document.is_empty()
                || serde_json::from_str::<serde_json::Map<String, Value>>(document).is_ok(),
            "record {id} is not a JSON object"
        );
    }
    Ok(changes)
}

/// Merge `changes` into the programmes `learner` edits, and answer with every
/// programme they belong to. Changes to one they only read, or do not belong
/// to, are left out; the answer shows them what is kept.
pub fn exchange(
    ecclesias: &Path,
    learner: &str,
    changes: &BTreeMap<String, Records>,
) -> Result<String> {
    let mut answer = serde_json::Map::new();
    let entries = match fs::read_dir(ecclesias) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok("{}".to_string());
        }
        Err(error) => {
            return Err(error).with_context(|| format!("reading {}", ecclesias.display()));
        }
    };
    for entry in entries {
        let entry = entry?;
        let Some(id) = entry.file_name().to_str().map(ToOwned::to_owned) else {
            continue;
        };
        if validate_user_name(&id).is_err() {
            continue;
        }
        let dir = entry.path();
        let Some(ecclesia) = read_ecclesia(&dir)? else {
            continue;
        };
        let Some(role) = ecclesia.members.get(learner) else {
            continue;
        };
        let mut records = read_records(&dir)?;
        if *role == Role::Editor
            && let Some(sent) = changes.get(&id)
        {
            let mut changed = false;
            for (record, (revision, document)) in sent {
                if records.get(record).is_none_or(|(kept, _)| revision > kept) {
                    records.insert(record.clone(), (revision.clone(), document.clone()));
                    changed = true;
                }
            }
            ensure!(records.len() <= MAX_RECORDS, "{id} has too many records");
            if changed {
                write_atomic(&dir.join("programme.json"), &serde_json::to_vec(&records)?)?;
            }
        }
        answer.insert(
            id,
            json!({
                "name": ecclesia.name,
                "editor": *role == Role::Editor,
                "records": records,
            }),
        );
    }
    Ok(Value::Object(answer).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ensure_user;

    fn revision(ticks: u64) -> String {
        format!("{ticks:020}-a")
    }

    fn change(ecclesia: &str, id: &str, ticks: u64, document: &str) -> BTreeMap<String, Records> {
        let body = json!({ ecclesia: { id: [revision(ticks), document] } }).to_string();
        parse_changes(body.as_bytes()).unwrap()
    }

    #[test]
    fn members_share_a_programme_that_only_editors_change() {
        let root =
            std::env::temp_dir().join(format!("haqor-ecclesia-{}", crate::random_token().unwrap()));
        let users = root.join("users");
        for learner in ["alice", "bob", "carol"] {
            ensure_user(&users, learner).unwrap();
        }
        let ecclesias = dir_beside(&users);
        let none = BTreeMap::new();
        assert_eq!(exchange(&ecclesias, "alice", &none).unwrap(), "{}");
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        update(
            &users,
            "bedford",
            Some("Bedford"),
            &names(&["alice"]),
            &names(&["bob"]),
            &[],
        )
        .unwrap();
        // Run again with nothing to change, it only reads.
        let kept = update(&users, "bedford", None, &[], &[], &[]).unwrap();
        assert_eq!(kept.name, "Bedford");
        assert_eq!(kept.members["bob"], Role::Reader);
        assert!(update(&users, "bedford", None, &names(&["nobody"]), &[], &[]).is_err());

        let ask = |who: &str, changes: &BTreeMap<String, Records>| -> Value {
            serde_json::from_str(&exchange(&ecclesias, who, changes).unwrap()).unwrap()
        };
        ask("alice", &change("bedford", "m", 5, r#"{"a":1}"#));
        // Neither an older edit nor a reader's replaces it.
        ask("alice", &change("bedford", "m", 4, r#"{"a":0}"#));
        let read = ask("bob", &change("bedford", "m", 9, r#"{"a":9}"#));
        assert_eq!(read["bedford"]["records"]["m"][1], r#"{"a":1}"#);
        assert_eq!(read["bedford"]["editor"], false);
        assert_eq!(read["bedford"]["name"], "Bedford");
        // One who does not belong neither sees nor changes it.
        assert_eq!(ask("carol", &change("bedford", "m", 9, "{}")), json!({}));
        // An ecclesia is only made by the server's owner.
        assert!(
            ask("alice", &change("other", "m", 9, "{}"))
                .get("other")
                .is_none()
        );
        // A deletion is kept.
        let gone = ask("alice", &change("bedford", "m", 6, ""));
        assert_eq!(gone["bedford"]["records"]["m"], json!([revision(6), ""]));

        update(&users, "bedford", None, &[], &[], &names(&["bob"])).unwrap();
        assert_eq!(ask("bob", &none), json!({}));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn malformed_records_are_refused() {
        for (id, revision, document) in [
            ("", revision(1), "{}"),
            ("m", "9999".to_string(), "{}"),
            ("m", "z".repeat(20) + "-a", "{}"),
            ("m", revision(1), "not json"),
            ("m", revision(1), "[]"),
        ] {
            let body = json!({ "bedford": { id: [revision, document] } }).to_string();
            assert!(parse_changes(body.as_bytes()).is_err(), "{body} accepted");
        }
        assert!(parse_changes(b"[]").is_err());
    }
}
