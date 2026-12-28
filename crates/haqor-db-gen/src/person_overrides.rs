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

/// The categories a person or other named thing may be given: TIPNR's own, and
/// Haqor's `God`, for Yahweh alone, `False god`, `Angel` and `Animal`. TIPNR's
/// `Supernatural`, which files Yahweh with the idols, is not one: each of its
/// records is given another.
const CATEGORIES: [&str; 12] = [
    "Animal",
    "Angel",
    "God",
    "False god",
    "Male",
    "Female",
    "Group",
    "Musical",
    "Other",
    "Star",
    "Time",
    "Title",
];

/// Words TIPNR tags as naming one record which name another, or none Haqor
/// has a record of: the words naming `from` in the verses `refs` (packed)
/// name `to` instead, or are left untagged.
pub struct Retag {
    pub from: u32,
    pub to: Option<u32>,
    pub key: String,
    pub refs: HashSet<i64>,
}

/// A record Haqor does not keep: one TIPNR inferred, which the text has no
/// person for.
pub struct Dropped {
    pub id: u32,
    pub key: String,
}

/// Amend TIPNR's records as `person_overrides.json` says: an entry's
/// `description`, `summary`, `category` and other `names` replace its
/// record's, and its `links` all of
/// the record's links, each naming the other record by key; or else `unlink`
/// drops the links it names (by relation and key) and `link` adds links after
/// those left. Its `drops` are then removed from the records. Returns how
/// many records were amended, the words its `retags` move from one record to
/// another, and the records dropped.
pub fn amend(path: &Path, records: &mut Vec<Value>) -> Result<(usize, Vec<Retag>, Vec<Dropped>)> {
    let json: Value = serde_json::from_str(
        &std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    let at = path.display().to_string();
    let amended = amend_from(&json, &at, records)?;
    let retags = retags_of(&json, &at, records)?;
    let dropped = drop_from(&json, &at, records)?;
    if let Some(retag) = retags
        .iter()
        .find(|r| dropped.iter().any(|d| Some(d.id) == r.to))
    {
        // From one is right: its words are to name no one, or another.
        bail!("{at} retags {} to a record it drops", retag.key);
    }
    Ok((amended, retags, dropped))
}

/// Remove the `drops` of the file from the records: each names a record by
/// its `key` and `name`, with a `note` of why the text has no such person.
/// A record still amended, or still linked to by one that is kept, cannot be
/// dropped: its links are to be removed first, on both sides.
fn drop_from(json: &Value, at: &str, records: &mut Vec<Value>) -> Result<Vec<Dropped>> {
    let mut dropped: Vec<Dropped> = Vec::new();
    for entry in json["drops"].as_array().into_iter().flatten() {
        let key = entry["key"].as_str().unwrap_or_default();
        let Some(record) = records.iter().find(|r| r["key"] == entry["key"]) else {
            bail!("{at} drops {key}, which is the key of no record");
        };
        if record["name"] != entry["name"] {
            bail!(
                "{at} drops {key} as {}, but the record is the {} {}",
                entry["name"],
                record["kind"].as_str().unwrap_or_default(),
                record["name"]
            );
        }
        if entry["note"].as_str().unwrap_or_default().trim().is_empty() {
            bail!("{at} drops {key} without a note of why");
        }
        if dropped.iter().any(|d| d.key == key) {
            bail!("{at} drops {key} twice");
        }
        if json["people"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|p| p["key"] == entry["key"])
        {
            bail!("{at} both amends and drops {key}");
        }
        let id = record["id"].as_u64().context("a record without an id")? as u32;
        dropped.push(Dropped {
            id,
            key: key.to_owned(),
        });
    }
    let gone = |id: &Value| dropped.iter().any(|d| Some(u64::from(d.id)) == id.as_u64());
    for record in records.iter().filter(|r| !gone(&r["id"])) {
        if let Some(link) = record["links"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|l| gone(&l[1]))
        {
            let other = dropped
                .iter()
                .find(|d| Some(u64::from(d.id)) == link[1].as_u64());
            bail!(
                "{at} drops {}, which {} still links to as {}: unlink it first",
                other.map_or("", |d| d.key.as_str()),
                record["key"],
                link[0]
            );
        }
    }
    records.retain(|r| !gone(&r["id"]));
    Ok(dropped)
}

/// The `retags` of the file: each names the record TIPNR tags (`from`, with
/// its `name`), the verses, and the record the words name instead (`to`), if
/// Haqor has one.
fn retags_of(json: &Value, at: &str, records: &[Value]) -> Result<Vec<Retag>> {
    let id = |key: &str| {
        records
            .iter()
            .find(|r| r["key"] == key)
            .and_then(|r| Some((r["id"].as_u64()? as u32, r["name"].as_str()?)))
    };
    let mut out = Vec::new();
    for entry in json["retags"].as_array().into_iter().flatten() {
        let key = entry["from"].as_str().unwrap_or_default();
        let Some((from, name)) = id(key) else {
            bail!("{at} retags {key}, which is the key of no record");
        };
        if entry["name"] != name {
            bail!(
                "{at} retags {key} as {}, but the record is {name}",
                entry["name"]
            );
        }
        let to = match entry["to"].as_str() {
            None => None,
            Some(to) => match id(to).filter(|&(to, _)| to != from) {
                Some((to, _)) => Some(to),
                None => bail!("{at} retags {key} to {to}, which is no other record"),
            },
        };
        let mut refs = HashSet::new();
        for reference in entry["refs"].as_array().into_iter().flatten() {
            let reference = reference.as_str().unwrap_or_default();
            let Some((book, chapter, verse)) = crate::journeys::parse_ref(reference) else {
                bail!("the retag of {key} in {at} has an unreadable verse {reference:?}");
            };
            refs.insert(crate::runtime_db::pack_ref(
                book.into(),
                chapter.into(),
                verse.into(),
            ));
        }
        if refs.is_empty() {
            bail!("the retag of {key} in {at} names no verse");
        }
        out.push(Retag {
            from,
            to,
            key: key.to_owned(),
            refs,
        });
    }
    Ok(out)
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
            bail!("{at} amends {key}, which is the key of no record");
        };
        if record["name"] != entry["name"] || record["kind"] == "place" {
            bail!(
                "{at} amends {key} as the person {}, but the record is the {} {}",
                entry["name"],
                record["kind"].as_str().unwrap_or_default(),
                record["name"]
            );
        }
        let mut amended = false;
        if let Some(form) = entry.get("syriac_form") {
            let spelling = form.as_str().context("expected a Syriac dictionary form")?;
            haqor_core::haqor_lexicon::word_id(spelling)
                .with_context(|| format!("invalid Syriac form for {key} in {at}"))?;
            let forms = record["forms"]
                .as_array_mut()
                .context("missing name forms")?;
            if forms.iter().any(|f| f["hebrew"] == spelling) {
                bail!("{key} in {at} already has the form {spelling}");
            }
            forms.push(json!({"hebrew": spelling, "english": [], "significance": "Named"}));
            amended = true;
        }
        if let Some(description) = entry["description"].as_str() {
            if description.trim().is_empty() {
                bail!("{key} in {at} has an empty description");
            }
            record["description"] = description.into();
            amended = true;
        }
        if let Some(category) = entry["category"].as_str() {
            if !CATEGORIES.contains(&category) {
                bail!("{key} in {at} has an unknown category {category:?}");
            }
            if record["category"] == category {
                bail!("{key} in {at} is given the category it has, {category}");
            }
            record["category"] = category.into();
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
        if let Some(names) = entry["names"].as_array() {
            let mut out: Vec<Value> = Vec::new();
            for other in names {
                let (name, kind) = (
                    other["name"].as_str().unwrap_or_default().trim(),
                    other["kind"].as_str().unwrap_or_default(),
                );
                if name.is_empty()
                    || record["name"] == name
                    || !crate::other_names::KINDS.contains(&kind)
                    || out.iter().any(|o| o["name"] == name)
                {
                    bail!("{key} in {at} has an unreadable other name: {other}");
                }
                let note = other["note"].as_str().unwrap_or_default();
                out.push(json!({"name": name, "kind": kind, "note": note}));
            }
            record["other_names"] = out.into();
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
    fn a_category_replaces_tipnrs() {
        let amend = |category: &str| {
            amend_with(json!([{"key": "Eve@Gen.3.20", "name": "Eve", "category": category}]))
        };
        let mut records = records();
        records[1]["category"] = "Male".into();
        amend_from(
            &json!({"people": [{"key": "Eve@Gen.3.20", "name": "Eve", "category": "Female"}]}),
            "the test",
            &mut records,
        )
        .unwrap();
        assert_eq!(records[1]["category"], "Female");
        // Not a class of its own making, nor the one it already has.
        assert!(amend("Woman").is_err());
        assert!(
            amend_from(
                &json!({"people": [{"key": "Eve@Gen.3.20", "name": "Eve", "category": "Female"}]}),
                "the test",
                &mut records,
            )
            .is_err()
        );
    }

    #[test]
    fn a_dropped_record_is_gone_once_nothing_links_to_it() {
        let drops = json!([{"key": "Eve@Gen.3.20", "name": "Eve", "note": "for the test"}]);
        // Adam still links to her.
        let mut linked = records();
        let err = drop_from(&json!({ "drops": drops }), "the test", &mut linked)
            .err()
            .unwrap()
            .to_string();
        assert!(err.contains("Adam@Gen.2.19"), "{err}");
        assert_eq!(linked.len(), 4);

        let mut free = records();
        free[0]["links"] = json!([]);
        let dropped = drop_from(&json!({ "drops": drops }), "the test", &mut free).unwrap();
        assert_eq!(dropped.len(), 1);
        assert_eq!(
            (dropped[0].id, dropped[0].key.as_str()),
            (2, "Eve@Gen.3.20")
        );
        assert!(free.iter().all(|r| r["key"] != "Eve@Gen.3.20"));

        // A place goes the same way: TIPNR has two records of one mountain.
        let mut free = records();
        let place = json!([{"key": "Eden@Gen.2.8", "name": "Eden", "note": "n"}]);
        drop_from(&json!({ "drops": place }), "the test", &mut free).unwrap();
        assert!(free.iter().all(|r| r["key"] != "Eden@Gen.2.8"));

        // Each needs a known key, its name, a note, and no entry amending it.
        for (people, drops) in [
            (
                json!([]),
                json!([{"key": "Lilith@Gen.1.1", "name": "Lilith", "note": "n"}]),
            ),
            (
                json!([]),
                json!([{"key": "Eve@Gen.3.20", "name": "Eva", "note": "n"}]),
            ),
            (json!([]), json!([{"key": "Eve@Gen.3.20", "name": "Eve"}])),
            (
                json!([{"key": "Eve@Gen.3.20", "name": "Eve", "description": "d"}]),
                json!([{"key": "Eve@Gen.3.20", "name": "Eve", "note": "n"}]),
            ),
        ] {
            let mut records = records();
            records[0]["links"] = json!([]);
            let json = json!({"people": people, "drops": drops});
            assert!(
                drop_from(&json, "the test", &mut records).is_err(),
                "{json}"
            );
        }
    }

    #[test]
    fn other_names_replace_those_the_record_had() {
        let amend = |names: Value| {
            amend_with(json!([{"key": "Adam@Gen.2.19", "name": "Adam", "names": names}]))
        };
        let records = amend(json!([
            {"name": "Man", "kind": "also", "note": "Genesis 5:2"},
            {"name": "Adham", "kind": "spelling"},
        ]))
        .unwrap();
        assert_eq!(
            records[0]["other_names"],
            json!([
                {"name": "Man", "kind": "also", "note": "Genesis 5:2"},
                {"name": "Adham", "kind": "spelling", "note": ""},
            ])
        );
        // None at all is something to say; a wrong one is not.
        assert_eq!(amend(json!([])).unwrap()[0]["other_names"], json!([]));
        for names in [
            json!([{"name": "Adam", "kind": "also"}]),
            json!([{"name": "Man", "kind": "nickname"}]),
            json!([{"name": " ", "kind": "also"}]),
            json!([{"name": "Man", "kind": "also"}, {"name": "Man", "kind": "earlier"}]),
        ] {
            assert!(amend(names.clone()).is_err(), "{names}");
        }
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

    #[test]
    fn retags_name_the_record_the_verses_and_where_the_words_go() {
        let read = |retags: Value| retags_of(&json!({ "retags": retags }), "the test", &records());
        let found = read(json!([
            {"from": "Adam@Gen.2.19", "name": "Adam", "refs": ["Gen.5.2"]},
            {"from": "Eve@Gen.3.20", "name": "Eve", "to": "Adam@Gen.2.19",
             "refs": ["Gen.3.20", "Gen.4.1"]},
        ]))
        .unwrap();
        assert_eq!(
            (found[0].from, found[0].to, found[0].refs.len()),
            (1, None, 1)
        );
        assert_eq!(
            (found[1].from, found[1].to, found[1].refs.len()),
            (2, Some(1), 2)
        );
        for retags in [
            json!([{"from": "Abel@Gen.4.2", "name": "Abel", "refs": ["Gen.4.2"]}]),
            json!([{"from": "Adam@Gen.2.19", "name": "Man", "refs": ["Gen.5.2"]}]),
            json!([{"from": "Adam@Gen.2.19", "name": "Adam", "refs": []}]),
            json!([{"from": "Adam@Gen.2.19", "name": "Adam", "refs": ["Genesis 5"]}]),
            json!([{"from": "Adam@Gen.2.19", "name": "Adam", "to": "Adam@Gen.2.19",
                    "refs": ["Gen.5.2"]}]),
        ] {
            assert!(read(retags.clone()).is_err(), "{retags}");
        }
    }
}
