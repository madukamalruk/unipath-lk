//! Case G12 from docs/cases/eligibility.md: data/curated/programmes/.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use unipath_core::requirements::{AlResults, Grade};
use unipath_core::routes::{StepStatus, Student, Via, find_routes};
use unipath_core::streams::Stream;
use unipath_tools::programmes_data::{self, ProgrammeCatalog};
use unipath_tools::requirements_data;
use unipath_tools::{PROGRAMMES, REQUIREMENTS, SOURCES};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo_root().join(path)).expect(path)
}

fn subjects() -> Vec<String> {
    requirements_data::parse(&read(REQUIREMENTS))
        .expect("requirements")
        .subjects
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

fn validate(json: &str) -> Result<unipath_tools::ProgrammesSummary, Vec<String>> {
    unipath_tools::validate_programmes(json, &subjects(), &read(SOURCES))
}

fn real() -> ProgrammeCatalog {
    programmes_data::parse(&read(PROGRAMMES)).expect("programmes parse")
}

const SLIATE_URL: &str = "https://www.sliate.ac.lk/attachments/article/466/Guideline%20to%20apply%20for%20SLIATE%20programmes%202026%20(1).pdf";

fn programme(id: &str, extra: &str) -> String {
    format!(
        r#"{{"id":"{id}","provider":"SLIATE","provider_kind":"sliate","name":"HND {id}",
            "award":"Higher National Diploma","duration":"2½ years","mode":"Full time",
            "intake":"Academic year 2026","areas":["it"],
            "entry_text":"Passed the G.C.E. (A/L) examination in one sitting in any stream.",
            "also":["Ordinary pass for English and Mathematics at the G.C.E. (O/L)."],
            "source_id":"sliate-admission-2026","source_url":"{SLIATE_URL}","source_page":9,
            "checked_on":"2026-12-05"{extra}}}"#
    )
}

const ANY_THREE: &str = r#","entry":[{"streams":[],"subjects":[],"grades":["S","S","S"]}]"#;

fn link(from: &str, to: &str, extra: &str) -> String {
    format!(
        r#"{{"from":"{from}","to":"{to}","statement":"Stated.","conditions":[],
            "source_id":"sliate-admission-2026","source_url":"{SLIATE_URL}","source_page":17,
            "checked_on":"2026-12-05"{extra}}}"#
    )
}

fn file(programmes: &[String], progressions: &[String]) -> String {
    format!(
        r#"{{"note":"n","areas":[{{"id":"it","name":"Information technology"}}],
            "programmes":[{}],"progressions":[{}]}}"#,
        programmes.join(","),
        progressions.join(",")
    )
}

fn ok_pair() -> Vec<String> {
    vec![
        programme("a", ANY_THREE),
        programme("b", r#","entry_unencoded":"NVQ Level 5""#),
    ]
}

fn problems(json: &str) -> Vec<String> {
    validate(json).unwrap_err()
}

fn assert_problem(json: &str, want: &str) {
    let p = problems(json);
    assert!(p.iter().any(|e| e.contains(want)), "{want}: {p:?}");
}

#[test]
fn g12_minimal_file_is_valid() {
    let s = validate(&file(&ok_pair(), &[link("a", "b", "")])).expect("valid");
    assert_eq!((s.programmes, s.progressions), (2, 1));
    assert_eq!((s.encoded, s.unencoded), (1, 1));
}

#[test]
fn g12_records_without_source_or_date_are_rejected() {
    let no_url = programme("a", ANY_THREE).replace(&format!(r#""source_url":"{SLIATE_URL}","#), "");
    assert_problem(&file(&[no_url], &[]), "\"a\": missing source_url");
    let blank_url = programme("a", ANY_THREE).replace(SLIATE_URL, " ");
    assert_problem(&file(&[blank_url], &[]), "\"a\": missing source_url");
    let no_date =
        programme("a", ANY_THREE).replace(r#""checked_on":"2026-12-05""#, r#""checked_on":"""#);
    assert_problem(&file(&[no_date], &[]), "\"a\": missing checked_on");
    let bad_date = programme("a", ANY_THREE).replace("2026-12-05", "5 Dec 2026");
    assert_problem(&file(&[bad_date], &[]), "not YYYY-MM-DD");
    let no_id = programme("a", ANY_THREE).replace("sliate-admission-2026", "");
    assert_problem(&file(&[no_id], &[]), "\"a\": missing source_id");

    // The same for every progression.
    let no_url = link("a", "b", "").replace(&format!(r#""source_url":"{SLIATE_URL}","#), "");
    assert_problem(&file(&ok_pair(), &[no_url]), "a -> b: missing source_url");
    let no_date = link("a", "b", "").replace(r#""checked_on":"2026-12-05""#, r#""checked_on":"""#);
    assert_problem(&file(&ok_pair(), &[no_date]), "a -> b: missing checked_on");
    let no_statement = link("a", "b", "").replace("Stated.", "");
    assert_problem(
        &file(&ok_pair(), &[no_statement]),
        "a -> b: missing statement",
    );
}

#[test]
fn g12_bad_records_are_rejected() {
    let cases: Vec<(String, &str)> = vec![
        (
            file(
                &[programme(
                    "a",
                    &ANY_THREE.replace("\"streams\":[]", "\"streams\":[\"maths\"]"),
                )],
                &[],
            ),
            "unknown stream",
        ),
        (
            file(
                &[programme("a", &ANY_THREE.replace("\"S\"]", "\"D\"]"))],
                &[],
            ),
            "unknown grade",
        ),
        (
            file(&[programme("a", "")], &[]),
            "exactly one of entry or entry_unencoded",
        ),
        (
            file(
                &[programme(
                    "a",
                    &format!(r#"{ANY_THREE},"entry_unencoded":"x""#),
                )],
                &[],
            ),
            "exactly one of entry or entry_unencoded",
        ),
        (
            file(&[programme("a", r#","entry":[]"#)], &[]),
            "no A/L route",
        ),
        (
            file(
                &[programme("a", ANY_THREE).replace("[\"it\"]", "[\"law\"]")],
                &[],
            ),
            "unknown area",
        ),
        (
            file(
                &[programme("a", ANY_THREE).replace("\"sliate\"", "\"college\"")],
                &[],
            ),
            "unknown provider_kind",
        ),
        (
            file(
                &[programme("a", ANY_THREE).replace("https://", "http://")],
                &[],
            ),
            "https",
        ),
        (
            file(&[programme("a", ANY_THREE), programme("a", ANY_THREE)], &[]),
            "listed twice",
        ),
        (
            file(&ok_pair(), &[link("a", "zz", "")]),
            "unknown programme \"zz\"",
        ),
        (file(&ok_pair(), &[link("a", "a", "")]), "leads to itself"),
        (
            file(&ok_pair(), &[link("a", "b", ""), link("a", "b", "")]),
            "a -> b: listed twice",
        ),
    ];
    for (json, want) in cases {
        assert_problem(&json, want);
    }
}

#[test]
fn g12_subjects_and_sources_are_cross_checked() {
    let bad_subject =
        r#","entry":[{"streams":[],"subjects":[["accountancy"]],"grades":["S","S","S"]}]"#;
    assert_problem(
        &file(&[programme("a", bad_subject)], &[]),
        "unknown subject \"accountancy\"",
    );
    let unlisted = programme("a", ANY_THREE).replace("sliate-admission-2026", "nope");
    assert_problem(
        &file(&[unlisted], &[]),
        "source \"nope\" not in sources.json",
    );
    let moved = programme("a", ANY_THREE).replace(SLIATE_URL, "https://example.lk/x.pdf");
    assert_problem(&file(&[moved], &[]), "differs from sources.json");
    let moved = link("a", "b", "").replace(SLIATE_URL, "https://example.lk/x.pdf");
    assert_problem(&file(&ok_pair(), &[moved]), "a -> b: source_url differs");
}

#[test]
fn g12_real_file_has_25_sourced_programmes_and_progressions() {
    let s = validate(&read(PROGRAMMES)).expect("valid programmes file");
    assert!(s.programmes >= 25, "{s:?}");
    assert!(s.progressions >= 5, "{s:?}");
    let cat = real();
    let kinds: HashSet<&str> = cat.info.iter().map(|p| p.provider_kind.as_str()).collect();
    for k in ["sliate", "vocational", "ousl", "external", "private"] {
        assert!(kinds.contains(k), "no {k} programme");
    }
    for p in &cat.progression_info {
        assert!(p.source_url.starts_with("https://"), "{p:?}");
        assert_eq!(p.checked_on.len(), 10, "{p:?}");
    }
}

fn al(r: [(&str, Grade); 3]) -> AlResults {
    AlResults::new(r.map(|(s, g)| (s.to_string(), g))).expect("distinct")
}

/// Hand-checked against the sources: SLIATE guideline 2026 pages 9 and 15,
/// UoM BIT lateral entry, OUSL ACS and BSc pages.
#[test]
fn g12_real_routes_match_the_sources() {
    use Grade::*;
    let cat = real();
    let arts = al([("history", S), ("geography", S), ("sinhala", S)]);
    let student = Student {
        stream: Some(Stream::Arts),
        results: Some(&arts),
    };
    let id = |i: usize| cat.info[i].id.as_str();
    let it = find_routes(&cat.programmes, &cat.progressions, &student, "it");
    let first = |want: &str| {
        it.iter()
            .find(|r| r.steps.len() == 1 && id(r.steps[0].programme) == want)
            .unwrap_or_else(|| panic!("no route {want}"))
    };
    // HNDIT: any stream, page 9.
    assert_eq!(first("sliate-hndit").status(), StepStatus::Pass);
    let lateral = it
        .iter()
        .find(|r| {
            r.steps.len() == 2
                && id(r.steps[0].programme) == "sliate-hndit"
                && id(r.steps[1].programme) == "uom-bit"
        })
        .expect("HNDIT -> UoM BIT");
    assert!(matches!(lateral.steps[1].via, Via::Progression(_)));
    // UoVT entry is NVQ-based: not encoded, so unknown, never a pass or fail.
    assert!(matches!(
        first("uovt-btech-software").status(),
        StepStatus::Unknown(_)
    ));

    // Engineering HNDs need the Physical Science stream (page 15).
    let eng = find_routes(&cat.programmes, &cat.progressions, &student, "engineering");
    let civil = eng
        .iter()
        .find(|r| id(r.steps[0].programme) == "sliate-hnde-civil")
        .expect("civil");
    assert_eq!(civil.status(), StepStatus::Fail);
    let cmp = al([
        ("combined_mathematics", S),
        ("physics", S),
        ("chemistry", S),
    ]);
    let maths = Student {
        stream: Some(Stream::PhysicalScience),
        results: Some(&cmp),
    };
    let eng = find_routes(&cat.programmes, &cat.progressions, &maths, "engineering");
    assert!(eng.iter().any(|r| r.steps.len() == 1
        && id(r.steps[0].programme) == "sliate-hnde-civil"
        && r.status() == StepStatus::Pass));

    // OUSL: the Advanced Certificate in Science leads to the BSc.
    let sci = find_routes(&cat.programmes, &cat.progressions, &student, "science");
    assert!(sci.iter().any(|r| r.steps.len() == 2
        && id(r.steps[0].programme) == "ousl-acs"
        && id(r.steps[1].programme) == "ousl-bsc"));
    let bsc = sci
        .iter()
        .find(|r| r.steps.len() == 1 && id(r.steps[0].programme) == "ousl-bsc")
        .expect("direct BSc");
    assert_eq!(
        bsc.status(),
        StepStatus::Fail,
        "arts subjects are not science passes"
    );
}
