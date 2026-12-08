//! Case G14: past intakes (multi-year cut-offs) from the UGC cut-offs dataset.

use std::path::{Path, PathBuf};

use unipath_tools::history_data::{
    HISTORY, build_history, check_latest, to_history_json, validate_history, year_cells,
};
use unipath_tools::{CURATED_CUTOFFS, CuratedCutoffs, SOURCES};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).expect(path)
}

fn curated() -> CuratedCutoffs {
    serde_json::from_str(&read(CURATED_CUTOFFS)).expect("curated cut-offs")
}

fn two() -> Vec<String> {
    vec!["Colombo".to_string(), "Mannar".to_string()]
}

fn year(courses: &str) -> String {
    format!(
        r#"{{"academic_year":"2024/2025","exam_year":2024,"syllabus_type":"combined",
"exam_note":"G.C.E. (A/L) Examination 2024 (after re-scrutiny)","published_on":null,
"source_pdf":"x.pdf","source_sha256":"ab","nqc_meaning":"n","districts":["Colombo","Mannar"],
"courses":[{courses}]}}"#
    )
}

fn course(name: &str, cells: &str) -> String {
    format!(
        r#"{{"course_name":"{name}","course_name_raw":"{name}","university":"U","university_raw":"U",
"stream":null,"eligible_streams":[],"is_all_island_merit":false,"requires_aptitude_test":false,
"source_page":1,"cutoffs":{cells}}}"#
    )
}

#[test]
fn cells_become_ten_thousandths_and_nqc_stays_none() {
    let y = year(&course("A", r#"{"Colombo":1.2345,"Mannar":null}"#));

    let parsed = year_cells(&y, &two()).expect("valid year");
    let row = &parsed.cells[&("A".to_string(), "U".to_string())];
    assert_eq!(row, &vec![Some(12345), None], "NQC is never 0");
    let negative = year(&course("B", r#"{"Colombo":-0.5,"Mannar":0.0}"#));
    let parsed = year_cells(&negative, &two()).expect("valid year");
    assert_eq!(
        parsed.cells[&("B".to_string(), "U".to_string())],
        vec![Some(-5000), Some(0)]
    );
    assert!(parsed.exam_note.contains("after re-scrutiny"));
}

#[test]
fn malformed_years_are_rejected() {
    let missing_district = year(&course("A", r#"{"Colombo":1.2345}"#));
    assert!(year_cells(&missing_district, &two()).is_err());
    let five_decimals = year(&course("A", r#"{"Colombo":1.23456,"Mannar":null}"#));
    assert!(year_cells(&five_decimals, &two()).is_err());
    let twice = year(&format!(
        "{},{}",
        course("A", r#"{"Colombo":1.0,"Mannar":null}"#),
        course("A", r#"{"Colombo":1.0,"Mannar":null}"#)
    ));
    assert!(year_cells(&twice, &two()).is_err());
    let other_districts = vec!["Colombo".to_string(), "Jaffna".to_string()];
    let ok = year(&course("A", r#"{"Colombo":1.0,"Mannar":null}"#));
    assert!(year_cells(&ok, &other_districts).is_err());
}

#[test]
fn dataset_2025_26_equals_our_curated_cut_offs() {
    let curated = curated();
    let latest = year_cells(
        &read("data/raw/ugc-history/cutoffs-2025-2026.json"),
        &curated.districts,
    )
    .expect("2025/26");
    assert_eq!(check_latest(&latest, &curated), Ok(6500));
    let mut changed = curated.clone();
    changed.courses[0].minimum_z[0] = Some(1);
    let err = check_latest(&latest, &changed).expect_err("one cell differs");
    assert!(err.iter().any(|e| e.contains("MEDICINE")), "{err:?}");
}

#[test]
fn history_lists_past_intakes_newest_first_with_ugc_sources() {
    let curated = curated();
    let h = build_history(&root(), &read(SOURCES), &curated).expect("history builds");
    let labels: Vec<&str> = h.intakes.iter().map(|i| i.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "2024/25",
            "2023/24",
            "2022/23",
            "2021/22",
            "2020/21 New",
            "2019/20 New",
            "2019/20 Old",
            "2018/19",
            "2016/17"
        ]
    );
    for i in &h.intakes {
        assert!(
            i.source_url
                .starts_with("https://www.ugc.ac.lk/downloads/admissions/cutoff_"),
            "{}",
            i.source_url
        );
        assert_eq!(i.checked_on, "2026-12-08");
        assert_eq!(i.source_ids.len(), 2);
    }
    assert!(h.intakes[3].exam.contains("before re-scrutiny"));
    assert!(h.intakes[4].exam.contains("New Syllabus"));
    assert_eq!(h.districts, curated.districts);
    assert_eq!(h.courses.len(), 260, "one row per current course");
    let medicine = &h.courses["medicine-university-of-colombo"];
    assert_eq!(medicine[0].as_ref().map(|r| r[0]), Some(Some(23517)));
    // Not offered under this name in 2016/17: not listed, never a number.
    let not_listed_2016 = h.courses.values().filter(|r| r[8].is_none()).count();
    assert_eq!(not_listed_2016, 260 - 164);
}

#[test]
fn shipped_history_is_exactly_what_import_writes() {
    let curated = curated();
    let h = build_history(&root(), &read(SOURCES), &curated).expect("history builds");
    let json = to_history_json(&h);
    assert!(serde_json::from_str::<serde_json::Value>(&json).is_ok());
    let summary = validate_history(&root(), &read(SOURCES), &curated, &read(HISTORY))
        .expect("shipped file matches the rebuild");
    assert_eq!(summary.intakes, 9);
    assert_eq!(summary.latest_cells_checked, 6500);
}
