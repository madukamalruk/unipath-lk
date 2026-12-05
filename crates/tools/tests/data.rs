//! Cases G1–G6 from docs/cases/eligibility.md.

use std::path::{Path, PathBuf};

use unipath_tools::{
    CORRECTIONS, CuratedCutoffs, FileCheck, RAW_CUTOFFS, apply_corrections, import_dataset,
    sha256_hex, to_curated_json, validate_cutoffs, validate_sources,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn real_import() -> CuratedCutoffs {
    let raw = std::fs::read_to_string(repo_root().join(RAW_CUTOFFS)).expect("raw dataset");
    import_dataset(&raw, "https://example.test/ugc.pdf", "2026-12-05").expect("import")
}

fn tiny_raw(course_extra: &str, value: &str) -> String {
    let districts = unipath_core::eligibility::District::ALL
        .map(|d| format!("\"{}\": {value}", d.name()))
        .join(", ");
    format!(
        r#"{{"academicYear":"2025/2026","exam":"test","nullMeans":"NQC","courses":[
            {{"course":"A","university":"U","allIslandMerit":false,"aptitudeTest":false,
              "minimumZScore":{{{districts}}}}}{course_extra}]}}"#
    )
}

#[test]
fn g1_real_table_counts() {
    let s = validate_cutoffs(&real_import()).expect("valid");
    assert_eq!(s.courses, 260);
    assert_eq!(s.cells, 6_500);
    assert_eq!(s.nqc, 1_026);
    assert_eq!(s.all_island_merit, 23);
    assert_eq!(s.aptitude_test, 20);
}

#[test]
fn g1_known_cells() {
    let c = real_import();
    let med = &c.courses[0];
    assert_eq!(
        (med.course.as_str(), med.university.as_str()),
        ("MEDICINE", "University of Colombo")
    );
    assert_eq!(med.minimum_z[0], Some(22_721)); // Colombo
    assert_eq!(med.minimum_z[11], None); // Mannar: NQC
    assert_eq!(c.districts[5], "Nuwara Eliya");
}

#[test]
fn g2_duplicate_rejected() {
    let dup = format!(
        r#",{{"course":"A","university":"U","allIslandMerit":false,"aptitudeTest":false,"minimumZScore":{{{}}}}}"#,
        unipath_core::eligibility::District::ALL
            .map(|d| format!("\"{}\": 1.0", d.name()))
            .join(", ")
    );
    let err = import_dataset(&tiny_raw(&dup, "1.0"), "u", "2026-12-05").unwrap_err();
    assert!(err.iter().any(|p| p.contains("duplicate")), "{err:?}");
}

#[test]
fn g3_bad_values_rejected() {
    for bad in ["5.5", "1.23456", "\"1.0\""] {
        assert!(
            import_dataset(&tiny_raw("", bad), "u", "2026-12-05").is_err(),
            "{bad}"
        );
    }
    let wrong_district = tiny_raw("", "1.0").replace("\"Colombo\"", "\"Colombo 7\"");
    assert!(import_dataset(&wrong_district, "u", "2026-12-05").is_err());
}

#[test]
fn g4_inconsistent_all_island_rejected() {
    let mut c = real_import();
    let arts = c
        .courses
        .iter_mut()
        .find(|r| r.all_island_merit)
        .expect("an all-island row");
    arts.minimum_z[3] = Some(0);
    let err = validate_cutoffs(&c).unwrap_err();
    assert!(
        err.iter()
            .any(|p| p.contains("InconsistentAllIslandCutoff")),
        "{err:?}"
    );
}

#[test]
fn curated_json_round_trips() {
    let c = real_import();
    let back: CuratedCutoffs = serde_json::from_str(&to_curated_json(&c)).expect("parse");
    assert_eq!(back, c);
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("unipath-tools-test-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data/raw")).expect("temp dir");
    dir
}

fn source(file: &str, sha: &str, committed: bool, extra: &str) -> String {
    format!(
        r#"{{"sources":[{{"id":"s","source_url":"https://x.test","file":"{file}","committed":{committed},
            "sha256":"{sha}","checked_on":"2026-12-05","licence":"test"{extra}}}]}}"#
    )
}

#[test]
fn g5_web_pages_are_link_only() {
    let dir = temp_dir("g5web");
    let page = r#"{"sources":[{"id":"p","kind":"web_page","source_url":"https://x.lk/p",
        "checked_on":"2026-12-05","licence":"l"}]}"#;
    assert_eq!(
        validate_sources(&dir, page),
        Ok(vec![("p".to_string(), FileCheck::LinkOnly)])
    );
    // Without the kind, a missing file and hash are still problems.
    let no_kind = page.replace(r#""kind":"web_page","#, "");
    let err = validate_sources(&dir, &no_kind).unwrap_err();
    assert!(err.iter().any(|p| p.contains("missing file")), "{err:?}");
    // A web page still needs its URL and date.
    let no_date = page.replace(r#""checked_on":"2026-12-05","#, "");
    let err = validate_sources(&dir, &no_date).unwrap_err();
    assert!(
        err.iter().any(|p| p.contains("missing checked_on")),
        "{err:?}"
    );
    let bad_kind = page.replace("web_page", "tweet");
    assert!(validate_sources(&dir, &bad_kind).is_err());
}

#[test]
fn g5_missing_fields_and_cc_by_attribution() {
    let dir = temp_dir("g5");
    let no_date =
        r#"{"sources":[{"id":"s","source_url":"u","file":"f","sha256":"x","licence":"l"}]}"#;
    let err = validate_sources(&dir, no_date).unwrap_err();
    assert!(
        err.iter().any(|p| p.contains("missing checked_on")),
        "{err:?}"
    );

    let cc_by = source("data/raw/none.json", "x", false, "").replace("\"test\"", "\"CC BY 4.0\"");
    let err = validate_sources(&dir, &cc_by).unwrap_err();
    assert!(err.iter().any(|p| p.contains("attribution")), "{err:?}");

    let bad_date = source("data/raw/none.json", "x", false, "").replace("2026-12-05", "5/12/2026");
    assert!(validate_sources(&dir, &bad_date).is_err());
}

#[test]
fn g6_hash_checked() {
    let dir = temp_dir("g6");
    std::fs::write(dir.join("data/raw/a.json"), b"hello").expect("write");
    let good = sha256_hex(b"hello");
    assert_eq!(
        validate_sources(&dir, &source("data/raw/a.json", &good, true, "")),
        Ok(vec![("s".to_string(), FileCheck::Verified)])
    );
    let wrong = source("data/raw/a.json", &sha256_hex(b"other"), true, "");
    assert!(validate_sources(&dir, &wrong).is_err());
    // A committed file must exist; an uncommitted one may be absent.
    assert!(validate_sources(&dir, &source("data/raw/gone.json", &good, true, "")).is_err());
    assert_eq!(
        validate_sources(&dir, &source("data/raw/gone.pdf", &good, false, "")),
        Ok(vec![("s".to_string(), FileCheck::NotPresent)])
    );
}

#[test]
fn real_sources_file_is_valid() {
    let root = repo_root();
    let sources = std::fs::read_to_string(root.join("data/sources.json")).expect("sources");
    let checks = validate_sources(&root, &sources).expect("valid sources.json");
    assert!(checks.contains(&(
        "hirantha-cutoff-marks-2025-2026".to_string(),
        FileCheck::Verified
    )));
}

fn correction(course: &str, from: bool, to: bool, evidence: &str) -> String {
    format!(
        r#"{{"corrections":[{{"course":"{course}","university":"U","field":"aptitude_test",
            "from":{from},"to":{to},"evidence":"{evidence}"}}]}}"#
    )
}

fn tiny() -> CuratedCutoffs {
    import_dataset(&tiny_raw("", "1.0"), "u", "2026-12-05").expect("tiny import")
}

#[test]
fn g8_correction_applied() {
    let mut c = tiny();
    let n = apply_corrections(&mut c, &correction("A", false, true, "PDF p1 'A #'"));
    assert_eq!(n, Ok(1));
    assert!(c.courses[0].aptitude_test);
}

#[test]
fn g8_stale_or_unsupported_correction_rejected() {
    // `from` no longer matches the data: the upstream may have fixed it.
    let mut c = tiny();
    let err = apply_corrections(&mut c, &correction("A", true, false, "p1")).unwrap_err();
    assert!(err.iter().any(|p| p.contains("stale")), "{err:?}");
    // Unknown course.
    let err = apply_corrections(&mut tiny(), &correction("B", false, true, "p1")).unwrap_err();
    assert!(err.iter().any(|p| p.contains("not found")), "{err:?}");
    // Evidence is required.
    let err = apply_corrections(&mut tiny(), &correction("A", false, true, " ")).unwrap_err();
    assert!(err.iter().any(|p| p.contains("evidence")), "{err:?}");
    // A no-op correction is a mistake.
    let err = apply_corrections(&mut tiny(), &correction("A", false, false, "p1")).unwrap_err();
    assert!(err.iter().any(|p| p.contains("changes nothing")), "{err:?}");
    // Nothing is applied when any entry fails.
    let mut c = tiny();
    let both = correction("A", false, true, "p1").replace(
        "}]}",
        r#"},{"course":"B","university":"U","field":"aptitude_test","from":false,"to":true,"evidence":"p1"}]}"#,
    );
    assert!(apply_corrections(&mut c, &both).is_err());
    assert!(!c.courses[0].aptitude_test);
}

#[test]
fn g8_real_corrections_match_pdf_flags() {
    let mut c = real_import();
    let corrections =
        std::fs::read_to_string(repo_root().join(CORRECTIONS)).expect("corrections file");
    assert_eq!(apply_corrections(&mut c, &corrections), Ok(4));
    let s = validate_cutoffs(&c).expect("valid");
    // The UGC PDF marks 24 courses with "#".
    assert_eq!(s.aptitude_test, 24);
    assert_eq!(s.all_island_merit, 23);
}

#[test]
fn sha256_known_vector() {
    assert_eq!(
        sha256_hex(b"hello world"),
        "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"
    );
}
