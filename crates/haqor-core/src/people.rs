//! Every person of the Bible, for a directory to search: the people's
//! counterpart to [`crate::bible::Bible::places`].

use std::collections::{HashMap, HashSet, VecDeque};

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
}

/// One entry of [`Bible::encyclopedia`].
#[derive(Clone, Debug, PartialEq)]
pub struct EncyclopediaEntry {
    pub name: NameSummary,
    /// As [`crate::names::NameEntity::category`].
    pub category: String,
    /// As [`PersonEntry::first`].
    pub first: Option<(u8, u8, u8)>,
    /// As [`PersonEntry::other_names`].
    pub other_names: Vec<String>,
}

/// The names `others` gives besides `name`, each once.
fn besides(name: &str, others: Option<Vec<String>>) -> Vec<String> {
    let mut seen = HashSet::from([String::new(), name.to_string()]);
    others
        .unwrap_or_default()
        .into_iter()
        .filter(|n| seen.insert(n.clone()))
        .collect()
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
            .prepare(&format!(
                "SELECT e.entity_id, e.key, e.name, e.category, e.description, e.origin, \
                   e.occurrences, {} \
                 FROM data.name_entity e WHERE e.kind = 'person' ORDER BY e.name, e.entity_id",
                self.new_testament_verses_sql("e.entity_id")?
            ))?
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
                        new_testament_verses: row.get(7)?,
                    },
                    sort: PersonSort::parse(&row.get::<_, String>(3)?),
                    other_names: Vec::new(),
                    family: 0,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut other_names = self.other_names()?;
        let index: HashMap<u32, usize> = people
            .iter()
            .enumerate()
            .map(|(i, p)| (p.person.id, i))
            .collect();
        for person in &mut people {
            person.other_names =
                besides(&person.person.name, other_names.remove(&person.person.id));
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
        Ok(people)
    }

    /// The English names translations give each record and its Hebrew
    /// spellings, by record, in the order of its forms.
    fn other_names(&self) -> rusqlite::Result<HashMap<u32, Vec<String>>> {
        let mut names: HashMap<u32, Vec<String>> = HashMap::new();
        let mut forms = self.conn().prepare(
            "SELECT entity_id, hebrew, english FROM data.name_form ORDER BY entity_id, ord",
        )?;
        let mut rows = forms.query([])?;
        while let Some(row) = rows.next()? {
            let hebrew: String = row.get(1)?;
            let english: String = row.get(2)?;
            let own = names.entry(row.get(0)?).or_default();
            own.extend(english.split("; ").map(str::to_string));
            own.push(hebrew);
        }
        Ok(names)
    }

    /// Everything named that is neither a person, a people nor a place, by
    /// name: God, the false gods, feasts, months, musical terms, stars,
    /// parties and the rest. Empty for a database built before names were.
    pub fn encyclopedia(&self) -> rusqlite::Result<Vec<EncyclopediaEntry>> {
        if !self.has_table("name_entity")? {
            return Ok(Vec::new());
        }
        let mut other_names = self.other_names()?;
        // TIPNR files a few under persons which are none: Baal-zebub, Michael,
        // the book of Jashar.
        self.conn()
            .prepare(&format!(
                "SELECT e.entity_id, e.key, e.name, e.kind, e.category, e.description, \
                   e.origin, e.occurrences, {} \
                 FROM data.name_entity e WHERE e.kind = 'other' \
                   OR e.category IN ('God', 'False god', 'Angel', 'Animal', 'Musical', \
                     'Star', 'Time', 'Title', 'Other') \
                 ORDER BY e.name, e.entity_id",
                self.new_testament_verses_sql("e.entity_id")?
            ))?
            .query_map([], |row| {
                let id: u32 = row.get(0)?;
                let key: String = row.get(1)?;
                let name: String = row.get(2)?;
                Ok(EncyclopediaEntry {
                    first: key_verse(&key),
                    other_names: besides(&name, other_names.remove(&id)),
                    category: row.get(4)?,
                    name: NameSummary {
                        id,
                        key,
                        name,
                        kind: NameKind::parse(&row.get::<_, String>(3)?),
                        description: row.get(5)?,
                        origin: row.get(6)?,
                        occurrences: row.get(7)?,
                        new_testament_verses: row.get(8)?,
                    },
                })
            })?
            .collect()
    }
}

/// Adam's key, where [`Bible::line_of_christ`] starts.
pub const ADAM_KEY: &str = "2aadaam@Gen.2.19";

/// Jesus' key, where [`Bible::line_of_christ`] ends.
pub const CHRIST_KEY: &str = "ihsous@Mat.1.1";

/// The relations that make a family: the rest (founder, inhabitant, land)
/// are left off a family tree.
const FAMILY: [&str; 5] = ["father", "mother", "partner", "sibling", "child"];

/// Someone linked to a generation of [`LineOfChrist::line`] without being
/// on it.
#[derive(Clone, Debug, PartialEq)]
pub struct LineKin {
    pub person: NameSummary,
    /// What they are to the one on the line, as [`crate::names::NameLink`]:
    /// `father`, `mother`, `partner`, `sibling` or `child`.
    pub relation: String,
    /// As [`crate::names::NameLink::flag`].
    pub flag: String,
    /// The index in [`LineOfChrist::line`] of the one they are linked to.
    pub generation: usize,
    pub sort: PersonSort,
    /// Their parents as the records give them, fathers first: which wife
    /// bore a child.
    pub parents: Vec<u32>,
}

/// One generation of [`LineOfChrist::line`].
#[derive(Clone, Debug, PartialEq)]
pub struct LinePerson {
    pub person: NameSummary,
    pub sort: PersonSort,
    /// Their parents as the records give them, fathers first.
    pub parents: Vec<u32>,
}

/// The line from Adam to Christ, generation by generation, and everyone
/// linked to it.
#[derive(Clone, Debug, PartialEq)]
pub struct LineOfChrist {
    /// Adam first, Jesus last, each the child of the one before.
    pub line: Vec<LinePerson>,
    /// Each person linked to the line once, under the first generation they
    /// are linked to, in the order of that one's links.
    pub kin: Vec<LineKin>,
}

impl Bible {
    /// The line from Adam to Christ as the records' parents link it: the
    /// fewest generations between them, through the father wherever the
    /// father and the mother both lead back to Adam. The records give Jesus
    /// Mary as his mother and Heli as her father, so the line is Luke's.
    /// With it everyone linked to the line by family: partners, children,
    /// brothers and sisters, and parents off the line. `None` for a database
    /// built before names were, or whose links do not join the two.
    pub fn line_of_christ(&self) -> rusqlite::Result<Option<LineOfChrist>> {
        if !self.has_table("name_link")? {
            return Ok(None);
        }
        let conn = self.conn();
        let mut sorts: HashMap<u32, PersonSort> = HashMap::new();
        let mut summaries: HashMap<u32, NameSummary> = conn
            .prepare(&format!(
                "SELECT e.entity_id, e.key, e.name, e.kind, e.description, e.origin, \
                   e.occurrences, e.category, {} \
                 FROM data.name_entity e",
                self.new_testament_verses_sql("e.entity_id")?
            ))?
            .query_map([], |row| {
                sorts.insert(row.get(0)?, PersonSort::parse(&row.get::<_, String>(7)?));
                Ok((
                    row.get(0)?,
                    NameSummary {
                        id: row.get(0)?,
                        key: row.get(1)?,
                        name: row.get(2)?,
                        kind: NameKind::parse(&row.get::<_, String>(3)?),
                        description: row.get(4)?,
                        origin: row.get(5)?,
                        occurrences: row.get(6)?,
                        new_testament_verses: row.get(8)?,
                    },
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let id_of = |key: &str| summaries.values().find(|s| s.key == key).map(|s| s.id);
        let (Some(adam), Some(christ)) = (id_of(ADAM_KEY), id_of(CHRIST_KEY)) else {
            return Ok(None);
        };
        // Each person's family links, in order.
        let mut links: HashMap<u32, Vec<(String, String, u32)>> = HashMap::new();
        let mut stmt = conn.prepare(
            "SELECT entity_id, relation, flag, other_id FROM data.name_link \
             ORDER BY entity_id, ord",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let relation: String = row.get(1)?;
            if FAMILY.contains(&relation.as_str()) {
                links
                    .entry(row.get(0)?)
                    .or_default()
                    .push((relation, row.get(2)?, row.get(3)?));
            }
        }
        // Each person's parents, fathers first, and children.
        let mut parents: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
        for (&id, own) in &links {
            for relation in ["father", "mother"] {
                for (_, _, parent) in own.iter().filter(|(r, _, _)| r == relation) {
                    parents.entry(id).or_default().push(*parent);
                    children.entry(*parent).or_default().push(id);
                }
            }
        }
        // Parents as recorded either way: by the child's father and mother,
        // or by the parent's child.
        let mut recorded = parents.clone();
        for (&id, own) in &links {
            for (_, _, child) in own.iter().filter(|(r, _, _)| r == "child") {
                let of = recorded.entry(*child).or_default();
                if !of.contains(&id) {
                    of.push(id);
                }
            }
        }
        let parents_of = |id: &u32| recorded.get(id).cloned().unwrap_or_default();
        let sort_of = |id: &u32| sorts.get(id).copied().unwrap_or(PersonSort::Other);
        // Generations down from Adam.
        let mut depth: HashMap<u32, usize> = HashMap::from([(adam, 0)]);
        let mut queue = VecDeque::from([adam]);
        while let Some(id) = queue.pop_front() {
            let next = depth[&id] + 1;
            for &child in children.get(&id).into_iter().flatten() {
                if let std::collections::hash_map::Entry::Vacant(slot) = depth.entry(child) {
                    slot.insert(next);
                    queue.push_back(child);
                }
            }
        }
        let Some(&generations) = depth.get(&christ) else {
            return Ok(None);
        };
        let mut ids = vec![christ];
        for at in (0..generations).rev() {
            let child = *ids.last().unwrap();
            let Some(&parent) = parents
                .get(&child)
                .into_iter()
                .flatten()
                .find(|p| depth.get(p) == Some(&at))
            else {
                return Ok(None);
            };
            ids.push(parent);
        }
        ids.reverse();
        let on_line: HashSet<u32> = ids.iter().copied().collect();
        let mut seen = on_line.clone();
        let mut kin = Vec::new();
        // Partners first, so a wife stands beside her husband though she is
        // also another's daughter on the line (Sarah, Terah's, Gen 20:12).
        for partners in [true, false] {
            for (generation, id) in ids.iter().enumerate() {
                for (relation, flag, other) in links.get(id).into_iter().flatten() {
                    if (relation == "partner") == partners
                        && seen.insert(*other)
                        && let Some(person) = summaries.get(other)
                    {
                        kin.push(LineKin {
                            person: person.clone(),
                            relation: relation.clone(),
                            flag: flag.clone(),
                            generation,
                            sort: sort_of(other),
                            parents: parents_of(other),
                        });
                    }
                }
            }
        }
        // In the order of the line, each generation's partners first.
        kin.sort_by_key(|k: &LineKin| k.generation);
        let line: Vec<LinePerson> = ids
            .iter()
            .filter_map(|id| {
                Some(LinePerson {
                    person: summaries.remove(id)?,
                    sort: sort_of(id),
                    parents: parents_of(id),
                })
            })
            .collect();
        // A link to a record the build left out breaks the line.
        Ok((line.len() == ids.len()).then_some(LineOfChrist { line, kin }))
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
        assert!(paul.person.new_testament_verses > 100, "{paul:?}");
        assert_eq!(ruth.person.new_testament_verses, 1, "{ruth:?}");
        // A name's own page counts as the list does.
        for person in [&ruth.person, &paul.person] {
            let entity = bible.name_entity(person.id).unwrap().unwrap();
            assert_eq!(&entity.summary, person);
        }
        assert!(people.iter().filter(|p| p.first.is_some()).count() * 100 > people.len() * 99);
    }

    /// What is neither a person nor a place is listed once, by name, under
    /// its category, with the names a search finds it by.
    #[test]
    fn the_encyclopedia_lists_what_is_no_person_or_place() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            eprintln!("skipping: data/haqor.db not generated in this checkout");
            return;
        }
        let entries = Bible::open(data).unwrap().encyclopedia().unwrap();
        if entries.is_empty() {
            eprintln!("skipping: haqor.db has no names");
            return;
        }
        assert!(entries.len() > 100, "{}", entries.len());
        assert!(entries.windows(2).all(|w| w[0].name.name <= w[1].name.name));
        assert!(entries.iter().all(|e| {
            e.name.kind != NameKind::Place
                && !matches!(e.category.as_str(), "Male" | "Female" | "Place")
        }));
        let category = |name: &str| {
            let found = entries.iter().find(|e| e.name.name == name);
            found
                .unwrap_or_else(|| panic!("no {name}"))
                .category
                .as_str()
        };
        assert_eq!(category("Yahweh"), "God");
        assert_eq!(category("Elohim"), "Title");
        assert_eq!(category("Angels (Elohim)"), "Angel");
        // Filed under persons, but none.
        assert_eq!(category("Baal-zebub"), "False god");
        assert_eq!(category("Dagon"), "False god");
        assert_eq!(category("Passover"), "Time");
        assert_eq!(category("Leviathan"), "Animal");
        // A party, not a people.
        assert_eq!(category("Pharisee"), "Group");
        assert!(!entries.iter().any(|e| e.name.name == "Kenites"));
        let selah = entries.iter().find(|e| e.name.name == "Selah").unwrap();
        assert!(
            selah.other_names.iter().any(|n| n.contains('ס')),
            "{selah:?}"
        );
        assert!(selah.first.is_some());
    }

    /// The line runs from Adam to Christ by Luke's genealogy, through the
    /// fathers where both parents lead back, and gathers those linked to it.
    #[test]
    fn the_line_of_christ_runs_from_adam() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            eprintln!("skipping: data/haqor.db not generated in this checkout");
            return;
        }
        let bible = Bible::open(data).unwrap();
        let Some(line) = bible.line_of_christ().unwrap() else {
            eprintln!("skipping: haqor.db does not join Adam to Christ");
            return;
        };
        let names: Vec<&str> = line.line.iter().map(|p| p.person.name.as_str()).collect();
        assert_eq!(line.line.first().unwrap().person.key, ADAM_KEY);
        assert_eq!(line.line.last().unwrap().person.key, CHRIST_KEY);
        assert_eq!(&names[..3], ["Adam", "Seth", "Enosh"], "{names:?}");
        let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
        // Isaac through Abraham, not Sarah; Israel through Isaac.
        assert_eq!(at("Isaac"), at("Abraham") + 1, "{names:?}");
        assert_eq!(at("Israel"), at("Isaac") + 1, "{names:?}");
        assert_eq!(at("Nathan"), at("David") + 1, "{names:?}");
        assert_eq!(names[names.len() - 2], "Mary", "{names:?}");
        let kin = |name: &str| {
            line.kin
                .iter()
                .find(|k| k.person.name == name)
                .unwrap_or_else(|| panic!("{name} is not linked"))
        };
        assert_eq!(kin("Eve").relation, "partner");
        assert_eq!(kin("Eve").generation, 0);
        assert_eq!(kin("Cain").relation, "child");
        assert_eq!(kin("Sarah").relation, "partner");
        assert_eq!(line.line[kin("Solomon").generation].person.name, "David");
        // Joseph, Mary's husband, not Israel's son.
        let joseph = line
            .kin
            .iter()
            .find(|k| k.person.key == "iwshf@Mat.1.16")
            .unwrap();
        assert_eq!(joseph.relation, "partner");
        assert_eq!(line.line[joseph.generation].person.name, "Mary");
        assert!(
            line.kin
                .windows(2)
                .all(|w| w[0].generation <= w[1].generation)
        );
        // No one is listed twice, nor anyone on the line.
        let mut ids: Vec<u32> = line.kin.iter().map(|k| k.person.id).collect();
        ids.extend(line.line.iter().map(|p| p.person.id));
        let count = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), count);
        // Each says whether a man or a woman, and whose child.
        assert_eq!(line.line[0].sort, PersonSort::Man);
        assert_eq!(line.line[line.line.len() - 2].sort, PersonSort::Woman);
        let hagar = kin("Hagar");
        assert_eq!(hagar.sort, PersonSort::Woman);
        assert!(kin("Ishmael").parents.contains(&hagar.person.id));
    }
}
