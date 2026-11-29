//! Haqor's own keys for the people, places and other things the text names.
//!
//! A record is known by its name, as the text writes it, and the verse the
//! text first names it in: `no7a@Gen.5.29` (Noah), `ihsous@Mat.1.1`
//! (Jesus). The name is written as the Haqor lexicon writes ids: a Hebrew
//! name by [`word_id`] of its pointed form, every letter and point of it; a
//! name the New Testament alone gives by its Greek letters in plain ASCII
//! (Beta Code's letters, with no accents or breathings); a record with no
//! name of its own (`a wife of Lot`) by its English description. Where two
//! records would have one key, each takes a letter after the verse
//! (`3eazareyaahww@2Ch.23.1a`).
//!
//! A key is given once and kept: [`NAME_KEYS`] holds the key of every TIPNR
//! record, by TIPNR's own key, so that TIPNR renumbering or renaming its
//! records changes one line there and nothing that refers to a person.
//! Everything Haqor writes about a record (its overrides, events, finds,
//! lexicon entries, commentary, and a reader's studies) names it by this
//! key, never by TIPNR's key or number.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::haqor_lexicon::word_id;

/// The keys of TIPNR's records, in Haqor's data directory.
pub const NAME_KEYS: &str = "name_keys.json";

/// The Greek letters, unaccented and lower case, and the ASCII letter each is
/// keyed by (Beta Code's).
const GREEK: &[(char, char)] = &[
    ('α', 'a'),
    ('β', 'b'),
    ('γ', 'g'),
    ('δ', 'd'),
    ('ε', 'e'),
    ('ζ', 'z'),
    ('η', 'h'),
    ('θ', 'q'),
    ('ι', 'i'),
    ('κ', 'k'),
    ('λ', 'l'),
    ('μ', 'm'),
    ('ν', 'n'),
    ('ξ', 'c'),
    ('ο', 'o'),
    ('π', 'p'),
    ('ρ', 'r'),
    ('σ', 's'),
    ('τ', 't'),
    ('υ', 'u'),
    ('φ', 'f'),
    ('χ', 'x'),
    ('ψ', 'y'),
    ('ω', 'w'),
];

/// The key-word of a Greek name (`Ἰησοῦς` → `ihsous`): its letters without
/// accents, breathings or iota subscripts. None if it has no Greek letter.
pub fn greek_id(name: &str) -> Option<String> {
    let out: String = crate::word_search::greek_key(name)
        .chars()
        .filter_map(|c| GREEK.iter().find(|(g, _)| *g == c).map(|(_, a)| *a))
        .collect();
    (!out.is_empty()).then_some(out)
}

/// The key-word of an English description (`a wife of Lot` →
/// `a-wife-of-lot`): its letters and digits, lower case, words joined by a
/// hyphen.
fn english_id(name: &str) -> String {
    let mut out = String::new();
    for word in name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if !out.is_empty() {
            out.push('-');
        }
        out.push_str(&word.to_ascii_lowercase());
    }
    out
}

fn is_hebrew(text: &str) -> bool {
    text.chars().any(|c| ('\u{05D0}'..='\u{05EA}').contains(&c))
}

/// The id of the first of the Hebrew spellings TIPNR gives (`יְרוּשָׁלִַ֫ם,
/// יְרוּשְׁלֵם`) that is a word.
fn hebrew_id(text: &str) -> Option<String> {
    text.split(',')
        .map(str::trim)
        .filter(|w| is_hebrew(w))
        .find_map(|w| word_id(w).ok().or_else(|| word_id(&joined(w)).ok()))
}

/// A word with the grapheme joiner between two vowels of one letter, as the
/// lexicon writes them (`יְרוּשָׁלַ͏ִם`), where TIPNR runs them together.
fn joined(word: &str) -> String {
    let vowel = |c: char| ('\u{05B0}'..='\u{05BB}').contains(&c) || c == '\u{05C7}';
    let mut out = String::new();
    let mut prev = None;
    for c in word.chars() {
        if prev.is_some_and(vowel) && vowel(c) {
            out.push('\u{034F}');
        }
        out.push(c);
        if !('\u{0591}'..='\u{05AF}').contains(&c) {
            prev = Some(c);
        }
    }
    out
}

/// The names a TIPNR summary gives in brackets after an English name
/// ("referred to as Peter (Πέτρος), or Simon (Σίμων)"): each English name and
/// the word it is.
fn bracketed(summary: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = summary;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        let word = rest[open + 1..open + close].trim();
        let before = &rest[..open];
        let english = before
            .rsplit([',', '\n'])
            .next()
            .unwrap_or_default()
            .trim()
            .trim_start_matches("or ")
            .trim_start_matches("referred to as ")
            .trim_start_matches("only referred to as ")
            .trim()
            .to_owned();
        if !word.is_empty() {
            out.push((english, word.to_owned()));
        }
        rest = &rest[open + close + 1..];
    }
    out
}

/// The word a record is keyed by, and whether it is Greek: the Hebrew form
/// of its name, else the Greek, else any Hebrew or Greek form it has, else
/// its English name.
fn name_word(record: &Value) -> (String, bool) {
    let name = record["name"].as_str().unwrap_or_default();
    let same = |english: &str| english.eq_ignore_ascii_case(name);
    let forms: Vec<&Value> = record["forms"].as_array().into_iter().flatten().collect();
    let hebrew = |f: &&Value| f["hebrew"].as_str().and_then(hebrew_id);
    let summary = record["summary"].as_str().unwrap_or_default();
    let words = bracketed(summary);
    // The Hebrew form translations give the record's own name, a name
    // before a spelling.
    let mut named: Vec<&&Value> = forms
        .iter()
        .filter(|f| {
            f["english"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(same)
        })
        .collect();
    named.sort_by_key(|f| f["significance"].as_str() != Some("Named"));
    if let Some(id) = named.iter().find_map(|f| hebrew(f)) {
        return (id, false);
    }
    if let Some(id) = words
        .iter()
        .filter(|(english, _)| same(english))
        .find_map(|(_, word)| hebrew_id(word))
    {
        return (id, false);
    }
    if let Some(id) = words
        .iter()
        .filter(|(english, _)| same(english))
        .find_map(|(_, word)| greek_id(word))
    {
        return (id, true);
    }
    // A form or bracketed word under another name: a place Haqor split off
    // TIPNR's, a form TIPNR gives in Hebrew only.
    if let Some(id) = forms.iter().find_map(hebrew) {
        return (id, false);
    }
    if let Some(id) = record["form"].as_str().and_then(hebrew_id) {
        return (id, false);
    }
    for (_, word) in &words {
        if is_hebrew(word) {
            if let Some(id) = hebrew_id(word) {
                return (id, false);
            }
        } else if let Some(id) = greek_id(word) {
            return (id, true);
        }
    }
    (english_id(name), false)
}

/// The verse a record's key names: its TIPNR key's (without TIPNR's letter
/// for two of one name in a verse), or, for a record keyed by a Greek name
/// whose TIPNR key is an Old Testament verse (Jesus, at Isaiah 7:14), the
/// verse TIPNR says the New Testament first names it in.
fn first_verse(record: &Value, greek: bool) -> Result<String> {
    let key = record["key"].as_str().unwrap_or_default();
    let (_, at) = key
        .split_once('@')
        .with_context(|| format!("TIPNR's key {key:?} names no verse"))?;
    let at = at.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let old_testament = !matches!(
        at.split('.').next(),
        Some(
            "Mat"
                | "Mrk"
                | "Luk"
                | "Jhn"
                | "Act"
                | "Rom"
                | "1Co"
                | "2Co"
                | "Gal"
                | "Eph"
                | "Php"
                | "Col"
                | "1Th"
                | "2Th"
                | "1Ti"
                | "2Ti"
                | "Tit"
                | "Phm"
                | "Heb"
                | "Jas"
                | "1Pe"
                | "2Pe"
                | "1Jn"
                | "2Jn"
                | "3Jn"
                | "Jud"
                | "Rev"
        )
    );
    if greek && old_testament {
        let summary = record["summary"].as_str().unwrap_or_default();
        for marker in ["first mentioned at ", "only mentioned at "] {
            if let Some(rest) = summary.split(marker).nth(1) {
                let verse: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '.')
                    .collect();
                let verse = verse.trim_end_matches('.');
                if !verse.is_empty() {
                    return Ok(verse.to_owned());
                }
            }
        }
    }
    Ok(at.to_owned())
}

/// The key a record would be given now, before any letter to tell it from
/// another of the same key: its name's word and its first verse.
pub fn derive(record: &Value) -> Result<String> {
    let (word, greek) = name_word(record);
    if word.is_empty() {
        bail!("{} has no name to key it by", record["key"]);
    }
    Ok(format!("{word}@{}", first_verse(record, greek)?))
}

/// The key every TIPNR record has, by TIPNR's key.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct NameKeys {
    pub by_tipnr: BTreeMap<String, String>,
}

impl NameKeys {
    /// The keys in the file at `path` ([`NAME_KEYS`] in the data directory);
    /// none if there is no file.
    pub fn read(path: &Path) -> Result<Self> {
        let raw = match std::fs::read_to_string(&path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        let json: Value =
            serde_json::from_str(&raw).with_context(|| format!("parsing {}", path.display()))?;
        let mut by_tipnr = BTreeMap::new();
        let mut seen = HashSet::new();
        for (tipnr, key) in json["keys"].as_object().into_iter().flatten() {
            let Some(key) = key.as_str() else {
                bail!("{}: the key of {tipnr} is not a string", path.display());
            };
            if !seen.insert(key) {
                bail!("{}: {key} is the key of two records", path.display());
            }
            by_tipnr.insert(tipnr.clone(), key.to_owned());
        }
        Ok(NameKeys { by_tipnr })
    }

    /// Write the keys to `path`, one record a line, by TIPNR's key.
    pub fn write(&self, path: &Path) -> Result<()> {
        let mut out = String::from("{\n  \"keys\": {\n");
        let last = self.by_tipnr.len().saturating_sub(1);
        for (i, (tipnr, key)) in self.by_tipnr.iter().enumerate() {
            out.push_str(&format!(
                "    {}: {}{}\n",
                serde_json::to_string(tipnr)?,
                serde_json::to_string(key)?,
                if i < last { "," } else { "" }
            ));
        }
        out.push_str("  }\n}\n");
        std::fs::write(path, out).with_context(|| format!("writing {}", path.display()))
    }

    /// Give a key to each of `records` that has none, as [`derive`] makes
    /// it, keeping every key already given. Two records new together that
    /// would share a key each take a letter (`a`, `b`, …) after the verse; a
    /// new record whose key is taken takes the next free letter. Returns how
    /// many were added.
    pub fn assign(&mut self, records: &[Value]) -> Result<usize> {
        let mut taken: HashSet<String> = self.by_tipnr.values().cloned().collect();
        let mut new: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for record in records {
            let Some(tipnr) = record["key"].as_str() else {
                continue;
            };
            if self.by_tipnr.contains_key(tipnr) {
                continue;
            }
            new.entry(derive(record)?)
                .or_default()
                .push(tipnr.to_owned());
        }
        let mut added = 0;
        for (base, mut tipnrs) in new {
            tipnrs.sort();
            // Lettered where another has the key, bare or lettered.
            let lettered = tipnrs.len() > 1
                || taken.iter().any(|k| {
                    k.strip_prefix(base.as_str()).is_some_and(|rest| {
                        rest.is_empty()
                            || (rest.len() == 1 && rest.as_bytes()[0].is_ascii_lowercase())
                    })
                });
            let mut letters = 'a'..='z';
            for tipnr in tipnrs {
                let key = if lettered {
                    loop {
                        let Some(letter) = letters.next() else {
                            bail!("more than 26 records keyed {base}");
                        };
                        let key = format!("{base}{letter}");
                        if !taken.contains(&key) {
                            break key;
                        }
                    }
                } else {
                    base.clone()
                };
                taken.insert(key.clone());
                self.by_tipnr.insert(tipnr, key);
                added += 1;
            }
        }
        Ok(added)
    }

    /// Key `records`, TIPNR's as prepared: each record's `key` becomes
    /// Haqor's, and TIPNR's is kept as its `tipnr`. Fails on a record with no
    /// key, and on a key given to a record TIPNR no longer has, so that a
    /// renamed record is given its old key and not a new one.
    pub fn rekey(&self, records: &mut [Value]) -> Result<()> {
        let mut missing = Vec::new();
        let mut present = HashSet::new();
        for record in records.iter_mut() {
            let Some(tipnr) = record["key"].as_str().map(str::to_owned) else {
                continue;
            };
            match self.by_tipnr.get(&tipnr) {
                Some(key) => {
                    record["key"] = key.as_str().into();
                    record["tipnr"] = tipnr.as_str().into();
                    present.insert(tipnr);
                }
                None => missing.push(tipnr),
            }
        }
        if !missing.is_empty() {
            bail!(
                "{} TIPNR records have no Haqor key in {NAME_KEYS}: {}. A record TIPNR has \
                 renamed keeps its key (move it to TIPNR's new key); for new records run \
                 `haqor db name-keys`",
                missing.len(),
                missing.join(", ")
            );
        }
        let gone: Vec<&String> = self
            .by_tipnr
            .keys()
            .filter(|tipnr| !present.contains(*tipnr))
            .collect();
        if !gone.is_empty() {
            bail!(
                "{NAME_KEYS} keys {} TIPNR records it no longer has: {}. Give each key to the \
                 record that replaced it, or remove it if TIPNR dropped the person",
                gone.len(),
                gone.iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        Ok(())
    }

    /// Haqor's key of each TIPNR key.
    pub fn map(&self) -> HashMap<&str, &str> {
        self.by_tipnr
            .iter()
            .map(|(t, k)| (t.as_str(), k.as_str()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_record_is_keyed_by_its_names_word_and_first_verse() {
        let noah = json!({"key": "Noah@Gen.5.29", "name": "Noah",
            "forms": [{"english": ["Noah"], "hebrew": "נֹחַ", "significance": "Named"}]});
        assert_eq!(derive(&noah).unwrap(), "no7a@Gen.5.29");
        // Jesus: no Hebrew form of his name; TIPNR's key is Immanuel's verse.
        let jesus = json!({"key": "Jesus@Isa.7.14", "name": "Jesus",
            "forms": [{"english": ["Immanuel"], "hebrew": "עִמָּנוּאֵל", "significance": "Named"}],
            "summary": "A man first mentioned at Mat.1.1\nreferred to as Jesus (Ἰησοῦς), or Christ (Χριστός)"});
        assert_eq!(derive(&jesus).unwrap(), "ihsous@Mat.1.1");
        let peter = json!({"key": "Peter@Mat.4.18", "name": "Peter", "forms": [],
            "summary": "An apostle\nreferred to as Peter (Πέτρος), or Simon (Σίμων)"});
        assert_eq!(derive(&peter).unwrap(), "petros@Mat.4.18");
        let wife = json!({"key": "a_wife_of_Lot@Gen.19.15", "name": "a wife of Lot",
            "forms": [], "summary": "only referred to as a wife of Lot"});
        assert_eq!(derive(&wife).unwrap(), "a-wife-of-lot@Gen.19.15");
        // Of two spellings, the first.
        let jerusalem = json!({"key": "Jerusalem@Gen.14.18", "name": "Jerusalem",
            "forms": [{"english": ["Jerusalem"], "hebrew": "יְרוּשָׁלִַ֫ם, יְרוּשְׁלֵם", "significance": "Named"}]});
        // Its patah and hireq joined, as the lexicon writes them.
        assert_eq!(derive(&jerusalem).unwrap(), "yerwwxaali8am@Gen.14.18");
        // TIPNR's letter for two of a name in one verse is its own.
        let azariah = json!({"key": "Azariah@2Ch.23.1b", "name": "Azariah",
            "forms": [{"english": ["Azariah"], "hebrew": "עֲזַרְיָהוּ", "significance": "Named"}]});
        assert_eq!(derive(&azariah).unwrap(), "3eazareyaahww@2Ch.23.1");
    }

    #[test]
    fn keys_once_given_are_kept_and_new_ones_lettered() {
        let record = |key: &str| {
            json!({"key": key, "name": "Azariah",
                "forms": [{"english": ["Azariah"], "hebrew": "עֲזַרְיָהוּ", "significance": "Named"}]})
        };
        let mut keys = NameKeys::default();
        let records = [record("Azariah@2Ch.23.1a"), record("Azariah@2Ch.23.1b")];
        assert_eq!(keys.assign(&records).unwrap(), 2);
        assert_eq!(
            keys.by_tipnr["Azariah@2Ch.23.1a"],
            "3eazareyaahww@2Ch.23.1a"
        );
        assert_eq!(
            keys.by_tipnr["Azariah@2Ch.23.1b"],
            "3eazareyaahww@2Ch.23.1b"
        );
        // Nothing new: nothing changes.
        assert_eq!(keys.assign(&records).unwrap(), 0);
        // A third, later: the next free letter.
        let more = [record("Azariah@2Ch.23.1c")];
        assert_eq!(keys.assign(&more).unwrap(), 1);
        assert_eq!(
            keys.by_tipnr["Azariah@2Ch.23.1c"],
            "3eazareyaahww@2Ch.23.1c"
        );

        let mut records = vec![record("Azariah@2Ch.23.1a"), record("Azariah@2Ch.23.1b")];
        let mut two = keys.clone();
        two.by_tipnr.remove("Azariah@2Ch.23.1c");
        two.rekey(&mut records).unwrap();
        assert_eq!(records[0]["key"], "3eazareyaahww@2Ch.23.1a");
        assert_eq!(records[0]["tipnr"], "Azariah@2Ch.23.1a");
        // A key for a record TIPNR no longer has, or a record with none.
        let mut records = vec![record("Azariah@2Ch.23.1a"), record("Azariah@2Ch.23.1b")];
        assert!(keys.rekey(&mut records).is_err());
        let mut records = vec![record("Azariah@2Ch.23.1d")];
        assert!(two.rekey(&mut records).is_err());
    }

    #[test]
    fn written_keys_read_back() {
        let dir = std::env::temp_dir().join(format!("name-keys-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut keys = NameKeys::default();
        keys.by_tipnr
            .insert("Noah@Gen.5.29".into(), "no7a@Gen.5.29".into());
        keys.by_tipnr
            .insert("Peter@Mat.4.18".into(), "petros@Mat.4.18".into());
        keys.write(&dir.join(NAME_KEYS)).unwrap();
        assert_eq!(NameKeys::read(&dir.join(NAME_KEYS)).unwrap(), keys);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
