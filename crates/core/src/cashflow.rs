//! Month-by-month cash flow for a study plan, in whole rupees.
//!
//! Row 0 is the start: savings in, upfront costs of steps that start then
//! out. Each later row adds the monthly budget and takes the costs of the
//! steps running that month. Living and travel are their own lines, taken
//! once per month while any step runs, so overlapping steps never count them
//! twice. A missing cost is never zero: the whole plan is then unknown.

/// Who gave a figure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// From an official source in the data.
    Source,
    /// Typed by the student; the app labels it as theirs.
    Student,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cost {
    Unknown,
    Known { lkr: u32, by: By },
}

impl Cost {
    pub fn student(lkr: u32) -> Cost {
        Cost::Known {
            lkr,
            by: By::Student,
        }
    }

    pub fn sourced(lkr: u32) -> Cost {
        Cost::Known {
            lkr,
            by: By::Source,
        }
    }
}

/// One programme in the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepCost {
    /// Row of the upfront payment; monthly costs run in the rows after it.
    pub start: u32,
    pub months: u32,
    pub upfront: Cost,
    pub monthly_fee: Cost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub savings: u32,
    pub monthly_budget: u32,
    pub steps: Vec<StepCost>,
    /// Per month while any step runs.
    pub living: Cost,
    /// Per month while any step runs; never part of fees or living.
    pub travel: Cost,
}

/// A "what if" applied on top of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WhatIf {
    /// Extra months on the step that ends last.
    pub delay_months: u32,
    /// Rise in course fees and living costs, in percent.
    pub price_rise_pct: u32,
    /// Rise in travel, in percent.
    pub travel_rise_pct: u32,
}

impl WhatIf {
    pub const BASE: WhatIf = WhatIf {
        delay_months: 0,
        price_rise_pct: 0,
        travel_rise_pct: 0,
    };
    /// Travel +40% and a 6-month delay together.
    pub const STRESS: WhatIf = WhatIf {
        delay_months: 6,
        price_rise_pct: 0,
        travel_rise_pct: 40,
    };

    pub fn delay(months: u32) -> WhatIf {
        WhatIf {
            delay_months: months,
            ..WhatIf::BASE
        }
    }

    pub fn price_rise(pct: u32) -> WhatIf {
        WhatIf {
            price_rise_pct: pct,
            ..WhatIf::BASE
        }
    }
}

/// A cost line of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    Upfront(usize),
    MonthlyFee(usize),
    Living,
    Travel,
}

/// The lines whose cost is not known. No total is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostUnknown {
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Month {
    pub month: u32,
    /// Savings in row 0, the monthly budget after.
    pub income: u64,
    /// Upfront payments and monthly fees.
    pub course: u64,
    pub living: u64,
    pub travel: u64,
    pub balance: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger {
    pub months: Vec<Month>,
    pub lowest: i64,
    /// max(0, −lowest).
    pub shortfall: u64,
    /// True when any figure used came from the student.
    pub student_figures: bool,
}

/// `lkr` raised by `pct` percent, rounded up to the next rupee.
fn raise(lkr: u32, pct: u32) -> u64 {
    (u64::from(lkr) * (100 + u64::from(pct))).div_ceil(100)
}

pub fn ledger(plan: &Plan, what_if: WhatIf) -> Result<Ledger, CostUnknown> {
    let mut steps = plan.steps.clone();
    // The delay lengthens the step that ends last; anything that would start
    // when it ends moves with it.
    if let Some(last) = (0..steps.len()).max_by_key(|&i| steps[i].start + steps[i].months) {
        let end = steps[last].start + steps[last].months;
        for (i, s) in steps.iter_mut().enumerate() {
            if i == last {
                s.months += what_if.delay_months;
            } else if s.start >= end {
                s.start += what_if.delay_months;
            }
        }
    }

    let runs = steps.iter().any(|s| s.months > 0);
    let mut lines = Vec::new();
    let mut student = false;
    let mut known = |c: Cost, line: Line, applies: bool| -> u32 {
        match c {
            Cost::Known { lkr, by } => {
                student |= applies && by == By::Student;
                lkr
            }
            Cost::Unknown => {
                if applies {
                    lines.push(line);
                }
                0
            }
        }
    };
    let costs: Vec<(u32, u32)> = steps
        .iter()
        .enumerate()
        .map(|(i, s)| {
            (
                known(s.upfront, Line::Upfront(i), true),
                known(s.monthly_fee, Line::MonthlyFee(i), s.months > 0),
            )
        })
        .collect();
    let living = known(plan.living, Line::Living, runs);
    let travel = known(plan.travel, Line::Travel, runs);
    if !lines.is_empty() {
        return Err(CostUnknown { lines });
    }

    let end = steps.iter().map(|s| s.start + s.months).max().unwrap_or(0);
    let mut balance = 0i64;
    let mut months = Vec::with_capacity(end as usize + 1);
    for m in 0..=end {
        let income = if m == 0 {
            u64::from(plan.savings)
        } else {
            u64::from(plan.monthly_budget)
        };
        let mut course = 0u64;
        let mut active = false;
        for (s, (upfront, fee)) in steps.iter().zip(&costs) {
            if s.start == m {
                course += raise(*upfront, what_if.price_rise_pct);
            }
            if s.start < m && m <= s.start + s.months {
                course += raise(*fee, what_if.price_rise_pct);
                active = true;
            }
        }
        let (living, travel) = if active {
            (
                raise(living, what_if.price_rise_pct),
                raise(travel, what_if.travel_rise_pct),
            )
        } else {
            (0, 0)
        };
        // Whole rupees under u32 per line and a bounded month count keep
        // these sums far inside i64.
        balance += income as i64 - (course + living + travel) as i64;
        months.push(Month {
            month: m,
            income,
            course,
            living,
            travel,
            balance,
        });
    }
    let lowest = months.iter().map(|m| m.balance).min().unwrap_or(0);
    Ok(Ledger {
        months,
        lowest,
        shortfall: lowest.min(0).unsigned_abs(),
        student_figures: student,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_step(savings: u32, budget: u32, upfront: u32, monthly: u32, months: u32) -> Plan {
        Plan {
            savings,
            monthly_budget: budget,
            steps: vec![StepCost {
                start: 0,
                months,
                upfront: Cost::sourced(upfront),
                monthly_fee: Cost::sourced(monthly),
            }],
            living: Cost::sourced(0),
            travel: Cost::sourced(0),
        }
    }

    fn balances(l: &Ledger) -> Vec<i64> {
        l.months.iter().map(|m| m.balance).collect()
    }

    #[test]
    fn c1_prd_f6_gap_at_the_start() {
        let l = ledger(&one_step(24_000, 5_000, 30_000, 4_000, 6), WhatIf::BASE).expect("known");
        assert_eq!(
            balances(&l),
            [-6_000, -5_000, -4_000, -3_000, -2_000, -1_000, 0]
        );
        assert_eq!(l.lowest, -6_000);
        assert_eq!(l.shortfall, 6_000);
        assert_eq!((l.months[0].income, l.months[0].course), (24_000, 30_000));
        assert!(!l.student_figures);
    }

    #[test]
    fn c2_never_negative_has_no_shortfall() {
        let l = ledger(&one_step(2_000, 5_000, 0, 5_000, 3), WhatIf::BASE).expect("known");
        assert_eq!(balances(&l), [2_000, 2_000, 2_000, 2_000]);
        assert_eq!((l.lowest, l.shortfall), (2_000, 0));
    }

    #[test]
    fn c3_zero_budget_and_zero_duration() {
        let l = ledger(&one_step(10_000, 0, 0, 3_000, 4), WhatIf::BASE).expect("known");
        assert_eq!(balances(&l), [10_000, 7_000, 4_000, 1_000, -2_000]);
        assert_eq!(l.shortfall, 2_000);

        let l = ledger(&one_step(5_000, 1_000, 8_000, 9_999, 0), WhatIf::BASE).expect("known");
        assert_eq!(balances(&l), [-3_000]);
        assert_eq!(l.shortfall, 3_000);
    }

    #[test]
    fn c4_dip_only_in_the_last_month() {
        let mut p = one_step(500, 1_000, 0, 1_000, 3);
        p.steps.push(StepCost {
            start: 3,
            months: 0,
            upfront: Cost::sourced(2_000),
            monthly_fee: Cost::sourced(0),
        });
        let l = ledger(&p, WhatIf::BASE).expect("known");
        assert_eq!(balances(&l), [500, 500, 500, -1_500]);
        assert_eq!((l.lowest, l.shortfall), (-1_500, 1_500));
    }

    #[test]
    fn c5_unknown_cost_gives_no_total() {
        let mut p = one_step(24_000, 5_000, 30_000, 4_000, 6);
        p.steps[0].monthly_fee = Cost::Unknown;
        p.travel = Cost::Unknown;
        assert_eq!(
            ledger(&p, WhatIf::BASE),
            Err(CostUnknown {
                lines: vec![Line::MonthlyFee(0), Line::Travel]
            })
        );
        // A student's own figure settles it, and is marked as theirs.
        p.steps[0].monthly_fee = Cost::student(4_000);
        p.travel = Cost::student(0);
        let l = ledger(&p, WhatIf::BASE).expect("known");
        assert_eq!(l.shortfall, 6_000);
        assert!(l.student_figures);
    }

    #[test]
    fn c6_lines_that_never_apply_are_not_asked_for() {
        let mut p = one_step(5_000, 0, 1_000, 0, 0);
        p.steps[0].monthly_fee = Cost::Unknown;
        p.living = Cost::Unknown;
        p.travel = Cost::Unknown;
        assert_eq!(ledger(&p, WhatIf::BASE).expect("known").shortfall, 0);
    }

    #[test]
    fn c7_travel_counted_once_per_month_across_steps() {
        let mut p = one_step(0, 3_000, 0, 1_000, 2);
        p.steps.push(StepCost {
            start: 1,
            months: 2,
            upfront: Cost::sourced(0),
            monthly_fee: Cost::sourced(500),
        });
        p.travel = Cost::sourced(1_000);
        p.living = Cost::sourced(200);
        let l = ledger(&p, WhatIf::BASE).expect("known");
        let travel: Vec<u64> = l.months.iter().map(|m| m.travel).collect();
        let living: Vec<u64> = l.months.iter().map(|m| m.living).collect();
        let course: Vec<u64> = l.months.iter().map(|m| m.course).collect();
        assert_eq!(travel, [0, 1_000, 1_000, 1_000]);
        assert_eq!(living, [0, 200, 200, 200]);
        assert_eq!(course, [0, 1_000, 1_500, 500]);
    }

    #[test]
    fn c8_delay_adds_months_to_the_last_step() {
        let p = one_step(24_000, 5_000, 30_000, 4_000, 6);
        let l = ledger(&p, WhatIf::delay(2)).expect("known");
        assert_eq!(l.months.len(), 9);
        assert_eq!(l.months[8].balance, 2_000);
        assert_eq!(l.shortfall, 6_000);
        // With a tighter budget the delay deepens the gap.
        let p = one_step(0, 1_000, 0, 1_500, 4);
        assert_eq!(ledger(&p, WhatIf::BASE).expect("known").shortfall, 2_000);
        assert_eq!(
            ledger(&p, WhatIf::delay(6)).expect("known").shortfall,
            5_000
        );
    }

    #[test]
    fn c9_price_rise_rounds_up_and_spares_travel() {
        let mut p = one_step(0, 0, 1_005, 333, 1);
        p.living = Cost::sourced(100);
        p.travel = Cost::sourced(1_000);
        let l = ledger(&p, WhatIf::price_rise(10)).expect("known");
        // 1,005 × 1.1 = 1,105.5 → 1,106; 333 × 1.1 = 366.3 → 367.
        assert_eq!(l.months[0].course, 1_106);
        assert_eq!(l.months[1].course, 367);
        assert_eq!(l.months[1].living, 110);
        assert_eq!(l.months[1].travel, 1_000);
    }

    #[test]
    fn c10_stress_is_travel_plus_40_and_six_months_late() {
        let mut p = one_step(24_000, 5_000, 30_000, 4_000, 6);
        p.travel = Cost::sourced(1_000);
        let base = ledger(&p, WhatIf::BASE).expect("known");
        assert_eq!(base.shortfall, 6_000);
        let stress = ledger(&p, WhatIf::STRESS).expect("known");
        assert_eq!(stress.months.len(), 13);
        assert_eq!(stress.months[1].travel, 1_400);
        // Each month now loses 400: −6,000 − 12 × 400.
        assert_eq!(stress.lowest, -10_800);
        assert_eq!(stress.shortfall, 10_800);
    }
}
