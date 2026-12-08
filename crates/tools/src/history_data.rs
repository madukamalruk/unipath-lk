//! Past intakes (2016/17 to 2024/25) for the static course pages, from the
//! Sri Lanka UGC cut-offs dataset. Only exact UGC course name + university
//! matches are kept: a renamed or new course reads "not listed", never a
//! guessed history.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use unipath_core::text::course_slug;

use crate::{CuratedCutoffs, sha256_hex};

/// The shipped history file.
pub const HISTORY: &str = "data/curated/history/cutoffs-history.json";

/// Dataset commit the raw files in `data/raw/ugc-history/` come from.
pub const DATASET_COMMIT: &str = "578ee9d008129163714862b3f319cf50465b5a78";

const CHECKED_ON: &str = "2026-12-08";

const VERIFICATION: &str = "Extracted from the official UGC PDF, spot-checked (20 cells per intake, docs/history-spot-check.md); not checked cell by cell.";

/// Past intakes, newest first: file stem and the column label.
const PAST: [(&str, &str); 9] = [
    ("2024-2025", "2024/25"),
    ("2023-2024", "2023/24"),
    ("2022-2023", "2022/23"),
    ("2021-2022", "2021/22"),
    ("2020-2021-new", "2020/21 New"),
    ("2019-2020-new", "2019/20 New"),
    ("2019-2020-old", "2019/20 Old"),
    ("2018-2019", "2018/19"),
    ("2016-2017", "2016/17"),
];

/// The dataset's copy of the intake we already ship, checked against ours.
const LATEST: &str = "2025-2026";

fn raw_file(stem: &str) -> String {
    format!("data/raw/ugc-history/cutoffs-{stem}.json")
}

/// One dataset year, cells in our district order. Key: (course, university).
#[derive(Debug, Clone, PartialEq)]
pub struct DatasetYear {
    pub academic_year: String,
    pub syllabus_type: String,
    pub exam_note: String,
    pub published_on: Option<String>,
    pub source_sha256: String,
    pub cells: BTreeMap<(String, String), Vec<Option<i32>>>,
}

#[derive(Deserialize)]
struct RawYear {
    academic_year: String,
    syllabus_type: String,
    exam_note: String,
    published_on: Option<String>,
    source_sha256: String,
    districts: Vec<String>,
    courses: Vec<RawCourse>,
}

#[derive(Deserialize)]
struct RawCourse {
    course_name: String,
    university: String,
    cutoffs: BTreeMap<String, Option<f64>>,
}

/// A Z-score printed to 4 decimals, as integer ten-thousandths.
fn ten_thousandths(z: f64) -> Option<i32> {
    let scaled = z * 10_000.0;
    let rounded = scaled.round();
    ((scaled - rounded).abs() < 1e-6 && rounded.abs() < 1e6).then_some(rounded as i32)
}

/// Parses one `data/by_year` file. `null` (NQC) stays `None`.
pub fn year_cells(json: &str, districts: &[String]) -> Result<DatasetYear, Vec<String>> {
    let raw: RawYear = serde_json::from_str(json).map_err(|e| vec![e.to_string()])?;
    let tag = format!("{} {}", raw.academic_year, raw.syllabus_type);
    let mut errors = Vec::new();
    if raw.districts != districts {
        errors.push(format!("{tag}: districts differ from ours"));
    }
    let mut cells = BTreeMap::new();
    for c in &raw.courses {
        let key = (c.course_name.clone(), c.university.clone());
        let mut row = Vec::with_capacity(districts.len());
        for d in districts {
            match c.cutoffs.get(d) {
                None => errors.push(format!("{tag}: {} / {}: no {d} cell", key.0, key.1)),
                Some(None) => row.push(None),
                Some(Some(z)) => match ten_thousandths(*z) {
                    Some(v) => row.push(Some(v)),
                    None => errors.push(format!(
                        "{tag}: {} / {}, {d}: {z} is not a 4-decimal Z-score",
                        key.0, key.1
                    )),
                },
            }
        }
        if c.cutoffs.len() != districts.len() {
            errors.push(format!("{tag}: {} / {}: extra districts", key.0, key.1));
        }
        if cells.insert(key.clone(), row).is_some() {
            errors.push(format!("{tag}: {} / {} listed twice", key.0, key.1));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(DatasetYear {
        academic_year: raw.academic_year,
        syllabus_type: raw.syllabus_type,
        exam_note: raw.exam_note,
        published_on: raw.published_on,
        source_sha256: raw.source_sha256,
        cells,
    })
}

/// The dataset's latest year must equal our curated cut-offs, cell for cell.
/// Returns the number of cells compared.
pub fn check_latest(latest: &DatasetYear, curated: &CuratedCutoffs) -> Result<usize, Vec<String>> {
    let mut errors = Vec::new();
    let mut cells = 0;
    for c in &curated.courses {
        let key = (c.course.clone(), c.university.clone());
        let Some(row) = latest.cells.get(&key) else {
            errors.push(format!(
                "{} / {}: not in the dataset",
                c.course, c.university
            ));
            continue;
        };
        for (i, (ours, theirs)) in c.minimum_z.iter().zip(row).enumerate() {
            cells += 1;
            if ours != theirs {
                errors.push(format!(
                    "{} / {}, {}: ours {ours:?}, dataset {theirs:?}",
                    c.course, c.university, curated.districts[i]
                ));
            }
        }
    }
    if latest.cells.len() != curated.courses.len() {
        errors.push(format!(
            "dataset 2025/26 has {} courses, ours {}",
            latest.cells.len(),
            curated.courses.len()
        ));
    }
    if errors.is_empty() {
        Ok(cells)
    } else {
        Err(errors)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryIntake {
    pub id: String,
    /// Column heading, e.g. "2020/21 New".
    pub label: String,
    pub academic_year: String,
    pub syllabus: String,
    /// As the UGC printed it, e.g. "... (before re-scrutiny)".
    pub exam: String,
    pub published_on: Option<String>,
    pub source_url: String,
    pub checked_on: String,
    pub source_ids: Vec<String>,
}

/// `courses[slug][intake]` is `None` when the course is not listed in that
/// intake under the same name; otherwise one cell per district (`None` = NQC).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CutoffHistory {
    pub dataset_commit: String,
    pub nqc_meaning: String,
    pub verification: String,
    pub districts: Vec<String>,
    pub intakes: Vec<HistoryIntake>,
    pub courses: BTreeMap<String, Vec<Option<Vec<Option<i32>>>>>,
}

fn sources_by_id(sources_json: &str) -> Result<BTreeMap<String, serde_json::Value>, Vec<String>> {
    let v: serde_json::Value =
        serde_json::from_str(sources_json).map_err(|e| vec![format!("sources.json: {e}")])?;
    Ok(v["sources"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some((s["id"].as_str()?.to_string(), s.clone())))
        .collect())
}

fn read(root: &Path, path: &str) -> Result<String, Vec<String>> {
    std::fs::read_to_string(root.join(path)).map_err(|e| vec![format!("cannot read {path}: {e}")])
}

/// Reads the raw dataset years and builds the shipped history. Each raw file
/// must match its hash in `sources.json`, and each year's PDF hash must match
/// the UGC source it names.
pub fn build_history(
    root: &Path,
    sources_json: &str,
    curated: &CuratedCutoffs,
) -> Result<CutoffHistory, Vec<String>> {
    let sources = sources_by_id(sources_json)?;
    let mut errors = Vec::new();
    let mut intakes = Vec::new();
    let mut years = Vec::new();
    for (stem, label) in PAST.iter().chain([&(LATEST, "")]) {
        let dataset_id = format!("ugc-history-dataset-{stem}");
        let ugc_id = format!("ugc-cutoffs-{stem}");
        let (Some(ds), Some(ugc)) = (sources.get(&dataset_id), sources.get(&ugc_id)) else {
            errors.push(format!("sources.json needs {dataset_id} and {ugc_id}"));
            continue;
        };
        let path = raw_file(stem);
        let text = read(root, &path)?;
        if ds["sha256"].as_str() != Some(sha256_hex(text.as_bytes()).as_str()) {
            errors.push(format!("{path}: sha256 differs from {dataset_id}"));
        }
        if ds["authority"].as_str() != Some(ugc_id.as_str()) {
            errors.push(format!("{dataset_id}: authority must be {ugc_id}"));
        }
        let year = match year_cells(&text, &curated.districts) {
            Ok(y) => y,
            Err(e) => {
                errors.extend(e);
                continue;
            }
        };
        if ugc["sha256"].as_str() != Some(year.source_sha256.as_str()) {
            errors.push(format!("{path}: source PDF hash differs from {ugc_id}"));
        }
        let source_url = ugc["source_url"].as_str().unwrap_or_default().to_string();
        if !source_url.starts_with("https://") {
            errors.push(format!("{ugc_id}: no https source_url"));
        }
        if *stem == LATEST {
            if let Err(e) = check_latest(&year, curated) {
                errors.extend(e);
            }
            continue;
        }
        intakes.push(HistoryIntake {
            id: ugc_id.clone(),
            label: label.to_string(),
            academic_year: year.academic_year.clone(),
            syllabus: year.syllabus_type.clone(),
            exam: year.exam_note.clone(),
            published_on: year.published_on.clone(),
            source_url,
            checked_on: CHECKED_ON.to_string(),
            source_ids: vec![ugc_id, dataset_id],
        });
        years.push(year);
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let courses = curated
        .courses
        .iter()
        .map(|c| {
            let key = (c.course.clone(), c.university.clone());
            let rows = years.iter().map(|y| y.cells.get(&key).cloned()).collect();
            (course_slug(&c.course, &c.university), rows)
        })
        .collect();
    Ok(CutoffHistory {
        dataset_commit: DATASET_COMMIT.to_string(),
        nqc_meaning: curated.nqc_meaning.clone(),
        verification: VERIFICATION.to_string(),
        districts: curated.districts.clone(),
        intakes,
        courses,
    })
}

fn field<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// One line per intake and per course, so a data change reads as a small diff.
pub fn to_history_json(h: &CutoffHistory) -> String {
    let mut out = String::from("{\n");
    out += &format!("  \"dataset_commit\": {},\n", field(&h.dataset_commit));
    out += &format!("  \"nqc_meaning\": {},\n", field(&h.nqc_meaning));
    out += &format!("  \"verification\": {},\n", field(&h.verification));
    out += &format!("  \"districts\": {},\n", field(&h.districts));
    out += "  \"intakes\": [\n";
    let rows: Vec<String> = h
        .intakes
        .iter()
        .map(|i| format!("    {}", field(i)))
        .collect();
    out += &rows.join(",\n");
    out += "\n  ],\n  \"courses\": {\n";
    let rows: Vec<String> = h
        .courses
        .iter()
        .map(|(slug, r)| format!("    {}: {}", field(slug), field(r)))
        .collect();
    out += &rows.join(",\n");
    out += "\n  }\n}\n";
    out
}

/// Counts reported by [`validate_history`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistorySummary {
    pub intakes: usize,
    pub courses: usize,
    pub listed: usize,
    pub latest_cells_checked: usize,
}

/// The shipped file must be exactly the rebuild from the raw files.
pub fn validate_history(
    root: &Path,
    sources_json: &str,
    curated: &CuratedCutoffs,
    shipped_json: &str,
) -> Result<HistorySummary, Vec<String>> {
    let rebuilt = build_history(root, sources_json, curated)?;
    let shipped: CutoffHistory =
        serde_json::from_str(shipped_json).map_err(|e| vec![format!("{HISTORY}: {e}")])?;
    if shipped != rebuilt {
        return Err(vec![format!(
            "{HISTORY} differs from the raw dataset files; run `import-history`"
        )]);
    }
    Ok(HistorySummary {
        intakes: shipped.intakes.len(),
        courses: shipped.courses.len(),
        listed: shipped.courses.values().flatten().flatten().count(),
        latest_cells_checked: curated.courses.len() * curated.districts.len(),
    })
}
