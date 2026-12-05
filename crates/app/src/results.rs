//! Groups eligibility results for the checker page.

use std::collections::HashMap;

use serde::Deserialize;
use unipath_core::eligibility::{CourseCutoffs, Cutoff, District, Label, Outcome, ZScore, check};
use unipath_core::streams::Stream;

// Shipped inside the WASM: one request, works offline, and the student's
// inputs never need to go anywhere. Both files are checked by
// `unipath-tools validate` before they reach here.
const CUTOFFS_JSON: &str = include_str!("../../../data/curated/cutoffs-2025-2026.json");
const STREAMS_JSON: &str = include_str!("../../../data/curated/course-streams.json");

/// Everything the checker needs, read from the curated data.
pub struct Catalog {
    pub courses: Vec<CourseCutoffs>,
    pub streams: HashMap<String, Vec<Stream>>,
    pub checked_on: String,
    pub source_url: String,
}

#[derive(Deserialize)]
struct CutoffsFile {
    source_url: String,
    checked_on: String,
    courses: Vec<CutoffRow>,
}

#[derive(Deserialize)]
struct CutoffRow {
    course: String,
    university: String,
    all_island_merit: bool,
    aptitude_test: bool,
    minimum_z: Vec<Option<i32>>,
}

#[derive(Deserialize)]
struct StreamsFile {
    courses: Vec<StreamRow>,
}

#[derive(Deserialize)]
struct StreamRow {
    course: String,
    streams: Vec<String>,
}

impl Catalog {
    pub fn embedded() -> Result<Catalog, String> {
        Self::parse(CUTOFFS_JSON, STREAMS_JSON)
    }

    fn parse(cutoffs_json: &str, streams_json: &str) -> Result<Catalog, String> {
        let file: CutoffsFile =
            serde_json::from_str(cutoffs_json).map_err(|e| format!("cut-offs: {e}"))?;
        let mut courses = Vec::with_capacity(file.courses.len());
        for row in file.courses {
            let mut cells = [Cutoff::Nqc; 25];
            if row.minimum_z.len() != cells.len() {
                return Err(format!("{}: expected 25 districts", row.course));
            }
            for (cell, value) in cells.iter_mut().zip(&row.minimum_z) {
                if let Some(v) = value {
                    let z = ZScore::from_ten_thousandths(*v)
                        .map_err(|e| format!("{}: {e:?}", row.course))?;
                    *cell = Cutoff::Minimum(z);
                }
            }
            let course = CourseCutoffs::new(
                row.course.clone(),
                row.university,
                row.all_island_merit,
                row.aptitude_test,
                cells,
            )
            .map_err(|e| format!("{}: {e:?}", row.course))?;
            courses.push(course);
        }
        let streams_file: StreamsFile =
            serde_json::from_str(streams_json).map_err(|e| format!("streams: {e}"))?;
        let mut streams = HashMap::new();
        for row in streams_file.courses {
            let ids: Option<Vec<Stream>> = row.streams.iter().map(|s| Stream::from_id(s)).collect();
            let ids = ids.ok_or_else(|| format!("{}: unknown stream", row.course))?;
            streams.insert(row.course, ids);
        }
        Ok(Catalog {
            courses,
            streams,
            checked_on: file.checked_on,
            source_url: file.source_url,
        })
    }
}

/// One line of the results ledger.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub course: String,
    pub university: String,
    pub cutoff: Cutoff,
    pub outcome: Outcome,
    pub all_island_merit: bool,
    pub aptitude_test: bool,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Groups {
    pub meets: Vec<Row>,
    pub conditional: Vec<Row>,
    pub below: Vec<Row>,
    pub nqc: Vec<Row>,
}

impl Groups {
    pub fn total(&self) -> usize {
        self.meets.len() + self.conditional.len() + self.below.len() + self.nqc.len()
    }
}

/// Results for one profile. `stream: None` shows every course.
/// A course missing from the stream map only appears under "all courses":
/// unknown is not the same as open to everyone.
pub fn grouped(catalog: &Catalog, stream: Option<Stream>, district: District, z: ZScore) -> Groups {
    let mut g = Groups::default();
    for c in &catalog.courses {
        if let Some(s) = stream {
            let open = catalog
                .streams
                .get(c.course())
                .is_some_and(|list| list.contains(&s));
            if !open {
                continue;
            }
        }
        let result = check(c, district, z);
        let row = Row {
            course: c.course().to_string(),
            university: c.university().to_string(),
            cutoff: c.cutoff(district),
            outcome: result.outcome,
            all_island_merit: c.all_island_merit(),
            aptitude_test: c.aptitude_test(),
        };
        match result.label() {
            Label::MeetsLastCutoff => g.meets.push(row),
            Label::ConditionalOnAptitudeTest => g.conditional.push(row),
            Label::BelowLastCutoff => g.below.push(row),
            Label::NoCutoffPublished => g.nqc.push(row),
        }
    }
    // Closest to the line first: those are the decisions that need care.
    let distance = |r: &Row| match r.outcome {
        Outcome::MeetsLastCutoff { margin } => margin,
        Outcome::BelowLastCutoff { gap } => gap,
        Outcome::NoCutoffPublished => 0,
    };
    for list in [&mut g.meets, &mut g.conditional, &mut g.below] {
        list.sort_by_key(|r| (distance(r), r.course.clone(), r.university.clone()));
    }
    g.nqc
        .sort_by(|a, b| (&a.course, &a.university).cmp(&(&b.course, &b.university)));
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use unipath_core::eligibility::{Cutoff, District, ZScore};
    use unipath_core::streams::Stream;

    fn z(s: &str) -> ZScore {
        ZScore::parse(s).unwrap()
    }

    fn course(name: &str, aptitude: bool, colombo: Option<&str>) -> CourseCutoffs {
        let c = colombo.map_or(Cutoff::Nqc, |v| Cutoff::Minimum(z(v)));
        let mut cells = [Cutoff::Minimum(z("0")); 25];
        cells[District::Colombo as usize] = c;
        CourseCutoffs::new(name, "U", false, aptitude, cells).unwrap()
    }

    fn catalog() -> Catalog {
        Catalog {
            courses: vec![
                course("PHYS FAR", false, Some("1.0000")),
                course("PHYS CLOSE", false, Some("1.4000")),
                course("PHYS TEST", true, Some("1.0000")),
                course("PHYS BELOW FAR", false, Some("2.0000")),
                course("PHYS BELOW NEAR", false, Some("1.6000")),
                course("PHYS NQC", false, None),
                course("ARTS ONLY", false, Some("0.5000")),
            ],
            streams: vec![
                ("PHYS FAR", vec![Stream::PhysicalScience]),
                ("PHYS CLOSE", vec![Stream::PhysicalScience]),
                ("PHYS TEST", vec![Stream::PhysicalScience, Stream::Arts]),
                ("PHYS BELOW FAR", vec![Stream::PhysicalScience]),
                ("PHYS BELOW NEAR", vec![Stream::PhysicalScience]),
                ("PHYS NQC", vec![Stream::PhysicalScience]),
                ("ARTS ONLY", vec![Stream::Arts]),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
            checked_on: "2026-12-05".into(),
            source_url: "u".into(),
        }
    }

    fn names(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|r| r.course.as_str()).collect()
    }

    #[test]
    fn r1_groups_by_label_closest_first() {
        let cat = catalog();
        let g = grouped(
            &cat,
            Some(Stream::PhysicalScience),
            District::Colombo,
            z("1.5"),
        );
        assert_eq!(names(&g.meets), ["PHYS CLOSE", "PHYS FAR"]);
        assert_eq!(names(&g.conditional), ["PHYS TEST"]);
        assert_eq!(names(&g.below), ["PHYS BELOW NEAR", "PHYS BELOW FAR"]);
        assert_eq!(names(&g.nqc), ["PHYS NQC"]);
        assert_eq!(g.total(), 6);
    }

    #[test]
    fn r2_stream_filter_and_all_streams() {
        let cat = catalog();
        let arts = grouped(&cat, Some(Stream::Arts), District::Colombo, z("1.5"));
        assert_eq!(names(&arts.meets), ["ARTS ONLY"]);
        assert_eq!(names(&arts.conditional), ["PHYS TEST"]);
        assert_eq!(arts.total(), 2);
        let all = grouped(&cat, None, District::Colombo, z("1.5"));
        assert_eq!(all.total(), 7);
    }

    #[test]
    fn r3_course_missing_from_stream_map_is_kept_out_of_stream_view_only() {
        let mut cat = catalog();
        cat.streams.remove("ARTS ONLY");
        let arts = grouped(&cat, Some(Stream::Arts), District::Colombo, z("1.5"));
        assert_eq!(arts.total(), 1);
        assert_eq!(grouped(&cat, None, District::Colombo, z("1.5")).total(), 7);
    }

    #[test]
    fn r4_embedded_data_loads() {
        let cat = Catalog::embedded().expect("embedded data parses");
        assert_eq!(cat.courses.len(), 260);
        assert_eq!(cat.streams.len(), 125);
        assert!(
            cat.courses
                .iter()
                .all(|c| cat.streams.contains_key(c.course()))
        );
    }
}
