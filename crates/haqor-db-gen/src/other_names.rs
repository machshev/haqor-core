//! The other names a person or thing goes by: Abraham's earlier name Abram,
//! Solomon also called Jedidiah, Kenan spelled Cainan.
//!
//! TIPNR gives a record one name and lists the rest among its forms: the
//! Hebrew forms with the English names translations give each, and the Greek
//! in the line of its summary that says what it is "referred to as". The
//! names found there are only candidates: TIPNR gives no verse for them, and
//! some rest on its own identification of two people. The build takes none
//! of them unread: `data/person_overrides.json` gives each record's other
//! names, each with the verses that give it, and the build fails on a record
//! TIPNR gives other names that no entry there has gone through.

use serde_json::{Value, json};

/// How another name stands to the record's own: borne before it, taken
/// after it, borne beside it, the same name spelled otherwise, or (`perhaps`)
/// the name of one who may be the same person, where the text does not say.
pub const KINDS: [&str; 5] = ["earlier", "later", "also", "spelling", "perhaps"];

/// TIPNR's words for a form that is a name of its own, and for one that is
/// the record's name written another way. Its other forms are gentilics
/// (`Group`) or repeat the form before.
const NAMED: [&str; 1] = ["Named"];
const SPELLED: [&str; 3] = ["Spelled", "Aramaic", "LXX addition"];

/// Whether `name` could be another name of the record named `own`: a proper
/// name, not the record's own, a gentilic or adjective of it ("Israelite",
/// "Levitical", "Christian"), a title, or a translation's paraphrase ("the
/// man").
/// Titles and peoples TIPNR lists among a record's names.
const TITLES: [&str; 6] = [
    "Caesar", "Pharaoh", "Augustan", "Gentile", "Greek", "Hebrew",
];

fn is_name(name: &str, own: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase)
        && !TITLES.contains(&name)
        && !name.starts_with("Jew")
        // "Jewish people", "Nazirite vow": a phrase, not a name.
        && !name
            .split(' ')
            .skip(1)
            .any(|word| word != "of" && word.starts_with(char::is_lowercase))
        && !name.eq_ignore_ascii_case(own)
        && !name.contains(['"', '/', '=', '(', '_'])
        && !["ite", "ites", "itess", "ical", "ian", "ians"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
}

fn greek(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c, '\u{370}'..='\u{3ff}' | '\u{1f00}'..='\u{1fff}'))
}

/// The other names TIPNR's record gives, as `{name, kind, note}`: the first
/// English name of each Hebrew form that is a name or a spelling, then the
/// names its summary gives Greek for.
pub fn derive(record: &Value) -> Vec<Value> {
    let own = record["name"].as_str().unwrap_or_default();
    let mut out: Vec<Value> = Vec::new();
    let mut add = |name: &str, kind: &str| {
        let name = name.trim().trim_end_matches(['.', ';', ',']);
        if is_name(name, own)
            && !out
                .iter()
                .any(|o| o["name"].as_str().unwrap().eq_ignore_ascii_case(name))
        {
            out.push(json!({"name": name, "kind": kind, "note": ""}));
        }
    };
    for form in record["forms"].as_array().into_iter().flatten() {
        let significance = form["significance"].as_str().unwrap_or_default();
        let kind = if NAMED.contains(&significance) {
            "also"
        } else if SPELLED.contains(&significance) {
            "spelling"
        } else {
            continue;
        };
        if let Some(name) = form["english"][0].as_str() {
            add(name, kind);
        }
    }
    // "referred to as Peter (Πέτρος), or Simon (Σίμων), or Cephas (Κηφᾶς)".
    let line = record["summary"]
        .as_str()
        .unwrap_or_default()
        .lines()
        .find(|l| l.contains("referred to as "));
    for piece in line.into_iter().flat_map(|l| l.split(')')) {
        let Some((names, script)) = piece.split_once('(') else {
            continue;
        };
        if !greek(script) {
            continue;
        }
        let names = names
            .rsplit_once("referred to as ")
            .map_or(names, |(_, names)| names);
        for name in names.split(", ").flat_map(|n| n.split(" or ")) {
            add(name.trim_start_matches("or "), "also");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(record: Value) -> Vec<(String, String)> {
        derive(&record)
            .iter()
            .map(|o| {
                (
                    o["name"].as_str().unwrap().to_owned(),
                    o["kind"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn hebrew_forms_give_names_and_spellings_but_not_gentilics() {
        let found = names(json!({
            "name": "Israel",
            "forms": [
                {"english": ["Israel"], "significance": "Aramaic"},
                {"english": ["Jacob"], "significance": "Named"},
                {"english": ["Israelite"], "significance": "Group"},
                {"english": ["God"], "significance": "(same form as previous)"},
                {"english": ["Jeshurun", "upright one"], "significance": "Named"},
                {"english": ["Joyachin"], "significance": "Spelled"},
                {"english": ["jacob"], "significance": "Named"},
            ],
            "summary": "A man\nreferred to as Israel (יִשְׂרָאֵל), or Jacob (יַעֲקֹב)",
        }));
        assert_eq!(
            found,
            [
                ("Jacob".to_owned(), "also".to_owned()),
                ("Jeshurun".to_owned(), "also".to_owned()),
                ("Joyachin".to_owned(), "spelling".to_owned()),
            ]
        );
    }

    #[test]
    fn the_summary_gives_the_names_written_in_greek() {
        let found = names(json!({
            "name": "Peter", "forms": [],
            "summary": "A man living at the time of the New Testament\n\
                referred to as Peter (Πέτρος), or Simon (Σίμων), or Simeon (Συμεών), \
                or Cephas (Κηφᾶς), or Bar-Jonah (Βαριωνᾶς)\na brother of Andrew.",
        }));
        let found: Vec<&str> = found.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(found, ["Simon", "Simeon", "Cephas", "Bar-Jonah"]);

        // Several names to one Greek word; paraphrases and adjectives left.
        let found = names(json!({
            "name": "Joseph", "forms": [],
            "summary": "A man\nreferred to as Joseph or \"father\" or \"parents\" (Ἰωσήφ), \
                or Israelite or Justus (Ἰοῦστος), or Paul, Saul (Σαῦλος).",
        }));
        let found: Vec<&str> = found.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(found, ["Justus", "Paul", "Saul"]);

        assert!(
            names(json!({"name": "Simon", "forms": [],
            "summary": "A man\nonly referred to as Simon (Σίμων)."}))
            .is_empty()
        );
    }
}
