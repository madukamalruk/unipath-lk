//! Reads `data/curated/requirements/requirements-2025-2026.json` into core
//! [`Requirement`]s. Shared by `unipath-tools` (validation) and the app
//! (which includes this file with `#[path]`), so both read the data the same
//! way. Depends only on serde, serde_json and `unipath-core`.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Deserialize;
use unipath_core::requirements::{Combination, Grade, Requirement, Rule, Slot, SubjectSet};

/// Slot entry meaning "any A/L subject".
const ANY: &str = "any";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementsFile {
    pub academic_year: String,
    pub source_url: String,
    pub checked_on: String,
    pub source_ids: Vec<String>,
    pub note: String,
    pub subjects: Vec<SubjectName>,
    pub lists: BTreeMap<String, Vec<String>>,
    pub templates: BTreeMap<String, Vec<RawCombo>>,
    pub courses: Vec<CourseEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubjectName {
    pub id: String,
    pub name: String,
}

/// A slot is `[grade, subject-or-@list, ...]`; a combination is three slots.
type RawCombo = Vec<Vec<String>>;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum CombosField {
    Template(String),
    Inline(Vec<RawCombo>),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CourseEntry {
    pub course: String,
    pub section: String,
    pub pages: Vec<u16>,
    #[serde(default)]
    pub combos: Option<CombosField>,
    #[serde(default)]
    pub unencoded: Option<String>,
    /// Hand-written rule text for rules whose generated text reads badly.
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub also: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CourseRequirement {
    pub requirement: Requirement,
    pub text: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RequirementsCatalog {
    pub source_url: String,
    pub checked_on: String,
    pub source_ids: Vec<String>,
    /// `(id, name)` in file order.
    pub subjects: Vec<(String, String)>,
    pub courses: HashMap<String, CourseRequirement>,
}

impl RequirementsCatalog {
    /// Handbook name for a subject id; the id itself if unknown.
    pub fn subject_name(&self, id: &str) -> String {
        self.subjects
            .iter()
            .find(|(s, _)| s == id)
            .map_or_else(|| id.to_string(), |(_, n)| n.clone())
    }
}

/// Parses and checks the file. Every problem is reported, not just the first.
pub fn parse(json: &str) -> Result<RequirementsCatalog, Vec<String>> {
    let file: RequirementsFile =
        serde_json::from_str(json).map_err(|e| vec![format!("requirements: {e}")])?;
    let mut problems = Vec::new();
    let known: HashSet<&str> = file.subjects.iter().map(|s| s.id.as_str()).collect();
    for (name, ids) in &file.lists {
        for id in ids {
            if !known.contains(id.as_str()) {
                problems.push(format!("list {name:?}: unknown subject {id:?}"));
            }
        }
    }
    let mut courses = HashMap::new();
    for entry in &file.courses {
        let at = &entry.course;
        let rule = match (&entry.combos, &entry.unencoded) {
            (Some(field), None) => {
                let raw = match field {
                    CombosField::Inline(raw) => Some(raw),
                    CombosField::Template(t) => {
                        let found = file.templates.get(t);
                        if found.is_none() {
                            problems.push(format!("{at:?}: unknown template {t:?}"));
                        }
                        found
                    }
                };
                raw.map(|raw| {
                    let combos: Vec<Combination> = raw
                        .iter()
                        .filter_map(|c| combination(c, &file, &known, at, &mut problems))
                        .collect();
                    Rule::AnyOf(combos)
                })
            }
            (None, Some(summary)) => Some(Rule::Unencoded {
                summary: summary.clone(),
            }),
            _ => {
                problems.push(format!("{at:?}: needs exactly one of combos or unencoded"));
                None
            }
        };
        let Some(rule) = rule else { continue };
        match Requirement::new(
            rule,
            entry.also.clone(),
            entry.section.clone(),
            entry.pages.clone(),
        ) {
            Ok(requirement) => {
                let value = CourseRequirement {
                    requirement,
                    text: entry.text.clone(),
                };
                if courses.insert(entry.course.clone(), value).is_some() {
                    problems.push(format!("{at:?}: listed twice"));
                }
            }
            Err(e) => problems.push(format!("{at:?}: {e:?} (a handbook page is required)")),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(RequirementsCatalog {
        source_url: file.source_url,
        checked_on: file.checked_on,
        source_ids: file.source_ids,
        subjects: file.subjects.into_iter().map(|s| (s.id, s.name)).collect(),
        courses,
    })
}

fn combination(
    raw: &RawCombo,
    file: &RequirementsFile,
    known: &HashSet<&str>,
    at: &str,
    problems: &mut Vec<String>,
) -> Option<Combination> {
    let slots: Vec<Slot> = raw
        .iter()
        .filter_map(|s| slot(s, file, known, at, problems))
        .collect();
    if raw.len() != 3 {
        problems.push(format!("{at:?}: a combination needs three slots"));
        return None;
    }
    let slots: [Slot; 3] = slots.try_into().ok()?;
    match Combination::new(slots) {
        Ok(c) => Some(c),
        Err(e) => {
            problems.push(format!("{at:?}: {e:?}"));
            None
        }
    }
}

fn slot(
    raw: &[String],
    file: &RequirementsFile,
    known: &HashSet<&str>,
    at: &str,
    problems: &mut Vec<String>,
) -> Option<Slot> {
    let (letter, entries) = raw.split_first()?;
    let Some(min) = Grade::from_letter(letter) else {
        problems.push(format!("{at:?}: unknown grade {letter:?}"));
        return None;
    };
    if entries.iter().any(|e| e == ANY) {
        if entries.len() != 1 {
            problems.push(format!("{at:?}: \"any\" must stand alone in a slot"));
            return None;
        }
        return Some(Slot {
            from: SubjectSet::Any,
            min,
        });
    }
    let mut ids: Vec<String> = Vec::new();
    for e in entries {
        let expanded: Vec<&String> = match e.strip_prefix('@') {
            Some(list) => match file.lists.get(list) {
                Some(items) => items.iter().collect(),
                None => {
                    problems.push(format!("{at:?}: unknown list {list:?}"));
                    return None;
                }
            },
            None => vec![e],
        };
        for id in expanded {
            if !known.contains(id.as_str()) {
                problems.push(format!("{at:?}: unknown subject {id:?}"));
                return None;
            }
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
    }
    Some(Slot {
        from: SubjectSet::OneOf(ids),
        min,
    })
}
