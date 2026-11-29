//! Haqor's own account of people, where TIPNR's record says too little or
//! says what the text does not (see `data/PERSON_OVERRIDES.md`).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

pub const PERSON_OVERRIDES: &str = "person_overrides.json";

/// The relations a link may have, as TIPNR's.
const RELATIONS: [&str; 5] = ["father", "mother", "sibling", "partner", "child"];

/// The flags a link may carry: TIPNR's, `m` for a maker rather than a parent
/// (Adam, "of God": Luke 3:38) and `s` for a father "as was supposed" (Joseph:
/// Luke 3:23).
const FLAGS: [&str; 7] = ["", "a", "d", "f", "?", "m", "s"];

/// Amend TIPNR's records as `person_overrides.json` says: an entry's
/// `description` and `summary` replace its record's, and its `links` all of
/// the record's links, each naming the other record by key; or else `unlink`
/// drops the links it names (by relation and key) and `link` adds links after
/// those left. Returns how many records were amended.
pub fn amend(path: &Path, records: &mut [Value]) -> Result<usize> {
    let json: Value = serde_json::from_str(
        &std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    amend_from(&json, &path.display().to_string(), records)
}

fn amend_from(json: &Value, at: &str, records: &mut [Value]) -> Result<usize> {
    let ids: HashMap<String, u64> = records
        .iter()
        .filter_map(|r| Some((r["key"].as_str()?.to_owned(), r["id"].as_u64()?)))
        .collect();
    let mut seen = HashSet::new();
    for entry in json["people"].as_array().into_iter().flatten() {
        let key = entry["key"].as_str().unwrap_or_default();
        if !seen.insert(key) {
            bail!("{key} twice in {at}");
        }
        let Some(record) = records.iter_mut().find(|r| r["key"] == entry["key"]) else {
            bail!("{at} amends {key}, which no TIPNR record has");
        };
        if record["name"] != entry["name"] || record["kind"] == "place" {
            bail!(
                "{at} amends {key} as the person {}, but TIPNR's record is the {} {}",
                entry["name"],
                record["kind"].as_str().unwrap_or_default(),
                record["name"]
            );
        }
        let mut amended = false;
        if let Some(description) = entry["description"].as_str() {
            if description.trim().is_empty() {
                bail!("{key} in {at} has an empty description");
            }
            record["description"] = description.into();
            amended = true;
        }
        if let Some(lines) = entry["summary"].as_array() {
            let lines: Vec<&str> = lines.iter().filter_map(Value::as_str).collect();
            if lines.is_empty()
                || lines
                    .iter()
                    .any(|l| l.trim().is_empty() || l.contains('\n'))
            {
                bail!("{key} in {at} needs a summary of whole lines");
            }
            record["summary"] = lines.join("\n").into();
            amended = true;
        }
        // A link as the records keep it: the other record by its id.
        let resolve = |link: &Value| -> Result<Value> {
            let (Some(relation), Some(other)) = (link[0].as_str(), link[1].as_str()) else {
                bail!("{key} in {at} has an unreadable link {link}");
            };
            let flag = link[2].as_str().unwrap_or_default();
            if !RELATIONS.contains(&relation) || !FLAGS.contains(&flag) {
                bail!("{key} in {at} has a link of an unknown relation or flag: {link}");
            }
            let Some(id) = ids.get(other).filter(|_| other != key) else {
                bail!("{key} in {at} links to {other}, which is no other record");
            };
            Ok(json!([relation, id, flag]))
        };
        if let Some(links) = entry["links"].as_array() {
            record["links"] = links
                .iter()
                .map(resolve)
                .collect::<Result<Vec<_>>>()?
                .into();
            amended = true;
        }
        for link in entry["unlink"].as_array().into_iter().flatten() {
            let gone = resolve(link)?;
            let links = record["links"]
                .as_array_mut()
                .context("a record without links")?;
            let before = links.len();
            links.retain(|l| l[0] != gone[0] || l[1] != gone[1]);
            if links.len() == before {
                bail!("{key} in {at} unlinks {link}, a link it lacks");
            }
            amended = true;
        }
        for link in entry["link"].as_array().into_iter().flatten() {
            let new = resolve(link)?;
            let links = record["links"]
                .as_array_mut()
                .context("a record without links")?;
            if links.iter().any(|l| l[0] == new[0] && l[1] == new[1]) {
                bail!("{key} in {at} links {link}, a link it has: unlink it first");
            }
            links.push(new);
            amended = true;
        }
        if !amended {
            bail!("{key} in {at} amends nothing");
        }
    }
    Ok(seen.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn records() -> Vec<Value> {
        vec![
            json!({"id": 1, "key": "Adam@Gen.2.19", "name": "Adam", "kind": "person",
                   "description": "Man", "summary": "A man",
                   "links": [["sibling", 2, ""], ["partner", 2, ""]]}),
            json!({"id": 2, "key": "Eve@Gen.3.20", "name": "Eve", "kind": "person",
                   "description": "Woman", "summary": "A woman", "links": []}),
            json!({"id": 3, "key": "LORD@Gen.1.1", "name": "LORD", "kind": "other",
                   "description": "", "summary": "", "links": []}),
            json!({"id": 4, "key": "Eden@Gen.2.8", "name": "Eden", "kind": "place",
                   "description": "", "summary": "", "links": []}),
        ]
    }

    fn amend_with(people: Value) -> Result<Vec<Value>> {
        let mut records = records();
        amend_from(&json!({ "people": people }), "the test", &mut records)?;
        Ok(records)
    }

    #[test]
    fn an_entry_replaces_what_it_gives_and_no_more() {
        let records = amend_with(json!([{
            "key": "Adam@Gen.2.19", "name": "Adam",
            "description": "The first man",
            "summary": ["Formed from the dust.", "Husband of Eve."],
            "links": [["father", "LORD@Gen.1.1", "m"], ["partner", "Eve@Gen.3.20"]],
        }]))
        .unwrap();
        assert_eq!(records[0]["description"], "The first man");
        assert_eq!(
            records[0]["summary"],
            "Formed from the dust.\nHusband of Eve."
        );
        assert_eq!(
            records[0]["links"],
            json!([["father", 3, "m"], ["partner", 2, ""]])
        );
        assert_eq!(records[1]["description"], "Woman");

        let records = amend_with(json!([{
            "key": "Eve@Gen.3.20", "name": "Eve", "description": "The first woman",
        }]))
        .unwrap();
        assert_eq!(records[1]["summary"], "A woman");
        assert_eq!(records[0]["links"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn links_are_dropped_and_added_one_at_a_time() {
        let records = amend_with(json!([{
            "key": "Adam@Gen.2.19", "name": "Adam",
            "unlink": [["sibling", "Eve@Gen.3.20"]],
            "link": [["father", "LORD@Gen.1.1", "m"]],
        }]))
        .unwrap();
        assert_eq!(
            records[0]["links"],
            json!([["partner", 2, ""], ["father", 3, "m"]])
        );
        // A flag changes by dropping the link and adding it again.
        let records = amend_with(json!([{
            "key": "Adam@Gen.2.19", "name": "Adam",
            "unlink": [["partner", "Eve@Gen.3.20"]],
            "link": [["partner", "Eve@Gen.3.20", "?"]],
        }]))
        .unwrap();
        assert_eq!(
            records[0]["links"],
            json!([["sibling", 2, ""], ["partner", 2, "?"]])
        );
    }

    #[test]
    fn a_wrong_entry_fails_the_build() {
        for people in [
            json!([{"key": "Abel@Gen.4.2", "name": "Abel", "description": "x"}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Abel", "description": "x"}]),
            json!([{"key": "Eden@Gen.2.8", "name": "Eden", "description": "x"}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam"}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam", "description": " "}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam", "summary": []}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam",
                    "links": [["partner", "Lilith@Isa.34.14", ""]]}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam",
                    "links": [["partner", "Adam@Gen.2.19", ""]]}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam",
                    "links": [["wife", "Eve@Gen.3.20", ""]]}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam",
                    "links": [["partner", "Eve@Gen.3.20", "x"]]}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam",
                    "unlink": [["child", "Eve@Gen.3.20"]]}]),
            json!([{"key": "Adam@Gen.2.19", "name": "Adam",
                    "link": [["partner", "Eve@Gen.3.20", ""]]}]),
            json!([{"key": "Eve@Gen.3.20", "name": "Eve", "description": "x"},
                   {"key": "Eve@Gen.3.20", "name": "Eve", "description": "y"}]),
        ] {
            assert!(amend_with(people.clone()).is_err(), "{people}");
        }
    }
}
