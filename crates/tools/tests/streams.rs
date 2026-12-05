//! Case G9 from docs/cases/eligibility.md: data/curated/course-streams.json.

use std::path::{Path, PathBuf};

use unipath_core::streams::Stream;
use unipath_tools::{COURSE_STREAMS, CURATED_CUTOFFS, CourseStreams, CuratedCutoffs, SOURCES};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo_root().join(path)).expect(path)
}

fn cutoffs() -> CuratedCutoffs {
    serde_json::from_str(&read(CURATED_CUTOFFS)).expect("curated cut-offs")
}

fn real() -> CourseStreams {
    serde_json::from_str(&read(COURSE_STREAMS)).expect("course-streams.json parses")
}

#[test]
fn g9_real_course_streams_cover_every_course() {
    let cs = real();
    let n = unipath_tools::validate_course_streams(&cs, &cutoffs(), &read(SOURCES))
        .expect("valid course-streams.json");
    assert_eq!(n, 125);
    let of = |name: &str| cs.streams_of(name).expect(name);
    use Stream::*;
    assert_eq!(of("ENGINEERING"), vec![PhysicalScience]);
    assert_eq!(
        of("INFORMATION COMMUNICATION TECHNOLOGY"),
        vec![EngineeringTechnology, BiosystemsTechnology]
    );
    assert_eq!(
        of("MANAGEMENT STUDIES (TV) - B [Any subject combination]"),
        Stream::ALL.to_vec()
    );
    assert_eq!(
        of("PHYSIOTHERAPY"),
        vec![BiologicalScience, PhysicalScience]
    );
    assert_eq!(of("ARTS (SAB) - B [Commerce Stream]"), vec![Commerce]);
}

fn tiny_cutoffs() -> CuratedCutoffs {
    let mut c = cutoffs();
    c.courses.truncate(1); // MEDICINE, University of Colombo
    c
}

fn streams_json(source_url: &str, source_id: &str, course: &str, ids: &str) -> String {
    format!(
        r#"{{"academic_year":"2025/2026","source_url":"{source_url}","checked_on":"2026-12-05",
            "source_ids":["{source_id}"],"note":"n",
            "streams":[{{"id":"arts","name":"Arts"}}],
            "courses":[{{"course":"{course}","streams":[{ids}],"handbook_pages":[22]}}]}}"#
    )
}

fn problems(json: &str) -> Vec<String> {
    let cs: CourseStreams = serde_json::from_str(json).expect("parses");
    unipath_tools::validate_course_streams(&cs, &tiny_cutoffs(), &read(SOURCES)).unwrap_err()
}

#[test]
fn g9_bad_course_streams_rejected() {
    let ok_url =
        "https://www.ugc.ac.lk/downloads/admissions/Handbook_2025_26/student_handbook_english.pdf";
    let id = "ugc-handbook-2025-2026";
    // A cut-off course with no stream entry, and a name that is not a cut-off course.
    let p = problems(&streams_json(
        ok_url,
        id,
        "MEDICIN",
        r#""biological_science""#,
    ));
    assert!(
        p.iter()
            .any(|e| e.contains("MEDICINE") && e.contains("no stream")),
        "{p:?}"
    );
    assert!(
        p.iter()
            .any(|e| e.contains("MEDICIN") && e.contains("not a course")),
        "{p:?}"
    );
    // Unknown stream id, and an empty list.
    let p = problems(&streams_json(ok_url, id, "MEDICINE", r#""science""#));
    assert!(p.iter().any(|e| e.contains("unknown stream")), "{p:?}");
    let p = problems(&streams_json(ok_url, id, "MEDICINE", ""));
    assert!(p.iter().any(|e| e.contains("no stream")), "{p:?}");
    // The source must be listed in sources.json with the same URL.
    let p = problems(&streams_json("", id, "MEDICINE", r#""biological_science""#));
    assert!(p.iter().any(|e| e.contains("source_url")), "{p:?}");
    let p = problems(&streams_json(
        ok_url,
        "nope",
        "MEDICINE",
        r#""biological_science""#,
    ));
    assert!(p.iter().any(|e| e.contains("sources.json")), "{p:?}");
}
