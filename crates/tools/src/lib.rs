//! Build-time data work: import the raw cut-off dataset into curated JSON and
//! validate curated data and `data/sources.json`. Behaviour: cases G1–G6 in
//! `docs/cases/eligibility.md`.

use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unipath_core::eligibility::{CourseCutoffs, Cutoff, District, ZScore};

pub const RAW_CUTOFFS: &str = "data/raw/hirantha-cutoff-marks-2025-2026.json";
pub const CURATED_CUTOFFS: &str = "data/curated/cutoffs-2025-2026.json";
pub const SOURCES: &str = "data/sources.json";
/// Fixes to the community dataset, each backed by the official PDF.
pub const CORRECTIONS: &str = "data/corrections/cutoffs-2025-2026.json";

const UGC_SOURCE_ID: &str = "ugc-cutoffs-2025-2026";
const DATASET_SOURCE_ID: &str = "hirantha-cutoff-marks-2025-2026";

/// The curated cut-off table the app ships. Cells are ten-thousandths;
/// `None` is NQC. `minimum_z` follows `districts` order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuratedCutoffs {
    pub academic_year: String,
    pub exam: String,
    pub nqc_meaning: String,
    pub source_url: String,
    pub checked_on: String,
    pub source_ids: Vec<String>,
    pub districts: Vec<String>,
    pub courses: Vec<CuratedCourse>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CuratedCourse {
    pub course: String,
    pub university: String,
    pub all_island_merit: bool,
    pub aptitude_test: bool,
    pub minimum_z: Vec<Option<i32>>,
}

/// Counts reported by [`validate_cutoffs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CutoffSummary {
    pub courses: usize,
    pub cells: usize,
    pub nqc: usize,
    pub all_island_merit: usize,
    pub aptitude_test: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawDataset {
    academic_year: String,
    exam: String,
    null_means: String,
    courses: Vec<RawCourse>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawCourse {
    course: String,
    university: String,
    all_island_merit: bool,
    aptitude_test: bool,
    // Kept as raw JSON values so the original text of each number is checked,
    // not a float that might round.
    minimum_z_score: serde_json::Map<String, serde_json::Value>,
}

/// Converts the community dataset into [`CuratedCutoffs`], rejecting
/// anything that does not pass [`validate_cutoffs`].
pub fn import_dataset(
    raw_json: &str,
    ugc_source_url: &str,
    checked_on: &str,
) -> Result<CuratedCutoffs, Vec<String>> {
    let raw: RawDataset =
        serde_json::from_str(raw_json).map_err(|e| vec![format!("raw dataset: {e}")])?;
    let mut problems = Vec::new();
    let mut courses = Vec::with_capacity(raw.courses.len());
    for c in raw.courses {
        let unknown: Vec<&String> = c
            .minimum_z_score
            .keys()
            .filter(|k| k.parse::<District>().is_err())
            .collect();
        if c.minimum_z_score.len() != 25 || !unknown.is_empty() {
            problems.push(format!(
                "{} ({}): expected the 25 UGC districts, found {} keys, unknown {unknown:?}",
                c.course,
                c.university,
                c.minimum_z_score.len()
            ));
            continue;
        }
        let mut minimum_z = Vec::with_capacity(25);
        for district in District::ALL.map(District::name) {
            let value = &c.minimum_z_score[district];
            match value {
                serde_json::Value::Null => minimum_z.push(None),
                serde_json::Value::Number(n) => match ZScore::parse(&n.to_string()) {
                    Ok(z) => minimum_z.push(Some(z.ten_thousandths())),
                    Err(e) => problems.push(format!(
                        "{} ({}), {district}: {n} is not a valid Z-score ({e:?})",
                        c.course, c.university
                    )),
                },
                other => problems.push(format!(
                    "{} ({}), {district}: expected a number or null, found {other}",
                    c.course, c.university
                )),
            }
        }
        courses.push(CuratedCourse {
            course: c.course,
            university: c.university,
            all_island_merit: c.all_island_merit,
            aptitude_test: c.aptitude_test,
            minimum_z,
        });
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let curated = CuratedCutoffs {
        academic_year: raw.academic_year,
        exam: raw.exam,
        nqc_meaning: raw.null_means,
        source_url: ugc_source_url.to_string(),
        checked_on: checked_on.to_string(),
        source_ids: vec![UGC_SOURCE_ID.to_string(), DATASET_SOURCE_ID.to_string()],
        districts: District::ALL.iter().map(|d| d.name().to_string()).collect(),
        courses,
    };
    validate_cutoffs(&curated)?;
    Ok(curated)
}

/// Checks the curated table and converts it into core types.
pub fn load_cutoffs(curated: &CuratedCutoffs) -> Result<Vec<CourseCutoffs>, Vec<String>> {
    let mut problems = Vec::new();
    let expected: Vec<&str> = District::ALL.iter().map(|d| d.name()).collect();
    if curated
        .districts
        .iter()
        .map(String::as_str)
        .ne(expected.iter().copied())
    {
        problems.push(format!("districts must be {expected:?}"));
    }
    if curated.source_url.trim().is_empty() || !is_iso_date(&curated.checked_on) {
        problems.push("source_url and checked_on (YYYY-MM-DD) are required".to_string());
    }
    let mut seen = HashSet::new();
    let mut loaded = Vec::with_capacity(curated.courses.len());
    for c in &curated.courses {
        let name = format!("{} ({})", c.course, c.university);
        if !seen.insert((c.course.as_str(), c.university.as_str())) {
            problems.push(format!("{name}: duplicate course and university"));
        }
        let Ok(cells) = <[Option<i32>; 25]>::try_from(c.minimum_z.clone()) else {
            problems.push(format!(
                "{name}: expected 25 cells, found {}",
                c.minimum_z.len()
            ));
            continue;
        };
        let mut cutoffs = [Cutoff::Nqc; 25];
        let mut row_ok = true;
        for (i, cell) in cells.into_iter().enumerate() {
            if let Some(v) = cell {
                match ZScore::from_ten_thousandths(v) {
                    Ok(z) => cutoffs[i] = Cutoff::Minimum(z),
                    Err(_) => {
                        problems.push(format!("{name}, {}: {v} is outside -5..5", expected[i]));
                        row_ok = false;
                    }
                }
            }
        }
        if !row_ok {
            continue;
        }
        match CourseCutoffs::new(
            c.course.clone(),
            c.university.clone(),
            c.all_island_merit,
            c.aptitude_test,
            cutoffs,
        ) {
            Ok(course) => loaded.push(course),
            Err(e) => problems.push(format!("{name}: {e:?}")),
        }
    }
    if problems.is_empty() {
        Ok(loaded)
    } else {
        Err(problems)
    }
}

/// Validates the curated table and counts its cells.
pub fn validate_cutoffs(curated: &CuratedCutoffs) -> Result<CutoffSummary, Vec<String>> {
    load_cutoffs(curated)?;
    let cells = curated.courses.iter().map(|c| c.minimum_z.len()).sum();
    let nqc = curated
        .courses
        .iter()
        .flat_map(|c| &c.minimum_z)
        .filter(|v| v.is_none())
        .count();
    Ok(CutoffSummary {
        courses: curated.courses.len(),
        cells,
        nqc,
        all_island_merit: curated
            .courses
            .iter()
            .filter(|c| c.all_island_merit)
            .count(),
        aptitude_test: curated.courses.iter().filter(|c| c.aptitude_test).count(),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CorrectionsFile {
    corrections: Vec<Correction>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Correction {
    course: String,
    university: String,
    field: CorrectedField,
    from: bool,
    to: bool,
    evidence: String,
}

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "snake_case")]
enum CorrectedField {
    AptitudeTest,
    AllIslandMerit,
}

/// Applies `data/corrections/*.json` to an imported table. All or nothing:
/// if any entry is unknown, stale (`from` no longer matches) or lacks
/// evidence, nothing changes. Returns how many corrections were applied.
pub fn apply_corrections(
    curated: &mut CuratedCutoffs,
    corrections_json: &str,
) -> Result<usize, Vec<String>> {
    let file: CorrectionsFile =
        serde_json::from_str(corrections_json).map_err(|e| vec![format!("corrections: {e}")])?;
    let mut problems = Vec::new();
    let mut changes = Vec::with_capacity(file.corrections.len());
    for c in &file.corrections {
        let name = format!("{} ({}) {:?}", c.course, c.university, c.field);
        if c.evidence.trim().is_empty() {
            problems.push(format!("{name}: evidence is required"));
        }
        if c.from == c.to {
            problems.push(format!("{name}: correction changes nothing"));
        }
        let Some(index) = curated
            .courses
            .iter()
            .position(|r| r.course == c.course && r.university == c.university)
        else {
            problems.push(format!("{name}: course not found"));
            continue;
        };
        let row = &curated.courses[index];
        let current = match c.field {
            CorrectedField::AptitudeTest => row.aptitude_test,
            CorrectedField::AllIslandMerit => row.all_island_merit,
        };
        if current != c.from {
            problems.push(format!(
                "{name}: stale, data says {current} but the correction expects {}",
                c.from
            ));
        }
        changes.push((index, c.field, c.to));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    for &(index, field, to) in &changes {
        let row = &mut curated.courses[index];
        match field {
            CorrectedField::AptitudeTest => row.aptitude_test = to,
            CorrectedField::AllIslandMerit => row.all_island_merit = to,
        }
    }
    Ok(changes.len())
}

/// Writes one course per line so diffs stay readable.
pub fn to_curated_json(curated: &CuratedCutoffs) -> String {
    let mut out = String::from("{\n");
    out += &format!("  \"academic_year\": {},\n", field(&curated.academic_year));
    out += &format!("  \"exam\": {},\n", field(&curated.exam));
    out += &format!("  \"nqc_meaning\": {},\n", field(&curated.nqc_meaning));
    out += &format!("  \"source_url\": {},\n", field(&curated.source_url));
    out += &format!("  \"checked_on\": {},\n", field(&curated.checked_on));
    out += &format!("  \"source_ids\": {},\n", field(&curated.source_ids));
    out += &format!("  \"districts\": {},\n", field(&curated.districts));
    out += "  \"courses\": [\n";
    let rows: Vec<String> = curated
        .courses
        .iter()
        .map(|c| format!("    {}", field(c)))
        .collect();
    out += &rows.join(",\n");
    out += "\n  ]\n}\n";
    out
}

fn field<T: Serialize + ?Sized>(value: &T) -> String {
    // Strings, vectors and derived structs with string keys always serialize.
    serde_json::to_string(value).unwrap_or_default()
}

#[derive(Deserialize)]
struct SourcesFile {
    sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    id: Option<String>,
    source_url: Option<String>,
    file: Option<String>,
    committed: Option<bool>,
    bytes: Option<u64>,
    sha256: Option<String>,
    checked_on: Option<String>,
    licence: Option<String>,
    attribution: Option<String>,
}

/// Result of checking one source's file on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileCheck {
    Verified,
    /// Not committed and not downloaded; fine, but not verified.
    NotPresent,
}

/// Validates `data/sources.json` and the raw files it lists, relative to `root`.
pub fn validate_sources(
    root: &Path,
    sources_json: &str,
) -> Result<Vec<(String, FileCheck)>, Vec<String>> {
    let file: SourcesFile =
        serde_json::from_str(sources_json).map_err(|e| vec![format!("sources.json: {e}")])?;
    let mut problems = Vec::new();
    let mut checks = Vec::new();
    for (i, s) in file.sources.iter().enumerate() {
        let id = s.id.clone().unwrap_or_else(|| format!("source #{}", i + 1));
        let required = [
            ("id", &s.id),
            ("source_url", &s.source_url),
            ("file", &s.file),
            ("sha256", &s.sha256),
            ("checked_on", &s.checked_on),
            ("licence", &s.licence),
        ];
        for (name, value) in required {
            if value.as_deref().is_none_or(|v| v.trim().is_empty()) {
                problems.push(format!("{id}: missing {name}"));
            }
        }
        if let Some(date) = &s.checked_on
            && !is_iso_date(date)
        {
            problems.push(format!("{id}: checked_on {date:?} is not YYYY-MM-DD"));
        }
        if s.licence.as_deref().is_some_and(|l| l.contains("CC BY"))
            && s.attribution.as_deref().is_none_or(|a| a.trim().is_empty())
        {
            problems.push(format!("{id}: CC BY sources need an attribution"));
        }
        let (Some(path), Some(expected)) = (&s.file, &s.sha256) else {
            continue;
        };
        let full = root.join(path);
        match std::fs::read(&full) {
            Ok(bytes) => {
                let actual = sha256_hex(&bytes);
                if !actual.eq_ignore_ascii_case(expected) {
                    problems.push(format!("{id}: {path} sha256 {actual} != {expected}"));
                } else if s.bytes.is_some_and(|b| b != bytes.len() as u64) {
                    problems.push(format!("{id}: {path} size differs from sources.json"));
                } else {
                    checks.push((id, FileCheck::Verified));
                }
            }
            Err(_) if s.committed == Some(false) => checks.push((id, FileCheck::NotPresent)),
            Err(e) => problems.push(format!("{id}: cannot read {path}: {e}")),
        }
    }
    if problems.is_empty() {
        Ok(checks)
    } else {
        Err(problems)
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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

/// The UGC source URL recorded in `sources.json`, for the curated header.
pub fn ugc_source_url(sources_json: &str) -> Result<String, String> {
    let file: SourcesFile = serde_json::from_str(sources_json).map_err(|e| e.to_string())?;
    file.sources
        .into_iter()
        .find(|s| s.id.as_deref() == Some(UGC_SOURCE_ID))
        .and_then(|s| s.source_url)
        .ok_or_else(|| format!("{UGC_SOURCE_ID} not found in sources.json"))
}
