//! Every person of the Bible, for a directory to search: the people's
//! counterpart to [`crate::bible::Bible::places`].

use std::collections::HashMap;

use crate::bible::Bible;
use crate::haqor_lexicon::parse_reference;
use crate::names::{NameKind, NameSummary};

/// What sort of person a record is, as TIPNR files them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonSort {
    Man,
    Woman,
    /// A people, clan or family named as one: the Kenites.
    People,
    /// Anything else TIPNR files as a person: a title, a heavenly being.
    Other,
}

impl PersonSort {
    fn parse(category: &str) -> Self {
        match category {
            "Male" => PersonSort::Man,
            "Female" => PersonSort::Woman,
            "Group" => PersonSort::People,
            _ => PersonSort::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            PersonSort::Man => "man",
            PersonSort::Woman => "woman",
            PersonSort::People => "people",
            PersonSort::Other => "other",
        }
    }
}

/// One person in [`Bible::people`].
#[derive(Clone, Debug, PartialEq)]
pub struct PersonEntry {
    pub person: NameSummary,
    pub sort: PersonSort,
    /// The verse first naming them, as their key gives it: Haqor's book
    /// (Tanakh order, the New Testament from 40), chapter and verse; `None`
    /// for a key that does not parse.
    pub first: Option<(u8, u8, u8)>,
    /// The English names translations give them and their Hebrew spellings,
    /// besides their name, for a search to find them by.
    pub other_names: Vec<String>,
    /// How many parents, partners, siblings and children their record links.
    pub family: u32,
    /// How many New Testament verses name them: its words are not tagged
    /// one by one, so [`NameSummary::occurrences`] counts the Hebrew alone.
    pub new_testament_verses: u32,
}

/// The verse a record's key (`no7a@Gen.5.29`, `maria@Mat.27.56a`) names.
fn key_verse(key: &str) -> Option<(u8, u8, u8)> {
    let reference = key.split_once('@')?.1;
    parse_reference(reference.trim_end_matches(|c: char| c.is_ascii_alphabetic()))
}

impl Bible {
    /// Every person, by name, each with the verse first naming them, their
    /// other names and the size of their family: a directory to search.
    /// Empty for a database built before names were.
    pub fn people(&self) -> rusqlite::Result<Vec<PersonEntry>> {
        if !self.has_table("name_entity")? {
            return Ok(Vec::new());
        }
        let conn = self.conn();
        let mut people = conn
            .prepare(
                "SELECT entity_id, key, name, category, description, origin, occurrences \
                 FROM data.name_entity WHERE kind = 'person' ORDER BY name, entity_id",
            )?
            .query_map([], |row| {
                let key: String = row.get(1)?;
                Ok(PersonEntry {
                    first: key_verse(&key),
                    person: NameSummary {
                        id: row.get(0)?,
                        key,
                        name: row.get(2)?,
                        kind: NameKind::Person,
                        description: row.get(4)?,
                        origin: row.get(5)?,
                        occurrences: row.get(6)?,
                    },
                    sort: PersonSort::parse(&row.get::<_, String>(3)?),
                    other_names: Vec::new(),
                    family: 0,
                    new_testament_verses: 0,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let index: HashMap<u32, usize> = people
            .iter()
            .enumerate()
            .map(|(i, p)| (p.person.id, i))
            .collect();
        let mut forms = conn.prepare(
            "SELECT entity_id, hebrew, english FROM data.name_form ORDER BY entity_id, ord",
        )?;
        let mut rows = forms.query([])?;
        while let Some(row) = rows.next()? {
            let Some(&i) = index.get(&row.get::<_, u32>(0)?) else {
                continue;
            };
            let english: String = row.get(2)?;
            let hebrew: String = row.get(1)?;
            let person = &mut people[i];
            for name in english.split("; ").chain([hebrew.as_str()]) {
                if !name.is_empty()
                    && name != person.person.name
                    && !person.other_names.iter().any(|n| n == name)
                {
                    person.other_names.push(name.to_string());
                }
            }
        }
        let mut links = conn.prepare(
            "SELECT entity_id, COUNT(*) FROM data.name_link \
             WHERE relation IN ('father', 'mother', 'sibling', 'partner', 'child') \
             GROUP BY entity_id",
        )?;
        let mut rows = links.query([])?;
        while let Some(row) = rows.next()? {
            if let Some(&i) = index.get(&row.get::<_, u32>(0)?) {
                people[i].family = row.get(1)?;
            }
        }
        // The New Testament from book 40, packed as `book << 16 | chapter << 8 | verse`.
        if self.has_table("name_verse")? {
            let mut verses = conn.prepare(
                "SELECT entity_id, COUNT(*) FROM data.name_verse WHERE ref >= ?1 GROUP BY entity_id",
            )?;
            let mut rows = verses.query([40_i64 << 16])?;
            while let Some(row) = rows.next()? {
                if let Some(&i) = index.get(&row.get::<_, u32>(0)?) {
                    people[i].new_testament_verses = row.get(1)?;
                }
            }
        }
        Ok(people)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn key_verses_parse() {
        assert_eq!(key_verse("no7a@Gen.5.29"), Some((1, 5, 29)));
        assert_eq!(key_verse("maria@Mat.27.56a"), Some((40, 27, 56)));
        // Ruth is the Tanakh's 31st book.
        assert_eq!(key_verse("rwwt@Rut.1.4"), Some((31, 1, 4)));
        assert_eq!(key_verse("nokey"), None);
    }

    /// Every person is listed once, by name, men and women told apart, with
    /// the verse first naming them. Skips a database built before names were.
    #[test]
    fn people_are_listed() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            eprintln!("skipping: data/haqor.db not generated in this checkout");
            return;
        }
        let bible = Bible::open(data).unwrap();
        let people = bible.people().unwrap();
        if people.is_empty() {
            eprintln!("skipping: haqor.db has no names");
            return;
        }
        assert!(people.len() > 2500, "{}", people.len());
        assert!(
            people
                .windows(2)
                .all(|w| w[0].person.name <= w[1].person.name)
        );
        assert!(people.iter().all(|p| p.person.kind == NameKind::Person));
        let ruth = people.iter().find(|p| p.person.name == "Ruth").unwrap();
        assert_eq!(ruth.sort, PersonSort::Woman);
        assert_eq!(ruth.first, Some((31, 1, 4)));
        assert!(ruth.family > 0, "{ruth:?}");
        assert!(ruth.other_names.iter().any(|n| n.contains('ר')), "{ruth:?}");
        let paul = people.iter().find(|p| p.person.name == "Paul").unwrap();
        assert_eq!(paul.sort, PersonSort::Man);
        assert!(paul.first.unwrap().0 >= 40, "{paul:?}");
        assert_eq!(paul.person.occurrences, 0);
        assert!(paul.new_testament_verses > 100, "{paul:?}");
        assert_eq!(ruth.new_testament_verses, 1, "{ruth:?}");
        assert!(people.iter().filter(|p| p.first.is_some()).count() * 100 > people.len() * 99);
    }
}
