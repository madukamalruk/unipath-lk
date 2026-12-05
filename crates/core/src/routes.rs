//! Alternative routes: programmes outside the state-university intake, the
//! progressions their providers state, and route search towards a goal area.
//!
//! A route is a chain of up to [`MAX_STEPS`] programmes. The first step is
//! entered with A/L results; each later step is entered by completing the
//! step before it, and only where a source states that progression. Every
//! step carries its own pass / fail / unknown status.

use crate::requirements::{AlResults, Grade};
use crate::streams::Stream;

/// Longest route searched, in programmes.
pub const MAX_STEPS: usize = 4;

/// One A/L way into a programme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlRoute {
    /// Accepted streams; empty means any stream.
    pub streams: Vec<Stream>,
    /// Required subjects. Each inner list is one subject slot, filled by any
    /// one of its ids; slots take different subjects.
    pub subjects: Vec<Vec<String>>,
    /// Lowest grades accepted for the three subjects, matched best first.
    pub min_grades: [Grade; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// Meeting any one route is enough.
    Al(Vec<AlRoute>),
    /// A rule this data does not encode (NVQ, O/L-only, mixed criteria).
    Unencoded { summary: String },
}

/// What the student told us. Missing parts make results unknown, never fail.
#[derive(Debug, Clone, Copy, Default)]
pub struct Student<'a> {
    pub stream: Option<Stream>,
    pub results: Option<&'a AlResults>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownWhy {
    RuleNotEncoded,
    StreamNotGiven,
    SubjectsNotGiven,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepStatus {
    Pass,
    Fail,
    Unknown(UnknownWhy),
}

impl StepStatus {
    /// Sort rank: pass, then unknown, then fail.
    fn rank(self) -> u8 {
        match self {
            StepStatus::Pass => 0,
            StepStatus::Unknown(_) => 1,
            StepStatus::Fail => 2,
        }
    }

    /// Both must hold: any fail fails, else any unknown is unknown.
    fn and(self, other: StepStatus) -> StepStatus {
        if self.rank() >= other.rank() {
            self
        } else {
            other
        }
    }

    /// Either may hold: any pass passes, else any unknown is unknown.
    fn or(self, other: StepStatus) -> StepStatus {
        if self.rank() <= other.rank() {
            self
        } else {
            other
        }
    }
}

/// Checks a programme's written A/L entry rule. O/L conditions, tests and
/// interviews are not checked here; the data lists them as text.
pub fn check_entry(entry: &Entry, student: &Student) -> StepStatus {
    match entry {
        Entry::Unencoded { .. } => StepStatus::Unknown(UnknownWhy::RuleNotEncoded),
        Entry::Al(routes) => routes
            .iter()
            .map(|r| check_route(r, student))
            .reduce(StepStatus::or)
            .unwrap_or(StepStatus::Unknown(UnknownWhy::RuleNotEncoded)),
    }
}

fn check_route(route: &AlRoute, student: &Student) -> StepStatus {
    let stream = if route.streams.is_empty() {
        StepStatus::Pass
    } else {
        match student.stream {
            None => StepStatus::Unknown(UnknownWhy::StreamNotGiven),
            Some(s) if route.streams.contains(&s) => StepStatus::Pass,
            Some(_) => StepStatus::Fail,
        }
    };
    let subjects = match student.results {
        None => StepStatus::Unknown(UnknownWhy::SubjectsNotGiven),
        Some(r) if grades_meet(r, &route.min_grades) && slots_filled(r, &route.subjects) => {
            StepStatus::Pass
        }
        Some(_) => StepStatus::Fail,
    };
    stream.and(subjects)
}

fn grades_meet(results: &AlResults, min: &[Grade; 3]) -> bool {
    let mut have: Vec<Grade> = results.subjects().iter().map(|(_, g)| *g).collect();
    let mut want = min.to_vec();
    // Grade order is best first, so sorting pairs best with best.
    have.sort_by_key(|g| *g as u8);
    want.sort_by_key(|g| *g as u8);
    have.iter().zip(&want).all(|(h, w)| h.at_least(*w))
}

/// True when each slot can take a different passed subject.
fn slots_filled(results: &AlResults, slots: &[Vec<String>]) -> bool {
    let passed: Vec<&str> = results
        .subjects()
        .iter()
        .filter(|(_, g)| g.at_least(Grade::S))
        .map(|(s, _)| s.as_str())
        .collect();
    fn fill(slots: &[Vec<String>], passed: &[&str], used: &mut [bool]) -> bool {
        let Some((first, rest)) = slots.split_first() else {
            return true;
        };
        for (i, s) in passed.iter().enumerate() {
            if !used[i] && first.iter().any(|id| id == s) {
                used[i] = true;
                if fill(rest, passed, used) {
                    return true;
                }
                used[i] = false;
            }
        }
        false
    }
    let mut used = vec![false; passed.len()];
    fill(slots, &passed, &mut used)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Programme {
    pub id: String,
    /// Goal areas this programme leads to, such as `"it"`.
    pub areas: Vec<String>,
    pub entry: Entry,
}

/// A source states that completing `from` gives entry to `to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progression {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// Entered with A/L results.
    Direct,
    /// Entered by completing the step before; index into the progressions.
    Progression(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Index into the programmes.
    pub programme: usize,
    pub via: Via,
    pub status: StepStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub steps: Vec<Step>,
}

impl Route {
    /// The weakest step decides the route.
    pub fn status(&self) -> StepStatus {
        self.steps
            .iter()
            .map(|s| s.status)
            .fold(StepStatus::Pass, StepStatus::and)
    }
}

/// Every route of 1 to [`MAX_STEPS`] programmes that ends in `goal_area`,
/// with no programme twice. Passing routes first, then unknown, then
/// failing; shorter routes first within each.
pub fn find_routes(
    programmes: &[Programme],
    progressions: &[Progression],
    student: &Student,
    goal_area: &str,
) -> Vec<Route> {
    let index = |id: &str| programmes.iter().position(|p| p.id == id);
    // Edges as programme indexes; progressions naming unknown ids are skipped.
    let edges: Vec<(usize, usize, usize)> = progressions
        .iter()
        .enumerate()
        .filter_map(|(k, p)| Some((index(&p.from)?, index(&p.to)?, k)))
        .collect();
    let mut routes = Vec::new();
    for (start, p) in programmes.iter().enumerate() {
        let first = Step {
            programme: start,
            via: Via::Direct,
            status: check_entry(&p.entry, student),
        };
        let mut path = vec![first];
        extend(programmes, &edges, goal_area, &mut path, &mut routes);
    }
    routes.sort_by(|a, b| {
        (a.status().rank(), a.steps.len())
            .cmp(&(b.status().rank(), b.steps.len()))
            .then_with(|| {
                let ids = |r: &Route| -> Vec<String> {
                    r.steps
                        .iter()
                        .map(|s| programmes[s.programme].id.clone())
                        .collect()
                };
                ids(a).cmp(&ids(b))
            })
    });
    routes
}

fn extend(
    programmes: &[Programme],
    edges: &[(usize, usize, usize)],
    goal_area: &str,
    path: &mut Vec<Step>,
    routes: &mut Vec<Route>,
) {
    let Some(last) = path.last().copied() else {
        return;
    };
    if programmes[last.programme]
        .areas
        .iter()
        .any(|a| a == goal_area)
    {
        routes.push(Route {
            steps: path.clone(),
        });
    }
    if path.len() == MAX_STEPS {
        return;
    }
    for &(from, to, k) in edges {
        // Cycle protection: a programme appears at most once per route.
        if from != last.programme || path.iter().any(|s| s.programme == to) {
            continue;
        }
        path.push(Step {
            programme: to,
            via: Via::Progression(k),
            // The source states completing the previous step gives entry.
            status: StepStatus::Pass,
        });
        extend(programmes, edges, goal_area, path, routes);
        path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Grade::*;

    fn al(r: [(&str, Grade); 3]) -> AlResults {
        AlResults::new(r.map(|(s, g)| (s.to_string(), g))).expect("distinct")
    }

    fn route(streams: &[Stream], subjects: &[&[&str]], min: [Grade; 3]) -> AlRoute {
        AlRoute {
            streams: streams.to_vec(),
            subjects: subjects
                .iter()
                .map(|slot| slot.iter().map(|s| s.to_string()).collect())
                .collect(),
            min_grades: min,
        }
    }

    fn any_three() -> Entry {
        Entry::Al(vec![route(&[], &[], [S, S, S])])
    }

    fn student(stream: Option<Stream>, results: Option<&AlResults>) -> Student<'_> {
        Student { stream, results }
    }

    #[test]
    fn r1_three_passes_any_stream() {
        let ok = al([("history", S), ("geography", S), ("sinhala", S)]);
        let one_f = al([("history", A), ("geography", A), ("sinhala", F)]);
        assert_eq!(
            check_entry(&any_three(), &student(None, Some(&ok))),
            StepStatus::Pass
        );
        assert_eq!(
            check_entry(&any_three(), &student(None, Some(&one_f))),
            StepStatus::Fail
        );
        assert_eq!(
            check_entry(&any_three(), &student(Some(Stream::Arts), None)),
            StepStatus::Unknown(UnknownWhy::SubjectsNotGiven)
        );
    }

    #[test]
    fn r2_stream_must_match_and_missing_stream_is_unknown() {
        let e = Entry::Al(vec![route(
            &[Stream::Commerce],
            &[&["accounting"]],
            [S, S, S],
        )]);
        let com = al([("accounting", S), ("economics", S), ("business_studies", S)]);
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Commerce), Some(&com))),
            StepStatus::Pass
        );
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Arts), Some(&com))),
            StepStatus::Fail
        );
        assert_eq!(
            check_entry(&e, &student(None, Some(&com))),
            StepStatus::Unknown(UnknownWhy::StreamNotGiven)
        );
        // A known fail wins over an unknown part.
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Arts), None)),
            StepStatus::Fail
        );
        let no_acc = al([("economics", A), ("business_studies", A), ("geography", A)]);
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Commerce), Some(&no_acc))),
            StepStatus::Fail
        );
    }

    #[test]
    fn r3_subject_slots_take_different_subjects() {
        // One of group A and two of group B, as in a quantity surveying rule.
        let a: &[&str] = &["combined_mathematics", "higher_mathematics"];
        let b: &[&str] = &["accounting", "economics", "physics", "chemistry", "ict"];
        let e = Entry::Al(vec![route(&[], &[a, b, b], [S, S, S])]);
        let ok = al([
            ("combined_mathematics", S),
            ("physics", S),
            ("chemistry", S),
        ]);
        let one_b = al([("combined_mathematics", A), ("physics", A), ("biology", A)]);
        let no_a = al([("accounting", A), ("economics", A), ("ict", A)]);
        assert_eq!(check_entry(&e, &student(None, Some(&ok))), StepStatus::Pass);
        assert_eq!(
            check_entry(&e, &student(None, Some(&one_b))),
            StepStatus::Fail
        );
        assert_eq!(
            check_entry(&e, &student(None, Some(&no_a))),
            StepStatus::Fail
        );
        // A failed subject cannot fill a slot.
        let failed = al([
            ("combined_mathematics", F),
            ("physics", A),
            ("chemistry", A),
        ]);
        assert_eq!(
            check_entry(&e, &student(None, Some(&failed))),
            StepStatus::Fail
        );
    }

    #[test]
    fn r4_minimum_grades_match_best_first() {
        let e = Entry::Al(vec![route(&[], &[], [C, C, S])]);
        let pass = al([
            ("physics", S),
            ("chemistry", C),
            ("combined_mathematics", C),
        ]);
        let better = al([
            ("physics", A),
            ("chemistry", B),
            ("combined_mathematics", S),
        ]);
        let short = al([
            ("physics", C),
            ("chemistry", S),
            ("combined_mathematics", S),
        ]);
        assert_eq!(
            check_entry(&e, &student(None, Some(&pass))),
            StepStatus::Pass
        );
        assert_eq!(
            check_entry(&e, &student(None, Some(&better))),
            StepStatus::Pass
        );
        assert_eq!(
            check_entry(&e, &student(None, Some(&short))),
            StepStatus::Fail
        );
    }

    #[test]
    fn r5_unencoded_is_unknown_even_with_results() {
        let e = Entry::Unencoded {
            summary: "NVQ Level 5".into(),
        };
        let r = al([("history", A), ("geography", A), ("sinhala", A)]);
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Arts), Some(&r))),
            StepStatus::Unknown(UnknownWhy::RuleNotEncoded)
        );
    }

    #[test]
    fn r6_any_route_is_enough() {
        let e = Entry::Al(vec![
            route(&[Stream::PhysicalScience], &[], [S, S, S]),
            route(&[], &[&["ict"]], [S, S, S]),
        ]);
        let ict = al([("ict", S), ("economics", S), ("accounting", S)]);
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Commerce), Some(&ict))),
            StepStatus::Pass
        );
        let none = al([("history", S), ("economics", S), ("accounting", S)]);
        assert_eq!(
            check_entry(&e, &student(Some(Stream::Commerce), Some(&none))),
            StepStatus::Fail
        );
        // One route fails, the other cannot be decided: unknown.
        assert_eq!(
            check_entry(&e, &student(None, Some(&none))),
            StepStatus::Unknown(UnknownWhy::StreamNotGiven)
        );
    }

    fn prog(id: &str, areas: &[&str], entry: Entry) -> Programme {
        Programme {
            id: id.into(),
            areas: areas.iter().map(|a| a.to_string()).collect(),
            entry,
        }
    }

    fn link(from: &str, to: &str) -> Progression {
        Progression {
            from: from.into(),
            to: to.into(),
        }
    }

    fn ids(programmes: &[Programme], r: &Route) -> Vec<String> {
        r.steps
            .iter()
            .map(|s| programmes[s.programme].id.clone())
            .collect()
    }

    fn nvq() -> Entry {
        Entry::Unencoded {
            summary: "NVQ".into(),
        }
    }

    #[test]
    fn r7_routes_follow_stated_progressions_with_status_per_step() {
        let ps = vec![
            prog("hnd", &["it"], any_three()),
            prog("bit", &["it"], nvq()),
            prog("msc", &["research"], nvq()),
            prog("arts", &["arts"], any_three()),
        ];
        let links = vec![link("hnd", "bit"), link("bit", "msc")];
        let r = al([("history", S), ("geography", S), ("sinhala", S)]);
        let routes = find_routes(&ps, &links, &student(None, Some(&r)), "it");
        let found: Vec<Vec<String>> = routes.iter().map(|x| ids(&ps, x)).collect();
        // Passing routes first: entering the BIT through the HND passes,
        // direct entry to the BIT is not encoded.
        assert_eq!(found, [vec!["hnd"], vec!["hnd", "bit"], vec!["bit"]]);
        let chain = &routes[1];
        assert_eq!(chain.steps[0].status, StepStatus::Pass);
        assert_eq!(chain.steps[0].via, Via::Direct);
        assert_eq!(chain.steps[1].via, Via::Progression(0));
        // Entered by completing the HND, as the source states.
        assert_eq!(chain.steps[1].status, StepStatus::Pass);
        assert_eq!(chain.status(), StepStatus::Pass);
        assert_eq!(
            routes[2].status(),
            StepStatus::Unknown(UnknownWhy::RuleNotEncoded)
        );
        // No goal, no routes; nothing turns into a pass by default.
        assert!(find_routes(&ps, &links, &student(None, Some(&r)), "law").is_empty());
    }

    #[test]
    fn r8_cycles_do_not_repeat_programmes() {
        let ps = vec![
            prog("a", &[], any_three()),
            prog("b", &[], any_three()),
            prog("c", &["goal"], nvq()),
        ];
        let links = vec![
            link("a", "b"),
            link("b", "a"),
            link("b", "c"),
            link("c", "a"),
        ];
        let routes = find_routes(&ps, &links, &Student::default(), "goal");
        let found: Vec<Vec<String>> = routes.iter().map(|x| ids(&ps, x)).collect();
        assert_eq!(found, [vec!["c"], vec!["b", "c"], vec!["a", "b", "c"]]);
        for r in &routes {
            let mut seen = ids(&ps, r);
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), r.steps.len(), "repeated programme");
        }
    }

    #[test]
    fn r9_routes_stop_at_four_steps() {
        let names = ["p1", "p2", "p3", "p4", "p5"];
        let ps: Vec<Programme> = names
            .iter()
            .map(|n| prog(n, if *n == "p5" { &["goal"] } else { &[] }, nvq()))
            .collect();
        let links: Vec<Progression> = names.windows(2).map(|w| link(w[0], w[1])).collect();
        let routes = find_routes(&ps, &links, &Student::default(), "goal");
        assert!(routes.iter().all(|r| r.steps.len() <= MAX_STEPS));
        let found: Vec<Vec<String>> = routes.iter().map(|x| ids(&ps, x)).collect();
        // p1..p5 would be five steps, so it is not listed.
        assert!(!found.contains(&vec![
            "p1".into(),
            "p2".into(),
            "p3".into(),
            "p4".into(),
            "p5".into()
        ]));
        assert!(found.contains(&vec!["p2".into(), "p3".into(), "p4".into(), "p5".into()]));
        assert_eq!(found.len(), 4);
    }

    #[test]
    fn r10_passing_routes_first_then_unknown_then_failing() {
        let commerce_only = Entry::Al(vec![route(&[Stream::Commerce], &[], [S, S, S])]);
        let ps = vec![
            prog("fails", &["biz"], commerce_only),
            prog("unknown", &["biz"], nvq()),
            prog("long", &[], any_three()),
            prog("passes", &["biz"], any_three()),
        ];
        let links = vec![link("long", "unknown")];
        let r = al([("history", S), ("geography", S), ("sinhala", S)]);
        let routes = find_routes(&ps, &links, &student(Some(Stream::Arts), Some(&r)), "biz");
        let found: Vec<Vec<String>> = routes.iter().map(|x| ids(&ps, x)).collect();
        // "long" passes and its stated progression enters "unknown", so that
        // two-step route passes even though direct entry to "unknown" does not.
        assert_eq!(
            found,
            [
                vec!["passes"],
                vec!["long", "unknown"],
                vec!["unknown"],
                vec!["fails"]
            ]
        );
        assert_eq!(routes[1].status(), StepStatus::Pass);
        assert_eq!(
            routes[2].status(),
            StepStatus::Unknown(UnknownWhy::RuleNotEncoded)
        );
        assert_eq!(routes[3].status(), StepStatus::Fail);
    }
}
