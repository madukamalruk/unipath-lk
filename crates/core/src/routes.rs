//! Alternative routes: programmes outside the state-university intake, the
//! progressions their providers state, and route search towards a goal area.
//!
//! A route is a chain of up to [`MAX_STEPS`] programmes. The first step is
//! entered with A/L results; each later step is entered by completing the
//! step before it, and only where a source states that progression. Every
//! step carries its own pass / fail / unknown status.

use crate::eligibility::District;
use crate::places::province;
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

/// How a programme is taught, as its source states it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StudyMode {
    FullTime,
    PartTime,
    Distance,
    Blended,
}

impl StudyMode {
    pub const ALL: [StudyMode; 4] = [
        StudyMode::FullTime,
        StudyMode::PartTime,
        StudyMode::Distance,
        StudyMode::Blended,
    ];

    pub fn id(self) -> &'static str {
        match self {
            StudyMode::FullTime => "full_time",
            StudyMode::PartTime => "part_time",
            StudyMode::Distance => "distance",
            StudyMode::Blended => "blended",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            StudyMode::FullTime => "Full time",
            StudyMode::PartTime => "Part time",
            StudyMode::Distance => "Distance",
            StudyMode::Blended => "Blended",
        }
    }

    pub fn from_id(id: &str) -> Option<StudyMode> {
        StudyMode::ALL.into_iter().find(|m| m.id() == id)
    }
}

/// How far from home the student will go to study.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reach {
    /// Only in the home district.
    District,
    /// Anywhere in the home province.
    Province,
    /// Anywhere in Sri Lanka, moving if needed.
    Anywhere,
}

impl Reach {
    pub const ALL: [Reach; 3] = [Reach::District, Reach::Province, Reach::Anywhere];

    pub fn id(self) -> &'static str {
        match self {
            Reach::District => "district",
            Reach::Province => "province",
            Reach::Anywhere => "anywhere",
        }
    }

    pub fn from_id(id: &str) -> Option<Reach> {
        Reach::ALL.into_iter().find(|r| r.id() == id)
    }
}

/// Lowest O/L grades a source states for direct entry; `None` = no stated
/// condition this data can check.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OlRule {
    pub maths: Option<Grade>,
    pub english: Option<Grade>,
}

/// The student's O/L grades, each optional. `Grade::F` stands for W.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OlResults {
    pub maths: Option<Grade>,
    pub english: Option<Grade>,
}

/// What the student told us. Missing parts make results unknown, never fail.
/// Empty `modes` or no `reach` means no preference, so that check is skipped.
#[derive(Debug, Clone, Copy, Default)]
pub struct Student<'a> {
    pub stream: Option<Stream>,
    pub results: Option<&'a AlResults>,
    pub ol: OlResults,
    pub modes: &'a [StudyMode],
    pub home: Option<District>,
    pub reach: Option<Reach>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownWhy {
    RuleNotEncoded,
    StreamNotGiven,
    SubjectsNotGiven,
    OlNotGiven,
    HomeNotGiven,
    ModeNotStated,
    PlaceNotStated,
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

/// Checks a stated O/L condition. `None` when the programme states none.
pub fn check_ol(rule: &OlRule, student: &Student) -> Option<StepStatus> {
    let one = |min: Option<Grade>, have: Option<Grade>| {
        min.map(|min| match have {
            None => StepStatus::Unknown(UnknownWhy::OlNotGiven),
            Some(g) if g.at_least(min) => StepStatus::Pass,
            Some(_) => StepStatus::Fail,
        })
    };
    [
        one(rule.maths, student.ol.maths),
        one(rule.english, student.ol.english),
    ]
    .into_iter()
    .flatten()
    .reduce(StepStatus::and)
}

/// Checks the student's accepted study modes. `None` when they gave none.
pub fn check_mode(modes: &[StudyMode], student: &Student) -> Option<StepStatus> {
    if student.modes.is_empty() {
        return None;
    }
    Some(if modes.is_empty() {
        StepStatus::Unknown(UnknownWhy::ModeNotStated)
    } else if modes.iter().any(|m| student.modes.contains(m)) {
        StepStatus::Pass
    } else {
        StepStatus::Fail
    })
}

/// Checks where the programme is taught against how far the student will
/// go. `None` when they gave no range.
pub fn check_place(p: &Programme, student: &Student) -> Option<StepStatus> {
    let reach = student.reach?;
    let distance_only = !p.modes.is_empty() && p.modes.iter().all(|m| *m == StudyMode::Distance);
    if reach == Reach::Anywhere || distance_only {
        return Some(StepStatus::Pass);
    }
    let Some(home) = student.home else {
        return Some(StepStatus::Unknown(UnknownWhy::HomeNotGiven));
    };
    if p.districts.is_empty() {
        return Some(StepStatus::Unknown(UnknownWhy::PlaceNotStated));
    }
    let near = |d: &District| match reach {
        Reach::District => *d == home,
        Reach::Province => province(*d) == province(home),
        Reach::Anywhere => true,
    };
    Some(if p.districts.iter().any(near) {
        StepStatus::Pass
    } else {
        StepStatus::Fail
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Programme {
    pub id: String,
    /// Goal areas this programme leads to, such as `"it"`.
    pub areas: Vec<String>,
    pub entry: Entry,
    /// O/L condition for direct entry, where the source states one.
    pub ol: OlRule,
    /// Study modes the source states; empty = not stated.
    pub modes: Vec<StudyMode>,
    /// Districts where the source says it is taught; empty = not stated.
    pub districts: Vec<District>,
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

/// Each check on one step. `None` = not applied to this step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checks {
    /// A/L entry rule, or the stated progression (always met).
    pub entry: StepStatus,
    pub ol: Option<StepStatus>,
    pub mode: Option<StepStatus>,
    pub place: Option<StepStatus>,
}

impl Checks {
    /// Every applied check must hold.
    pub fn status(&self) -> StepStatus {
        [self.ol, self.mode, self.place]
            .into_iter()
            .flatten()
            .fold(self.entry, StepStatus::and)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Index into the programmes.
    pub programme: usize,
    pub via: Via,
    /// All checks together; see `checks` for each one.
    pub status: StepStatus,
    pub checks: Checks,
}

/// A profile field whose absence leaves routes unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    Stream,
    Subjects,
    Ol,
    Home,
}

/// For each missing field, how many unknown routes it could settle, most
/// first. Failing routes are not counted: more answers cannot open them.
pub fn missing_inputs(routes: &[Route]) -> Vec<(Missing, usize)> {
    let all = [
        Missing::Stream,
        Missing::Subjects,
        Missing::Ol,
        Missing::Home,
    ];
    let why = |m: Missing| match m {
        Missing::Stream => UnknownWhy::StreamNotGiven,
        Missing::Subjects => UnknownWhy::SubjectsNotGiven,
        Missing::Ol => UnknownWhy::OlNotGiven,
        Missing::Home => UnknownWhy::HomeNotGiven,
    };
    let unknown = |c: Option<StepStatus>, w: UnknownWhy| c == Some(StepStatus::Unknown(w));
    let mut out: Vec<(Missing, usize)> = all
        .into_iter()
        .map(|m| {
            let w = why(m);
            let n = routes
                .iter()
                .filter(|r| matches!(r.status(), StepStatus::Unknown(_)))
                .filter(|r| {
                    r.steps.iter().any(|s| {
                        let c = s.checks;
                        unknown(Some(c.entry), w)
                            || unknown(c.ol, w)
                            || unknown(c.mode, w)
                            || unknown(c.place, w)
                    })
                })
                .count();
            (m, n)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    // Stable sort keeps the field order for equal counts.
    out.sort_by_key(|a| std::cmp::Reverse(a.1));
    out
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

/// A route's status for a different student, by the same checks
/// [`find_routes`] applies to each step.
pub fn recheck(programmes: &[Programme], route: &Route, student: &Student) -> StepStatus {
    route
        .steps
        .iter()
        .map(|s| step_checks(&programmes[s.programme], s.via, student).status())
        .fold(StepStatus::Pass, StepStatus::and)
}

/// A direct step meets the programme's own entry and O/L rules. A later step
/// is entered by completing the one before, as its source states, so the
/// direct-entry O/L condition is not applied; mode and place always are.
fn step_checks(p: &Programme, via: Via, student: &Student) -> Checks {
    let (entry, ol) = match via {
        Via::Direct => (check_entry(&p.entry, student), check_ol(&p.ol, student)),
        Via::Progression(_) => (StepStatus::Pass, None),
    };
    Checks {
        entry,
        ol,
        mode: check_mode(&p.modes, student),
        place: check_place(p, student),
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
        let checks = step_checks(p, Via::Direct, student);
        let first = Step {
            programme: start,
            via: Via::Direct,
            status: checks.status(),
            checks,
        };
        let mut path = vec![first];
        extend(
            programmes,
            &edges,
            student,
            goal_area,
            &mut path,
            &mut routes,
        );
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
    student: &Student,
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
        let checks = step_checks(&programmes[to], Via::Progression(k), student);
        path.push(Step {
            programme: to,
            via: Via::Progression(k),
            status: checks.status(),
            checks,
        });
        extend(programmes, edges, student, goal_area, path, routes);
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
        Student {
            stream,
            results,
            ..Student::default()
        }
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
            ol: OlRule::default(),
            modes: Vec::new(),
            districts: Vec::new(),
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

    fn ol(maths: Option<Grade>, english: Option<Grade>) -> OlResults {
        OlResults { maths, english }
    }

    #[test]
    fn r11_ol_conditions_pass_fail_or_unknown() {
        let ordinary = OlRule {
            maths: Some(S),
            english: Some(S),
        };
        let with = |o: OlResults| Student {
            ol: o,
            ..Student::default()
        };
        let check = |rule: &OlRule, o| check_ol(rule, &with(o));
        assert_eq!(
            check(&ordinary, ol(Some(C), Some(S))),
            Some(StepStatus::Pass)
        );
        // W is stored as F.
        assert_eq!(
            check(&ordinary, ol(Some(C), Some(F))),
            Some(StepStatus::Fail)
        );
        assert_eq!(
            check(&ordinary, ol(Some(C), None)),
            Some(StepStatus::Unknown(UnknownWhy::OlNotGiven))
        );
        // A known fail wins over a missing grade.
        assert_eq!(check(&ordinary, ol(Some(F), None)), Some(StepStatus::Fail));
        let credit = OlRule {
            maths: Some(C),
            english: None,
        };
        assert_eq!(check(&credit, ol(Some(S), None)), Some(StepStatus::Fail));
        assert_eq!(check(&credit, ol(Some(B), None)), Some(StepStatus::Pass));
        // No stated condition: the check is not applied.
        assert_eq!(check(&OlRule::default(), ol(None, None)), None);
    }

    #[test]
    fn r12_study_mode_only_when_the_student_chose() {
        use StudyMode::*;
        let picks = |modes: &'static [StudyMode]| Student {
            modes,
            ..Student::default()
        };
        assert_eq!(check_mode(&[FullTime], &picks(&[])), None);
        assert_eq!(
            check_mode(&[FullTime], &picks(&[Distance])),
            Some(StepStatus::Fail)
        );
        assert_eq!(
            check_mode(&[FullTime], &picks(&[FullTime, Distance])),
            Some(StepStatus::Pass)
        );
        assert_eq!(
            check_mode(&[], &picks(&[Distance])),
            Some(StepStatus::Unknown(UnknownWhy::ModeNotStated))
        );
    }

    #[test]
    fn r13_place_by_district_province_or_anywhere() {
        use District::*;
        let mut p = prog("hnd", &["it"], any_three());
        p.districts = vec![Colombo, Galle];
        p.modes = vec![StudyMode::FullTime];
        let at = |home, reach| Student {
            home,
            reach,
            ..Student::default()
        };
        assert_eq!(check_place(&p, &at(Some(Colombo), None)), None);
        assert_eq!(
            check_place(&p, &at(Some(Colombo), Some(Reach::District))),
            Some(StepStatus::Pass)
        );
        assert_eq!(
            check_place(&p, &at(Some(Kalutara), Some(Reach::District))),
            Some(StepStatus::Fail)
        );
        // Kalutara and Colombo are both in the Western Province.
        assert_eq!(
            check_place(&p, &at(Some(Kalutara), Some(Reach::Province))),
            Some(StepStatus::Pass)
        );
        assert_eq!(
            check_place(&p, &at(Some(Jaffna), Some(Reach::Province))),
            Some(StepStatus::Fail)
        );
        assert_eq!(
            check_place(&p, &at(None, Some(Reach::District))),
            Some(StepStatus::Unknown(UnknownWhy::HomeNotGiven))
        );
        let mut unstated = p.clone();
        unstated.districts.clear();
        assert_eq!(
            check_place(&unstated, &at(Some(Jaffna), Some(Reach::District))),
            Some(StepStatus::Unknown(UnknownWhy::PlaceNotStated))
        );
        // Anyone who will move can reach any campus.
        assert_eq!(
            check_place(&unstated, &at(Some(Jaffna), Some(Reach::Anywhere))),
            Some(StepStatus::Pass)
        );
        // Distance study needs no campus nearby.
        let mut distance = unstated.clone();
        distance.modes = vec![StudyMode::Distance];
        assert_eq!(
            check_place(&distance, &at(Some(Jaffna), Some(Reach::District))),
            Some(StepStatus::Pass)
        );
    }

    #[test]
    fn r14_each_check_is_kept_and_the_worst_decides() {
        let mut hnd = prog("hnd", &["it"], any_three());
        hnd.ol = OlRule {
            maths: Some(S),
            english: Some(S),
        };
        hnd.modes = vec![StudyMode::FullTime];
        let mut bit = prog("bit", &["it"], nvq());
        bit.ol = OlRule {
            maths: Some(C),
            english: None,
        };
        bit.modes = vec![StudyMode::Distance];
        let ps = vec![hnd, bit];
        let links = vec![link("hnd", "bit")];
        let r = al([("history", S), ("geography", S), ("sinhala", S)]);
        let mut s = student(None, Some(&r));
        s.ol = ol(Some(S), Some(F));
        let routes = find_routes(&ps, &links, &s, "it");
        let direct = routes.iter().find(|x| ids(&ps, x) == ["hnd"]).expect("hnd");
        let step = direct.steps[0];
        assert_eq!(step.checks.entry, StepStatus::Pass);
        assert_eq!(step.checks.ol, Some(StepStatus::Fail));
        assert_eq!(step.checks.mode, None);
        assert_eq!(step.status, StepStatus::Fail);
        // A stated progression is the way in, so the next step's own O/L
        // condition for direct entry is not applied; modes still are.
        s.ol = ol(Some(S), Some(S));
        let modes = [StudyMode::FullTime];
        s.modes = &modes;
        let routes = find_routes(&ps, &links, &s, "it");
        let chain = routes
            .iter()
            .find(|x| ids(&ps, x) == ["hnd", "bit"])
            .expect("chain");
        assert_eq!(chain.steps[0].status, StepStatus::Pass);
        assert_eq!(chain.steps[1].checks.ol, None);
        assert_eq!(chain.steps[1].checks.mode, Some(StepStatus::Fail));
        assert_eq!(chain.status(), StepStatus::Fail);
    }

    #[test]
    fn r15_missing_inputs_count_the_unknown_routes_they_settle() {
        let mut a = prog("a", &["it"], any_three());
        a.ol = OlRule {
            maths: Some(S),
            english: None,
        };
        let mut b = prog("b", &["it"], any_three());
        b.ol = OlRule {
            maths: Some(S),
            english: None,
        };
        let commerce = Entry::Al(vec![route(&[Stream::Commerce], &[], [S, S, S])]);
        let c = prog("c", &["it"], commerce);
        let ps = vec![a, b, c];
        // Stream given (arts), subjects and O/L not given.
        let s = student(Some(Stream::Arts), None);
        let routes = find_routes(&ps, &[], &s, "it");
        // a and b need subjects and O/L; c fails on stream whatever comes.
        assert_eq!(
            missing_inputs(&routes),
            [(Missing::Subjects, 2), (Missing::Ol, 2)]
        );
        let r = al([("history", S), ("geography", S), ("sinhala", S)]);
        let s = student(Some(Stream::Arts), Some(&r));
        let routes = find_routes(&ps, &[], &s, "it");
        assert_eq!(missing_inputs(&routes), [(Missing::Ol, 2)]);
    }
}
