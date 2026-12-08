//! Reads `data/curated/programmes/programmes-2026.json` into core route types.
//! Shared by `unipath-tools` (validation) and the app (which includes this
//! file with `#[path]`). Depends only on serde, serde_json and `unipath-core`.
//!
//! Every programme and every progression must name its source and the date
//! it was checked; a record without them is rejected, never shipped.

use std::collections::HashSet;

use serde::Deserialize;
use unipath_core::eligibility::District;
use unipath_core::requirements::Grade;
use unipath_core::routes::{AlRoute, Entry, OlRule, Programme, Progression, StudyMode};
use unipath_core::streams::Stream;

pub const PROVIDER_KINDS: [&str; 5] = ["sliate", "vocational", "ousl", "external", "private"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    note: String,
    areas: Vec<AreaName>,
    programmes: Vec<RawProgramme>,
    progressions: Vec<RawProgression>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AreaName {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProgramme {
    id: String,
    provider: String,
    provider_kind: String,
    name: String,
    award: String,
    duration: String,
    mode: String,
    intake: String,
    areas: Vec<String>,
    #[serde(default)]
    entry: Option<Vec<RawRoute>>,
    #[serde(default)]
    entry_unencoded: Option<String>,
    entry_text: String,
    #[serde(default)]
    also: Vec<String>,
    /// O/L condition for direct entry, only where the source states it.
    #[serde(default)]
    ol: Option<RawOl>,
    /// Study modes the source states; empty = not stated.
    #[serde(default)]
    modes: Vec<String>,
    /// Districts where the source says it is taught; empty = not stated.
    #[serde(default)]
    districts: Vec<String>,
    /// Page of the source listing the districts.
    #[serde(default)]
    districts_page: Option<u16>,
    /// Verified published fee summary; `None` means fees are not published/verified.
    #[serde(default)]
    fee_summary: Option<String>,
    /// Verified awarding body / UGC recognition statement.
    #[serde(default)]
    recognition: Option<String>,
    #[serde(default)]
    source_id: String,
    #[serde(default)]
    source_url: String,
    #[serde(default)]
    source_page: Option<u16>,
    #[serde(default)]
    checked_on: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOl {
    #[serde(default)]
    maths: Option<String>,
    #[serde(default)]
    english: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRoute {
    streams: Vec<String>,
    subjects: Vec<Vec<String>>,
    grades: [String; 3],
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProgression {
    from: String,
    to: String,
    #[serde(default)]
    statement: String,
    #[serde(default)]
    conditions: Vec<String>,
    #[serde(default)]
    source_id: String,
    #[serde(default)]
    source_url: String,
    #[serde(default)]
    source_page: Option<u16>,
    #[serde(default)]
    checked_on: String,
}

/// Display facts for a programme; `ProgrammeCatalog::programmes` holds the
/// rule at the same index.
#[derive(Debug, Clone)]
pub struct ProgrammeInfo {
    pub id: String,
    pub provider: String,
    pub provider_kind: String,
    pub name: String,
    pub award: String,
    pub duration: String,
    pub mode: String,
    pub intake: String,
    pub entry_text: String,
    pub also: Vec<String>,
    pub districts_page: Option<u16>,
    pub fee_summary: Option<String>,
    pub recognition: Option<String>,
    pub source_id: String,
    pub source_url: String,
    pub source_page: Option<u16>,
    pub checked_on: String,
}

#[derive(Debug, Clone)]
pub struct ProgressionInfo {
    pub statement: String,
    pub conditions: Vec<String>,
    pub source_id: String,
    pub source_url: String,
    pub source_page: Option<u16>,
    pub checked_on: String,
}

#[derive(Debug, Clone)]
pub struct ProgrammeCatalog {
    pub note: String,
    /// `(id, name)` in file order.
    pub areas: Vec<(String, String)>,
    pub programmes: Vec<Programme>,
    pub info: Vec<ProgrammeInfo>,
    pub progressions: Vec<Progression>,
    pub progression_info: Vec<ProgressionInfo>,
}

impl ProgrammeCatalog {
    pub fn area_name(&self, id: &str) -> Option<&str> {
        self.areas
            .iter()
            .find(|(a, _)| a == id)
            .map(|(_, n)| n.as_str())
    }

    /// Subject ids the entry rules use, for checking against the subject list.
    pub fn subject_ids(&self) -> Vec<(&str, &str)> {
        let mut out = Vec::new();
        for (p, info) in self.programmes.iter().zip(&self.info) {
            if let Entry::Al(routes) = &p.entry {
                for r in routes {
                    for slot in &r.subjects {
                        for s in slot {
                            out.push((info.id.as_str(), s.as_str()));
                        }
                    }
                }
            }
        }
        out
    }
}

fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// The fields every curated record carries: source and checked date.
fn provenance(
    at: &str,
    source_id: &str,
    source_url: &str,
    checked_on: &str,
    problems: &mut Vec<String>,
) {
    if source_url.trim().is_empty() {
        problems.push(format!("{at}: missing source_url"));
    } else if !source_url.starts_with("https://") {
        problems.push(format!("{at}: source_url must be https"));
    }
    if checked_on.trim().is_empty() {
        problems.push(format!("{at}: missing checked_on"));
    } else if !is_iso_date(checked_on) {
        problems.push(format!("{at}: checked_on {checked_on:?} is not YYYY-MM-DD"));
    }
    if source_id.trim().is_empty() {
        problems.push(format!("{at}: missing source_id"));
    }
}

/// Parses and checks the file. Every problem is reported, not just the first.
pub fn parse(json: &str) -> Result<ProgrammeCatalog, Vec<String>> {
    let file: File = serde_json::from_str(json).map_err(|e| vec![format!("programmes: {e}")])?;
    let mut problems = Vec::new();
    let areas: HashSet<&str> = file.areas.iter().map(|a| a.id.as_str()).collect();
    let mut ids = HashSet::new();
    let mut programmes = Vec::new();
    let mut info = Vec::new();
    for p in &file.programmes {
        let at = format!("{:?}", p.id);
        if !ids.insert(p.id.as_str()) {
            problems.push(format!("{at}: listed twice"));
        }
        provenance(
            &at,
            &p.source_id,
            &p.source_url,
            &p.checked_on,
            &mut problems,
        );
        if !PROVIDER_KINDS.contains(&p.provider_kind.as_str()) {
            problems.push(format!("{at}: unknown provider_kind {:?}", p.provider_kind));
        }
        for (name, value) in [
            ("provider", &p.provider),
            ("name", &p.name),
            ("award", &p.award),
            ("entry_text", &p.entry_text),
        ] {
            if value.trim().is_empty() {
                problems.push(format!("{at}: missing {name}"));
            }
        }
        if p.areas.is_empty() {
            problems.push(format!("{at}: no area"));
        }
        for a in &p.areas {
            if !areas.contains(a.as_str()) {
                problems.push(format!("{at}: unknown area {a:?}"));
            }
        }
        let entry = match (&p.entry, &p.entry_unencoded) {
            (Some(routes), None) => {
                if routes.is_empty() {
                    problems.push(format!("{at}: entry has no A/L route"));
                }
                Entry::Al(
                    routes
                        .iter()
                        .filter_map(|r| al_route(r, &at, &mut problems))
                        .collect(),
                )
            }
            (None, Some(summary)) => Entry::Unencoded {
                summary: summary.clone(),
            },
            _ => {
                problems.push(format!(
                    "{at}: needs exactly one of entry or entry_unencoded"
                ));
                continue;
            }
        };
        let ol_grade = |g: &Option<String>, problems: &mut Vec<String>| {
            g.as_ref()
                .and_then(|letter| match Grade::from_letter(letter) {
                    Some(g) if g != Grade::F => Some(g),
                    _ => {
                        problems.push(format!("{at}: unknown O/L grade {letter:?}"));
                        None
                    }
                })
        };
        let ol = match &p.ol {
            None => OlRule::default(),
            Some(raw) => OlRule {
                maths: ol_grade(&raw.maths, &mut problems),
                english: ol_grade(&raw.english, &mut problems),
            },
        };
        let mut modes = Vec::new();
        for m in &p.modes {
            match StudyMode::from_id(m) {
                Some(m) => modes.push(m),
                None => problems.push(format!("{at}: unknown study mode {m:?}")),
            }
        }
        let mut districts = Vec::new();
        for d in &p.districts {
            match d.parse::<District>() {
                Ok(d) => districts.push(d),
                Err(_) => problems.push(format!("{at}: unknown district {d:?}")),
            }
        }
        if !p.districts.is_empty() && p.districts_page.is_none() {
            problems.push(format!("{at}: districts need districts_page"));
        }
        if let Some(f) = &p.fee_summary
            && f.trim().is_empty()
        {
            problems.push(format!("{at}: blank fee_summary"));
        }
        if let Some(r) = &p.recognition
            && r.trim().is_empty()
        {
            problems.push(format!("{at}: blank recognition"));
        }
        programmes.push(Programme {
            id: p.id.clone(),
            areas: p.areas.clone(),
            entry,
            ol,
            modes,
            districts,
        });
        info.push(ProgrammeInfo {
            id: p.id.clone(),
            provider: p.provider.clone(),
            provider_kind: p.provider_kind.clone(),
            name: p.name.clone(),
            award: p.award.clone(),
            duration: p.duration.clone(),
            mode: p.mode.clone(),
            intake: p.intake.clone(),
            entry_text: p.entry_text.clone(),
            also: p.also.clone(),
            districts_page: p.districts_page,
            fee_summary: p.fee_summary.clone(),
            recognition: p.recognition.clone(),
            source_id: p.source_id.clone(),
            source_url: p.source_url.clone(),
            source_page: p.source_page,
            checked_on: p.checked_on.clone(),
        });
    }
    let mut links = HashSet::new();
    let mut progressions = Vec::new();
    let mut progression_info = Vec::new();
    for l in &file.progressions {
        let at = format!("{} -> {}", l.from, l.to);
        provenance(
            &at,
            &l.source_id,
            &l.source_url,
            &l.checked_on,
            &mut problems,
        );
        if l.statement.trim().is_empty() {
            problems.push(format!("{at}: missing statement"));
        }
        for end in [&l.from, &l.to] {
            if !ids.contains(end.as_str()) {
                problems.push(format!("{at}: unknown programme {end:?}"));
            }
        }
        if l.from == l.to {
            problems.push(format!("{at}: leads to itself"));
        }
        if !links.insert((l.from.as_str(), l.to.as_str())) {
            problems.push(format!("{at}: listed twice"));
        }
        progressions.push(Progression {
            from: l.from.clone(),
            to: l.to.clone(),
        });
        progression_info.push(ProgressionInfo {
            statement: l.statement.clone(),
            conditions: l.conditions.clone(),
            source_id: l.source_id.clone(),
            source_url: l.source_url.clone(),
            source_page: l.source_page,
            checked_on: l.checked_on.clone(),
        });
    }
    for a in &file.areas {
        if !file.programmes.iter().any(|p| p.areas.contains(&a.id)) {
            problems.push(format!("area {:?} has no programme", a.id));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(ProgrammeCatalog {
        note: file.note,
        areas: file.areas.into_iter().map(|a| (a.id, a.name)).collect(),
        programmes,
        info,
        progressions,
        progression_info,
    })
}

fn al_route(raw: &RawRoute, at: &str, problems: &mut Vec<String>) -> Option<AlRoute> {
    let mut ok = true;
    let mut streams = Vec::new();
    for s in &raw.streams {
        match Stream::from_id(s) {
            Some(k) => streams.push(k),
            None => {
                problems.push(format!("{at}: unknown stream {s:?}"));
                ok = false;
            }
        }
    }
    let mut grades = [Grade::S; 3];
    for (slot, letter) in grades.iter_mut().zip(&raw.grades) {
        match Grade::from_letter(letter) {
            Some(g) if g != Grade::F => *slot = g,
            _ => {
                problems.push(format!("{at}: unknown grade {letter:?}"));
                ok = false;
            }
        }
    }
    if raw.subjects.len() > 3 || raw.subjects.iter().any(Vec::is_empty) {
        problems.push(format!("{at}: up to three non-empty subject slots"));
        ok = false;
    }
    ok.then(|| AlRoute {
        streams,
        subjects: raw.subjects.clone(),
        min_grades: grades,
    })
}
