//! Case G10 from docs/cases/eligibility.md: data/curated/requirements/.

use std::path::{Path, PathBuf};

use unipath_core::requirements::{AlResults, Grade, SubjectOutcome, UnknownReason, evaluate};
use unipath_tools::requirements_data::{self, RequirementsCatalog};
use unipath_tools::{COURSE_STREAMS, CourseStreams, REQUIREMENTS, SOURCES};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo_root().join(path)).expect(path)
}

fn streams() -> CourseStreams {
    serde_json::from_str(&read(COURSE_STREAMS)).expect("course-streams.json")
}

fn real() -> RequirementsCatalog {
    requirements_data::parse(&read(REQUIREMENTS)).expect("requirements parse")
}

fn al(r: [(&str, Grade); 3]) -> AlResults {
    AlResults::new(r.map(|(s, g)| (s.to_string(), g))).expect("distinct subjects")
}

fn outcome(cat: &RequirementsCatalog, course: &str, r: &AlResults) -> SubjectOutcome {
    evaluate(&cat.courses[course].requirement, Some(r))
}

#[test]
fn g10_real_requirements_cover_every_course() {
    let n = unipath_tools::validate_requirements(&read(REQUIREMENTS), &streams(), &read(SOURCES))
        .expect("valid requirements file");
    assert_eq!(n.courses, 125);
    assert!(n.encoded >= 90, "{n:?}");
    assert_eq!(n.courses, n.encoded + n.unencoded);
}

/// Hand-checked sample, one or more per stream, against the handbook pages.
#[test]
fn g10_sample_matches_the_handbook() {
    use Grade::*;
    let cat = real();
    let bcp = al([("biology", S), ("chemistry", C), ("physics", C)]);
    let cmp = al([
        ("combined_mathematics", A),
        ("physics", B),
        ("chemistry", S),
    ]);
    let commerce = al([("accounting", S), ("economics", S), ("business_studies", S)]);
    let arts = al([("history", A), ("geography", A), ("sinhala", A)]);

    // Biological Science, page 50: two C and one S.
    assert_eq!(outcome(&cat, "MEDICINE", &bcp), SubjectOutcome::Meets);
    let one_c = al([("biology", S), ("chemistry", C), ("physics", S)]);
    assert_eq!(
        outcome(&cat, "MEDICINE", &one_c),
        SubjectOutcome::DoesNotMeet
    );
    assert_eq!(cat.courses["MEDICINE"].requirement.pages(), [50]);
    // Pharmacy, page 58: Chemistry must be C.
    let chem_s = al([("biology", A), ("chemistry", S), ("physics", A)]);
    assert_eq!(
        outcome(&cat, "PHARMACY", &chem_s),
        SubjectOutcome::DoesNotMeet
    );
    assert_eq!(cat.courses["PHARMACY"].requirement.also().len(), 1);

    // Physical Science, page 68 and 70.
    assert_eq!(outcome(&cat, "ENGINEERING", &cmp), SubjectOutcome::Meets);
    assert_eq!(
        outcome(&cat, "ENGINEERING", &bcp),
        SubjectOutcome::DoesNotMeet
    );
    assert_eq!(
        outcome(&cat, "COMPUTER SCIENCE", &cmp),
        SubjectOutcome::Meets
    );
    assert_eq!(
        outcome(&cat, "PHYSICAL SCIENCE", &cmp),
        SubjectOutcome::Meets
    );

    // Commerce, page 43: the three core subjects, or two plus a listed third.
    assert_eq!(
        outcome(&cat, "MANAGEMENT", &commerce),
        SubjectOutcome::Meets
    );
    let two_plus = al([("accounting", S), ("economics", S), ("geography", S)]);
    assert_eq!(outcome(&cat, "COMMERCE", &two_plus), SubjectOutcome::Meets);
    let one_plus = al([("accounting", A), ("geography", A), ("history", A)]);
    assert_eq!(
        outcome(&cat, "COMMERCE", &one_plus),
        SubjectOutcome::DoesNotMeet
    );

    // Technology streams, pages 77 and 81.
    let et = al([
        ("engineering_technology", S),
        ("science_for_technology", S),
        ("ict", S),
    ]);
    assert_eq!(
        outcome(&cat, "ENGINEERING TECHNOLOGY (ET)", &et),
        SubjectOutcome::Meets
    );
    assert_eq!(
        outcome(&cat, "INFORMATION COMMUNICATION TECHNOLOGY", &et),
        SubjectOutcome::Meets
    );

    // Arts: basket rules are not encoded; any-three courses are.
    assert_eq!(
        outcome(&cat, "ARTS", &arts),
        SubjectOutcome::Unknown(UnknownReason::RuleNotEncoded)
    );
    assert_eq!(
        outcome(&cat, "PEACE & CONFLICT RESOLUTION", &arts),
        SubjectOutcome::Meets
    );
    let tesl = al([("english", S), ("history", S), ("other", S)]);
    assert_eq!(
        outcome(&cat, "TEACHING ENGLISH AS A SECOND LANGUAGE (TESL)", &tesl),
        SubjectOutcome::Meets
    );
    assert_eq!(
        outcome(&cat, "TEACHING ENGLISH AS A SECOND LANGUAGE (TESL)", &arts),
        SubjectOutcome::DoesNotMeet
    );

    // Subject names for the dropdown come from the file, with handbook spelling.
    assert!(
        cat.subjects
            .iter()
            .any(|(id, name)| id == "ict" && name == "Information & Communication Technology")
    );
}

fn minimal(courses: &str) -> String {
    format!(
        r#"{{"academic_year":"2025/2026",
            "source_url":"https://www.ugc.ac.lk/downloads/admissions/Handbook_2025_26/student_handbook_english.pdf",
            "checked_on":"2026-12-05","source_ids":["ugc-handbook-2025-2026"],"note":"n",
            "subjects":[{{"id":"biology","name":"Biology"}},{{"id":"chemistry","name":"Chemistry"}}],
            "lists":{{"bc":["biology","chemistry"]}},
            "templates":{{"t":[[["S","biology"],["S","chemistry"],["S","any"]]]}},
            "courses":[{courses}]}}"#
    )
}

fn parse_problems(courses: &str) -> Vec<String> {
    requirements_data::parse(&minimal(courses)).unwrap_err()
}

#[test]
fn g10_bad_requirements_rejected() {
    let ok = r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":"t"}"#;
    assert!(requirements_data::parse(&minimal(ok)).is_ok());
    let cases = [
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":[[["S","physics"],["S","any"],["S","any"]]]}"#,
            "unknown subject",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":[[["S","@nope"],["S","any"],["S","any"]]]}"#,
            "unknown list",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":"nope"}"#,
            "unknown template",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":[[["S","biology"],["S","any"]]]}"#,
            "three slots",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":[[["D","biology"],["S","any"],["S","any"]]]}"#,
            "grade",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":[[["S","any","biology"],["S","any"],["S","any"]]]}"#,
            "any",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[],"combos":"t"}"#,
            "page",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50]}"#,
            "exactly one of",
        ),
        (
            r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":"t","unencoded":"x"}"#,
            "exactly one of",
        ),
        (&format!("{ok},{ok}"), "twice"),
    ];
    for (course, want) in cases {
        let p = parse_problems(course);
        assert!(p.iter().any(|e| e.contains(want)), "{want}: {p:?}");
    }
}

#[test]
fn g10_requirements_must_match_the_stream_map_and_sources() {
    let ok = r#"{"course":"MEDICINE","section":"2.2.3.1","pages":[50],"combos":"t"}"#;
    let stray = r#"{"course":"MEDICIN","section":"2.2.3.1","pages":[50],"combos":"t"}"#;
    let p = unipath_tools::validate_requirements(
        &minimal(&format!("{ok},{stray}")),
        &streams(),
        &read(SOURCES),
    )
    .unwrap_err();
    assert!(
        p.iter()
            .any(|e| e.contains("MEDICIN\"") && e.contains("not in")),
        "{p:?}"
    );
    // Every stream-map course needs a record.
    assert!(
        p.iter()
            .any(|e| e.contains("ENGINEERING") && e.contains("no requirement")),
        "{p:?}"
    );
    let wrong_source = minimal(ok).replace("ugc-handbook-2025-2026", "nope");
    let p = unipath_tools::validate_requirements(&wrong_source, &streams(), &read(SOURCES))
        .unwrap_err();
    assert!(p.iter().any(|e| e.contains("sources.json")), "{p:?}");
}
