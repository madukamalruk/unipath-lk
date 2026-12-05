//! A/L subject requirements from the UGC handbook: do a student's three
//! subjects and grades meet a course's minimum eligibility rule?
//!
//! A rule is a list of alternative combinations. A combination has three
//! slots, one per A/L subject; each slot names the subjects that may fill it
//! and the lowest grade accepted. A student meets a combination when their
//! three different subjects can be placed one per slot. Rules the data does
//! not encode stay [`Rule::Unencoded`] and always give an unknown result.

/// A/L grade, best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Grade {
    A,
    B,
    C,
    S,
    F,
}

impl Grade {
    pub const ALL: [Grade; 5] = [Grade::A, Grade::B, Grade::C, Grade::S, Grade::F];

    pub fn letter(self) -> &'static str {
        match self {
            Grade::A => "A",
            Grade::B => "B",
            Grade::C => "C",
            Grade::S => "S",
            Grade::F => "F",
        }
    }

    pub fn from_letter(letter: &str) -> Option<Grade> {
        Grade::ALL.into_iter().find(|g| g.letter() == letter)
    }

    /// True when this grade is `min` or better.
    pub fn at_least(self, min: Grade) -> bool {
        // Variants are declared best first.
        self as u8 <= min as u8
    }
}

/// Which subjects may fill a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectSet {
    /// Any A/L subject.
    Any,
    /// One of these subject ids.
    OneOf(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub from: SubjectSet,
    pub min: Grade,
}

/// Three slots, each filled by a different subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combination([Slot; 3]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequirementError {
    NoCombinations,
    EmptySubjectList,
    NoHandbookPage,
    EmptySummary,
}

impl Combination {
    pub fn new(slots: [Slot; 3]) -> Result<Self, RequirementError> {
        if slots
            .iter()
            .any(|s| matches!(&s.from, SubjectSet::OneOf(ids) if ids.is_empty()))
        {
            return Err(RequirementError::EmptySubjectList);
        }
        Ok(Self(slots))
    }

    pub fn slots(&self) -> &[Slot; 3] {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rule {
    /// Meeting any one combination is enough.
    AnyOf(Vec<Combination>),
    /// The handbook rule is not encoded yet; `summary` says what it asks.
    Unencoded { summary: String },
}

/// One course's minimum eligibility rule, with where the handbook states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    rule: Rule,
    /// Conditions outside A/L subjects (O/L grades, aptitude tests) that the
    /// checker does not test. Shown, never evaluated.
    also: Vec<String>,
    section: String,
    pages: Vec<u16>,
}

impl Requirement {
    pub fn new(
        rule: Rule,
        also: Vec<String>,
        section: impl Into<String>,
        pages: Vec<u16>,
    ) -> Result<Self, RequirementError> {
        match &rule {
            Rule::AnyOf(combos) if combos.is_empty() => {
                return Err(RequirementError::NoCombinations);
            }
            Rule::Unencoded { summary } if summary.trim().is_empty() => {
                return Err(RequirementError::EmptySummary);
            }
            _ => {}
        }
        if pages.is_empty() {
            return Err(RequirementError::NoHandbookPage);
        }
        Ok(Self {
            rule,
            also,
            section: section.into(),
            pages,
        })
    }

    pub fn rule(&self) -> &Rule {
        &self.rule
    }

    pub fn also(&self) -> &[String] {
        &self.also
    }

    pub fn section(&self) -> &str {
        &self.section
    }

    pub fn pages(&self) -> &[u16] {
        &self.pages
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultsError {
    SameSubjectTwice,
}

/// A student's three A/L subjects and grades. Subject ids not used by any
/// rule (such as `"other"`) can only fill an [`SubjectSet::Any`] slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlResults([(String, Grade); 3]);

/// Id for a subject the data does not list; it may appear more than once.
pub const OTHER_SUBJECT: &str = "other";

impl AlResults {
    pub fn new(subjects: [(String, Grade); 3]) -> Result<Self, ResultsError> {
        for i in 0..3 {
            for j in i + 1..3 {
                let (a, b) = (&subjects[i].0, &subjects[j].0);
                if a == b && a != OTHER_SUBJECT {
                    return Err(ResultsError::SameSubjectTwice);
                }
            }
        }
        Ok(Self(subjects))
    }

    pub fn subjects(&self) -> &[(String, Grade); 3] {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownReason {
    RuleNotEncoded,
    SubjectsNotGiven,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubjectOutcome {
    Meets,
    DoesNotMeet,
    Unknown(UnknownReason),
}

/// Checks `results` against `req`. No results, or an unencoded rule, is
/// unknown: never a pass and never a fail.
pub fn evaluate(req: &Requirement, results: Option<&AlResults>) -> SubjectOutcome {
    let combos = match &req.rule {
        Rule::Unencoded { .. } => return SubjectOutcome::Unknown(UnknownReason::RuleNotEncoded),
        Rule::AnyOf(combos) => combos,
    };
    let Some(results) = results else {
        return SubjectOutcome::Unknown(UnknownReason::SubjectsNotGiven);
    };
    if combos.iter().any(|c| fits(c, results)) {
        SubjectOutcome::Meets
    } else {
        SubjectOutcome::DoesNotMeet
    }
}

const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// Tries every way of placing the three subjects one per slot.
fn fits(combo: &Combination, results: &AlResults) -> bool {
    ORDERS.iter().any(|order| {
        combo.0.iter().zip(order).all(|(slot, &i)| {
            let (subject, grade) = &results.0[i];
            let allowed = match &slot.from {
                SubjectSet::Any => true,
                SubjectSet::OneOf(ids) => ids.iter().any(|id| id == subject),
            };
            allowed && grade.at_least(slot.min)
        })
    })
}

/// Plain-English rule text, one line per alternative combination.
/// `name` turns a subject id into the name the handbook prints.
pub fn describe(rule: &Rule, name: &dyn Fn(&str) -> String) -> Vec<String> {
    match rule {
        Rule::Unencoded { summary } => vec![summary.clone()],
        Rule::AnyOf(combos) => combos
            .iter()
            .map(|c| {
                c.0.iter()
                    .map(|slot| {
                        let subjects = match &slot.from {
                            SubjectSet::Any => "any subject".to_string(),
                            SubjectSet::OneOf(ids) => {
                                let names: Vec<String> = ids.iter().map(|id| name(id)).collect();
                                match names.split_last() {
                                    Some((last, rest)) if !rest.is_empty() => {
                                        format!("{} or {last}", rest.join(", "))
                                    }
                                    _ => names.join(""),
                                }
                            }
                        };
                        format!("{} or better in {subjects}", slot.min.letter())
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_of(ids: &[&str], min: Grade) -> Slot {
        Slot {
            from: SubjectSet::OneOf(ids.iter().map(|s| s.to_string()).collect()),
            min,
        }
    }

    fn any(min: Grade) -> Slot {
        Slot {
            from: SubjectSet::Any,
            min,
        }
    }

    fn combo(a: Slot, b: Slot, c: Slot) -> Combination {
        Combination::new([a, b, c]).unwrap()
    }

    fn req(rule: Rule) -> Requirement {
        Requirement::new(rule, vec![], "2.2.3.2", vec![51]).unwrap()
    }

    fn results(r: [(&str, Grade); 3]) -> AlResults {
        AlResults::new(r.map(|(s, g)| (s.to_string(), g))).unwrap()
    }

    /// Dental Surgery, handbook 2.2.3.2 (page 51): S in Chemistry, Physics, Biology.
    fn dental() -> Requirement {
        use Grade::S;
        req(Rule::AnyOf(vec![combo(
            one_of(&["chemistry"], S),
            one_of(&["physics"], S),
            one_of(&["biology"], S),
        )]))
    }

    /// Medicine, 2.2.3.1: two C grades and one S grade in Biology, Chemistry, Physics.
    fn medicine() -> Requirement {
        use Grade::{C, S};
        let b = |g| one_of(&["biology"], g);
        let c = |g| one_of(&["chemistry"], g);
        let p = |g| one_of(&["physics"], g);
        req(Rule::AnyOf(vec![
            combo(b(S), c(C), p(C)),
            combo(b(C), c(S), p(C)),
            combo(b(C), c(C), p(S)),
        ]))
    }

    /// Computer Science, 2.2.4.6: C in Combined Maths, Physics or Higher Maths,
    /// and S in two other subjects from a list.
    fn computer_science() -> Requirement {
        use Grade::{C, S};
        let list = [
            "combined_mathematics",
            "higher_mathematics",
            "mathematics",
            "physics",
            "chemistry",
            "ict",
        ];
        req(Rule::AnyOf(vec![combo(
            one_of(
                &["combined_mathematics", "physics", "higher_mathematics"],
                C,
            ),
            one_of(&list, S),
            one_of(&list, S),
        )]))
    }

    #[test]
    fn q1_grades_order_and_letters() {
        use Grade::*;
        assert!(A.at_least(S) && S.at_least(S) && C.at_least(C));
        assert!(!S.at_least(C) && !F.at_least(S) && !B.at_least(A));
        assert!(F.at_least(F));
        for g in Grade::ALL {
            assert_eq!(Grade::from_letter(g.letter()), Some(g));
        }
        assert_eq!(Grade::from_letter("s"), None);
        assert_eq!(Grade::from_letter("D"), None);
    }

    #[test]
    fn q2_meets_when_every_slot_is_filled() {
        use Grade::*;
        let r = results([("biology", S), ("chemistry", A), ("physics", B)]);
        assert_eq!(evaluate(&dental(), Some(&r)), SubjectOutcome::Meets);
    }

    #[test]
    fn q3_wrong_subject_or_low_grade_does_not_meet() {
        use Grade::*;
        let maths = results([
            ("combined_mathematics", A),
            ("chemistry", A),
            ("physics", A),
        ]);
        assert_eq!(
            evaluate(&dental(), Some(&maths)),
            SubjectOutcome::DoesNotMeet
        );
        let failed = results([("biology", F), ("chemistry", A), ("physics", A)]);
        assert_eq!(
            evaluate(&dental(), Some(&failed)),
            SubjectOutcome::DoesNotMeet
        );
    }

    #[test]
    fn q4_grade_mix_across_alternatives() {
        use Grade::*;
        let two_c = results([("biology", S), ("chemistry", C), ("physics", B)]);
        assert_eq!(evaluate(&medicine(), Some(&two_c)), SubjectOutcome::Meets);
        let one_c = results([("biology", S), ("chemistry", C), ("physics", S)]);
        assert_eq!(
            evaluate(&medicine(), Some(&one_c)),
            SubjectOutcome::DoesNotMeet
        );
    }

    #[test]
    fn q5_each_subject_fills_only_one_slot() {
        use Grade::*;
        // Combined Maths at C fills the first slot; Physics and ICT fill the list slots.
        let ok = results([("combined_mathematics", C), ("physics", S), ("ict", S)]);
        assert_eq!(
            evaluate(&computer_science(), Some(&ok)),
            SubjectOutcome::Meets
        );
        // The C must come from Combined Maths, Physics or Higher Maths.
        let low = results([("combined_mathematics", S), ("physics", S), ("ict", A)]);
        assert_eq!(
            evaluate(&computer_science(), Some(&low)),
            SubjectOutcome::DoesNotMeet
        );
        // Order of entry does not matter.
        let shuffled = results([("ict", S), ("physics", S), ("combined_mathematics", C)]);
        assert_eq!(
            evaluate(&computer_science(), Some(&shuffled)),
            SubjectOutcome::Meets
        );
    }

    #[test]
    fn q6_any_slot_takes_unlisted_subjects() {
        use Grade::*;
        // TESL, 2.2.1.1 (7): S or better in English and passes in two others.
        let tesl = req(Rule::AnyOf(vec![combo(
            one_of(&["english"], S),
            any(S),
            any(S),
        )]));
        let r = results([("other", S), ("english", B), ("history", S)]);
        assert_eq!(evaluate(&tesl, Some(&r)), SubjectOutcome::Meets);
        let no_english = results([("other", A), ("geography", A), ("history", A)]);
        assert_eq!(
            evaluate(&tesl, Some(&no_english)),
            SubjectOutcome::DoesNotMeet
        );
    }

    #[test]
    fn q7_unknown_is_its_own_value() {
        use Grade::*;
        let r = results([("biology", A), ("chemistry", A), ("physics", A)]);
        let arts = req(Rule::Unencoded {
            summary: "Three Arts-stream subjects chosen under the basket rules.".into(),
        });
        assert_eq!(
            evaluate(&arts, Some(&r)),
            SubjectOutcome::Unknown(UnknownReason::RuleNotEncoded)
        );
        assert_eq!(
            evaluate(&arts, None),
            SubjectOutcome::Unknown(UnknownReason::RuleNotEncoded)
        );
        assert_eq!(
            evaluate(&dental(), None),
            SubjectOutcome::Unknown(UnknownReason::SubjectsNotGiven)
        );
    }

    #[test]
    fn q8_invalid_inputs_are_rejected() {
        use Grade::*;
        assert_eq!(
            AlResults::new([
                ("physics".into(), A),
                ("physics".into(), B),
                ("chemistry".into(), S)
            ]),
            Err(ResultsError::SameSubjectTwice)
        );
        // Two "other" subjects are allowed: they are different subjects we do not list.
        assert!(
            AlResults::new([("other".into(), A), ("other".into(), B), ("art".into(), S)]).is_ok()
        );
        assert_eq!(
            Combination::new([one_of(&[], S), any(S), any(S)]),
            Err(RequirementError::EmptySubjectList)
        );
        assert_eq!(
            Requirement::new(Rule::AnyOf(vec![]), vec![], "2.2.3.2", vec![51]),
            Err(RequirementError::NoCombinations)
        );
        assert_eq!(
            Requirement::new(dental().rule().clone(), vec![], "2.2.3.2", vec![]),
            Err(RequirementError::NoHandbookPage)
        );
        assert_eq!(
            Requirement::new(
                Rule::Unencoded {
                    summary: " ".into()
                },
                vec![],
                "2.2.1.1",
                vec![31]
            ),
            Err(RequirementError::EmptySummary)
        );
    }

    #[test]
    fn q9_rule_text_and_handbook_reference() {
        let name = |id: &str| match id {
            "chemistry" => "Chemistry".to_string(),
            "physics" => "Physics".to_string(),
            "biology" => "Biology".to_string(),
            "combined_mathematics" => "Combined Mathematics".to_string(),
            "higher_mathematics" => "Higher Mathematics".to_string(),
            "mathematics" => "Mathematics".to_string(),
            "ict" => "Information & Communication Technology".to_string(),
            other => other.to_string(),
        };
        let d = dental();
        assert_eq!(
            describe(d.rule(), &name),
            ["S or better in Chemistry; S or better in Physics; S or better in Biology"]
        );
        assert_eq!((d.section(), d.pages()), ("2.2.3.2", &[51u16][..]));
        assert_eq!(describe(medicine().rule(), &name).len(), 3);
        assert_eq!(
            describe(computer_science().rule(), &name),
            [
                "C or better in Combined Mathematics, Physics or Higher Mathematics; \
              S or better in Combined Mathematics, Higher Mathematics, Mathematics, Physics, Chemistry or Information & Communication Technology; \
              S or better in Combined Mathematics, Higher Mathematics, Mathematics, Physics, Chemistry or Information & Communication Technology"
            ]
        );
        let tesl = Rule::AnyOf(vec![combo(
            one_of(&["english"], Grade::S),
            any(Grade::S),
            any(Grade::S),
        )]);
        assert_eq!(
            describe(&tesl, &|s: &str| if s == "english" {
                "English".into()
            } else {
                s.into()
            }),
            ["S or better in English; S or better in any subject; S or better in any subject"]
        );
        let unencoded = Rule::Unencoded {
            summary: "Basket rules.".into(),
        };
        assert_eq!(describe(&unencoded, &name), ["Basket rules."]);
    }
}
