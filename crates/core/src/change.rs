//! Minimum change finder: for a blocked route or a plan that runs short,
//! the single changes that would fix it. Only three kinds of change exist:
//! one more study mode, one wider travel range, a higher monthly budget.
//! Grades and Z-scores are never suggested; results come from re-running the
//! same checks, never from a separate rule.

use crate::cashflow::{Plan, WhatIf, ledger};
use crate::routes::{Programme, Reach, Route, StepStatus, Student, StudyMode, recheck};

/// Budgets are suggested in steps of this many rupees.
pub const BUDGET_STEP: u32 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    AddMode(StudyMode),
    WidenReach(Reach),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteFix {
    /// The route is met or unknown, not blocked.
    NotBlocked,
    /// Each change on its own unblocks the route, with the route's status
    /// after it (met, or still unknown for another reason).
    Changes(Vec<(Change, StepStatus)>),
    /// A rule the student cannot change here blocks it (an entry rule or an
    /// O/L grade), or no single change is enough.
    NoSingleChange,
}

pub fn route_fix(programmes: &[Programme], route: &Route, student: &Student) -> RouteFix {
    if recheck(programmes, route, student) != StepStatus::Fail {
        return RouteFix::NotBlocked;
    }
    let mut found = Vec::new();
    // With no mode chosen the mode check is off, so adding one could only
    // narrow the routes.
    if !student.modes.is_empty() {
        for m in StudyMode::ALL {
            if student.modes.contains(&m) {
                continue;
            }
            let mut modes = student.modes.to_vec();
            modes.push(m);
            let s = Student {
                modes: &modes,
                ..*student
            };
            let status = recheck(programmes, route, &s);
            if status != StepStatus::Fail {
                found.push((Change::AddMode(m), status));
            }
        }
    }
    let wider: &[Reach] = match student.reach {
        Some(Reach::District) => &[Reach::Province, Reach::Anywhere],
        Some(Reach::Province) => &[Reach::Anywhere],
        _ => &[],
    };
    // Only the narrowest range that works: the smallest change.
    for r in wider {
        let s = Student {
            reach: Some(*r),
            ..*student
        };
        let status = recheck(programmes, route, &s);
        if status != StepStatus::Fail {
            found.push((Change::WidenReach(*r), status));
            break;
        }
    }
    if found.is_empty() {
        RouteFix::NoSingleChange
    } else {
        RouteFix::Changes(found)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetFix {
    /// The balance never goes below zero.
    Enough,
    /// The smallest monthly budget, in steps of [`BUDGET_STEP`], that keeps
    /// the balance at or above zero.
    RaiseTo(u32),
    /// The gap is at the start, before any monthly money arrives.
    NotByBudget,
    /// A cost is unknown, so no figure can be given.
    CostUnknown,
}

pub fn budget_fix(plan: &Plan, what_if: WhatIf) -> BudgetFix {
    let Ok(now) = ledger(plan, what_if) else {
        return BudgetFix::CostUnknown;
    };
    if now.shortfall == 0 {
        return BudgetFix::Enough;
    }
    if now.months.first().is_some_and(|m| m.balance < 0) {
        return BudgetFix::NotByBudget;
    }
    // With no monthly money, month m needs m budgets to cover what the
    // balance lacks by then.
    let zero = Plan {
        monthly_budget: 0,
        ..plan.clone()
    };
    let Ok(bare) = ledger(&zero, what_if) else {
        return BudgetFix::CostUnknown;
    };
    let need = bare
        .months
        .iter()
        .filter(|m| m.month > 0 && m.balance < 0)
        .map(|m| m.balance.unsigned_abs().div_ceil(u64::from(m.month)))
        .max()
        .unwrap_or(0);
    let step = u64::from(BUDGET_STEP);
    let rounded = need.div_ceil(step) * step;
    u32::try_from(rounded).map_or(BudgetFix::NotByBudget, BudgetFix::RaiseTo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cashflow::{Cost, StepCost};
    use crate::eligibility::District;
    use crate::requirements::AlResults;
    use crate::requirements::Grade;
    use crate::routes::{Entry, OlResults, OlRule, Step, Via, find_routes};
    use crate::streams::Stream;

    fn res() -> AlResults {
        AlResults::new([
            ("x".to_string(), Grade::A),
            ("y".to_string(), Grade::A),
            ("z".to_string(), Grade::A),
        ])
        .expect("distinct")
    }

    fn prog(id: &str, modes: &[StudyMode], districts: &[District], entry: Entry) -> Programme {
        Programme {
            id: id.to_string(),
            areas: vec!["it".to_string()],
            entry,
            ol: OlRule {
                maths: Some(Grade::S),
                english: None,
            },
            modes: modes.to_vec(),
            districts: districts.to_vec(),
        }
    }

    fn open() -> Entry {
        Entry::Al(vec![crate::routes::AlRoute {
            streams: vec![],
            subjects: vec![],
            min_grades: [Grade::S; 3],
        }])
    }

    fn ol_pass() -> OlResults {
        OlResults {
            maths: Some(Grade::S),
            english: Some(Grade::S),
        }
    }

    fn only_route(p: &[Programme], s: &Student) -> Route {
        let mut r = find_routes(p, &[], s, "it");
        assert_eq!(r.len(), 1);
        r.remove(0)
    }

    #[test]
    fn m1_an_extra_study_mode() {
        let r0 = res();
        let p = [prog(
            "a",
            &[StudyMode::FullTime],
            &[District::Colombo],
            open(),
        )];
        let modes = [StudyMode::PartTime];
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            ol: ol_pass(),
            modes: &modes,
            ..Student::default()
        };
        let r = only_route(&p, &s);
        assert_eq!(r.status(), StepStatus::Fail);
        assert_eq!(
            route_fix(&p, &r, &s),
            RouteFix::Changes(vec![(
                Change::AddMode(StudyMode::FullTime),
                StepStatus::Pass
            )])
        );
    }

    #[test]
    fn m2_the_narrowest_wider_travel_range() {
        let r0 = res();
        let p = [prog(
            "a",
            &[StudyMode::FullTime],
            &[District::Colombo],
            open(),
        )];
        // Gampaha is in the Western Province with Colombo.
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            ol: ol_pass(),
            home: Some(District::Gampaha),
            reach: Some(Reach::District),
            ..Student::default()
        };
        let r = only_route(&p, &s);
        assert_eq!(
            route_fix(&p, &r, &s),
            RouteFix::Changes(vec![(
                Change::WidenReach(Reach::Province),
                StepStatus::Pass
            )])
        );
        // Galle is not: only "anywhere" helps.
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            home: Some(District::Galle),
            ..s
        };
        let r = only_route(&p, &s);
        assert_eq!(
            route_fix(&p, &r, &s),
            RouteFix::Changes(vec![(
                Change::WidenReach(Reach::Anywhere),
                StepStatus::Pass
            )])
        );
    }

    #[test]
    fn m3_grades_are_never_suggested() {
        let r0 = res();
        let p = [prog(
            "a",
            &[StudyMode::FullTime],
            &[District::Colombo],
            open(),
        )];
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            ol: OlResults {
                maths: Some(Grade::F),
                english: None,
            },
            ..Student::default()
        };
        let r = only_route(&p, &s);
        assert_eq!(r.status(), StepStatus::Fail);
        assert_eq!(route_fix(&p, &r, &s), RouteFix::NoSingleChange);
        // Mode and place both wrong: neither change alone is enough.
        let modes = [StudyMode::Distance];
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            ol: ol_pass(),
            modes: &modes,
            home: Some(District::Galle),
            reach: Some(Reach::District),
        };
        let r = only_route(&p, &s);
        assert_eq!(route_fix(&p, &r, &s), RouteFix::NoSingleChange);
    }

    #[test]
    fn m4_not_blocked_and_unknown_after_the_change() {
        let r0 = res();
        let p = [prog(
            "a",
            &[StudyMode::FullTime],
            &[District::Colombo],
            open(),
        )];
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            ol: ol_pass(),
            ..Student::default()
        };
        assert_eq!(route_fix(&p, &only_route(&p, &s), &s), RouteFix::NotBlocked);
        // Without O/L grades the route stays unknown once the mode is added.
        let modes = [StudyMode::PartTime];
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            modes: &modes,
            ..Student::default()
        };
        let r = only_route(&p, &s);
        assert_eq!(r.status(), StepStatus::Fail);
        assert!(matches!(
            route_fix(&p, &r, &s),
            RouteFix::Changes(v) if v[0].1 == StepStatus::Unknown(crate::routes::UnknownWhy::OlNotGiven)
        ));
    }

    #[test]
    fn m5_recheck_matches_find_routes() {
        let r0 = res();
        let p = [prog(
            "a",
            &[StudyMode::FullTime],
            &[District::Colombo],
            open(),
        )];
        let s = Student {
            stream: Some(Stream::Arts),
            results: Some(&r0),
            ol: ol_pass(),
            ..Student::default()
        };
        let r = only_route(&p, &s);
        assert_eq!(recheck(&p, &r, &s), r.status());
        let fake = Route {
            steps: vec![Step {
                via: Via::Direct,
                ..r.steps[0]
            }],
        };
        assert_eq!(recheck(&p, &fake, &s), StepStatus::Pass);
    }

    fn plan(savings: u32, budget: u32, upfront: u32, fee: u32, months: u32) -> Plan {
        Plan {
            savings,
            monthly_budget: budget,
            steps: vec![StepCost {
                start: 0,
                months,
                upfront: Cost::student(upfront),
                monthly_fee: Cost::student(fee),
            }],
            living: Cost::student(0),
            travel: Cost::student(0),
        }
    }

    #[test]
    fn b1_budget_rounded_up_to_500() {
        let p = plan(0, 1_000, 0, 1_600, 4);
        assert_eq!(budget_fix(&p, WhatIf::BASE), BudgetFix::RaiseTo(2_000));
        let mut fixed = p.clone();
        fixed.monthly_budget = 2_000;
        assert_eq!(ledger(&fixed, WhatIf::BASE).expect("known").shortfall, 0);
        // Savings spread the need: 3,000 over 4 months of 1,600 needs 850.
        let p = plan(3_000, 0, 0, 1_600, 4);
        assert_eq!(budget_fix(&p, WhatIf::BASE), BudgetFix::RaiseTo(1_000));
    }

    #[test]
    fn b2_enough_start_gap_and_unknown() {
        assert_eq!(
            budget_fix(&plan(2_000, 5_000, 0, 5_000, 3), WhatIf::BASE),
            BudgetFix::Enough
        );
        // PRD F6: the gap is on day one; no monthly budget closes it.
        assert_eq!(
            budget_fix(&plan(24_000, 5_000, 30_000, 4_000, 6), WhatIf::BASE),
            BudgetFix::NotByBudget
        );
        let mut p = plan(0, 0, 0, 1_000, 2);
        p.travel = Cost::Unknown;
        assert_eq!(budget_fix(&p, WhatIf::BASE), BudgetFix::CostUnknown);
    }

    #[test]
    fn b3_what_ifs_raise_the_budget_needed() {
        let mut p = plan(0, 0, 0, 1_000, 4);
        p.travel = Cost::student(1_000);
        assert_eq!(budget_fix(&p, WhatIf::BASE), BudgetFix::RaiseTo(2_000));
        // Travel 1,400 and 10 months: 2,400 a month.
        assert_eq!(budget_fix(&p, WhatIf::STRESS), BudgetFix::RaiseTo(2_500));
    }
}
