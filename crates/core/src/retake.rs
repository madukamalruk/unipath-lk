//! Side-by-side comparison of starting an alternative route now versus waiting
//! to retake G.C.E. (A/L), keeping out-of-pocket costs and monthly income
//! forgone strictly separate so expenses are never double-counted.
//!
//! Sitting limits follow UGC Student Handbook 2025/2026 Section 1.2 & Section 1.7.

use crate::cashflow::{By, Cost};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingAttemptField {
    AttemptsSatSoFar,
    PriorStateRegistration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IneligibleReason {
    MoreThanThreeAttempts,
    PriorStateRegistration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UgcAttemptStatus {
    /// Eligible to apply for free UGC state university education after retaking.
    Eligible { remaining_ugc_attempts: u8 },
    /// Three A/L attempts already sat: sitting a 4th G.C.E. A/L attempt is open,
    /// but UGC Section 1.7(1) cancels state-university eligibility on ALL attempts
    /// (including previous sittings) once a candidate sits more than three times.
    ThreeAttemptsUsedWarning,
    /// Not eligible for UGC free state university admission.
    IneligibleForUgcFreeEducation { reason: IneligibleReason },
    /// Attempt history is incomplete; never guess eligibility.
    Unknown { missing: Vec<MissingAttemptField> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommonGeneralStatus {
    Passed,
    /// Needs at least 30% on Common General Paper within the 3 UGC attempts (Section 1.2(b)).
    RequiredWithinThreeAttempts,
    /// Not entered by student; do not assume passed.
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttemptHistory {
    /// Number of G.C.E. (A/L) sittings already completed.
    pub attempts_sat: Option<u8>,
    /// Whether the student registered as an internal student in a state university
    /// or other free-education first-degree / 3-year full-time diploma programme.
    pub prior_state_registration: Option<bool>,
    /// Whether the student already obtained >= 30% in Common General Paper.
    pub common_general_passed: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetakeInput {
    /// Months waited to retake A/L and enter the next intake (e.g. 12).
    pub wait_months: Option<u32>,
    /// One-off retake preparation costs (exam fee, revision books, materials).
    pub prep_upfront: Cost,
    /// Recurring monthly retake preparation costs (tuition, study travel).
    pub prep_monthly: Cost,
    /// Known direct tuition/fees of starting an alternative route now (optional).
    pub route_direct_total: Cost,
    /// Expected monthly net earnings while following a start-now route / working.
    pub start_now_monthly_income: Cost,
    /// Expected monthly net earnings while waiting and preparing for the retake.
    pub retake_monthly_income: Cost,
    pub attempts: AttemptHistory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingCostField {
    WaitMonths,
    PrepUpfront,
    PrepMonthly,
    StartNowMonthlyIncome,
    RetakeMonthlyIncome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectPrepCost {
    Known { lkr: u64, by: By },
    Unknown { missing: Vec<MissingCostField> },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncomeForgone {
    Known {
        /// Positive: starting now pays more per month (`start_now - retake`), so waiting forgoes income.
        /// Zero: equal monthly income during wait.
        /// Negative: retake path earns more monthly income than start-now path during wait.
        monthly_forgone_lkr: i64,
        total_forgone_lkr: i64,
        months: u32,
        by: By,
    },
    Unknown {
        missing: Vec<MissingCostField>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetakeComparison {
    pub wait_months: Option<u32>,
    /// Separate line: direct out-of-pocket retake prep expenses only.
    pub prep_direct_cost: DirectPrepCost,
    /// Separate line: direct route tuition if known; never mixed into `prep_direct_cost` or income.
    pub route_direct_total: Cost,
    /// Separate line: monthly and cumulative income forgone over `wait_months` (never added to tuition).
    pub income_forgone: IncomeForgone,
    pub ugc_status: UgcAttemptStatus,
    pub common_general: CommonGeneralStatus,
}

fn combine_by(a: By, b: By) -> By {
    if a == By::Student || b == By::Student {
        By::Student
    } else {
        By::Source
    }
}

pub fn assess_attempts(history: AttemptHistory) -> UgcAttemptStatus {
    if matches!(history.attempts_sat, Some(n) if n >= 4) {
        return UgcAttemptStatus::IneligibleForUgcFreeEducation {
            reason: IneligibleReason::MoreThanThreeAttempts,
        };
    }
    if history.prior_state_registration == Some(true) {
        return UgcAttemptStatus::IneligibleForUgcFreeEducation {
            reason: IneligibleReason::PriorStateRegistration,
        };
    }

    let mut missing = Vec::new();
    if history.attempts_sat.is_none() {
        missing.push(MissingAttemptField::AttemptsSatSoFar);
    }
    if history.prior_state_registration.is_none() {
        missing.push(MissingAttemptField::PriorStateRegistration);
    }
    if !missing.is_empty() {
        return UgcAttemptStatus::Unknown { missing };
    }

    let sat = history.attempts_sat.unwrap_or(0);
    if sat >= 3 {
        UgcAttemptStatus::ThreeAttemptsUsedWarning
    } else {
        UgcAttemptStatus::Eligible {
            remaining_ugc_attempts: 3 - sat,
        }
    }
}

pub fn compare(input: &RetakeInput) -> RetakeComparison {
    let mut missing_prep = Vec::new();
    if input.wait_months.is_none() {
        missing_prep.push(MissingCostField::WaitMonths);
    }
    if matches!(input.prep_upfront, Cost::Unknown) {
        missing_prep.push(MissingCostField::PrepUpfront);
    }
    if matches!(input.prep_monthly, Cost::Unknown) {
        missing_prep.push(MissingCostField::PrepMonthly);
    }

    let prep_direct_cost = match (input.wait_months, input.prep_upfront, input.prep_monthly) {
        (
            Some(months),
            Cost::Known {
                lkr: upfront,
                by: up_by,
            },
            Cost::Known {
                lkr: monthly,
                by: mo_by,
            },
        ) => DirectPrepCost::Known {
            lkr: u64::from(upfront) + u64::from(months) * u64::from(monthly),
            by: combine_by(up_by, mo_by),
        },
        _ => DirectPrepCost::Unknown {
            missing: missing_prep,
        },
    };

    let mut missing_income = Vec::new();
    if input.wait_months.is_none() {
        missing_income.push(MissingCostField::WaitMonths);
    }
    if matches!(input.start_now_monthly_income, Cost::Unknown) {
        missing_income.push(MissingCostField::StartNowMonthlyIncome);
    }
    if matches!(input.retake_monthly_income, Cost::Unknown) {
        missing_income.push(MissingCostField::RetakeMonthlyIncome);
    }

    let income_forgone = match (
        input.wait_months,
        input.start_now_monthly_income,
        input.retake_monthly_income,
    ) {
        (
            Some(months),
            Cost::Known {
                lkr: now_mo,
                by: now_by,
            },
            Cost::Known {
                lkr: retake_mo,
                by: retake_by,
            },
        ) => {
            let monthly_forgone_lkr = i64::from(now_mo) - i64::from(retake_mo);
            let total_forgone_lkr = monthly_forgone_lkr * i64::from(months);
            IncomeForgone::Known {
                monthly_forgone_lkr,
                total_forgone_lkr,
                months,
                by: combine_by(now_by, retake_by),
            }
        }
        _ => IncomeForgone::Unknown {
            missing: missing_income,
        },
    };

    let common_general = match input.attempts.common_general_passed {
        Some(true) => CommonGeneralStatus::Passed,
        Some(false) => CommonGeneralStatus::RequiredWithinThreeAttempts,
        None => CommonGeneralStatus::Unknown,
    };

    RetakeComparison {
        wait_months: input.wait_months,
        prep_direct_cost,
        route_direct_total: input.route_direct_total,
        income_forgone,
        ugc_status: assess_attempts(input.attempts),
        common_general,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> RetakeInput {
        RetakeInput {
            wait_months: Some(12),
            prep_upfront: Cost::student(15_000),
            prep_monthly: Cost::student(10_000),
            route_direct_total: Cost::Unknown,
            start_now_monthly_income: Cost::student(0),
            retake_monthly_income: Cost::student(0),
            attempts: AttemptHistory {
                attempts_sat: Some(1),
                prior_state_registration: Some(false),
                common_general_passed: Some(true),
            },
        }
    }

    #[test]
    fn r1_prep_cost_and_income_forgone_stay_strictly_separate() {
        let mut input = base_input();
        input.wait_months = Some(10);
        input.prep_upfront = Cost::student(20_000);
        input.prep_monthly = Cost::student(12_000);
        input.route_direct_total = Cost::sourced(2_960_000);
        input.start_now_monthly_income = Cost::student(45_000);
        input.retake_monthly_income = Cost::student(15_000);

        let cmp = compare(&input);
        assert_eq!(
            cmp.prep_direct_cost,
            DirectPrepCost::Known {
                lkr: 140_000,
                by: By::Student,
            }
        );
        assert_eq!(cmp.route_direct_total, Cost::sourced(2_960_000));
        assert_eq!(
            cmp.income_forgone,
            IncomeForgone::Known {
                monthly_forgone_lkr: 30_000,
                total_forgone_lkr: 300_000,
                months: 10,
                by: By::Student,
            }
        );
    }

    #[test]
    fn r2_positive_zero_and_negative_monthly_income_differences() {
        let mut positive = base_input();
        positive.wait_months = Some(6);
        positive.start_now_monthly_income = Cost::student(50_000);
        positive.retake_monthly_income = Cost::student(10_000);
        assert_eq!(
            compare(&positive).income_forgone,
            IncomeForgone::Known {
                monthly_forgone_lkr: 40_000,
                total_forgone_lkr: 240_000,
                months: 6,
                by: By::Student,
            }
        );

        let mut zero = base_input();
        zero.wait_months = Some(6);
        zero.start_now_monthly_income = Cost::student(25_000);
        zero.retake_monthly_income = Cost::student(25_000);
        assert_eq!(
            compare(&zero).income_forgone,
            IncomeForgone::Known {
                monthly_forgone_lkr: 0,
                total_forgone_lkr: 0,
                months: 6,
                by: By::Student,
            }
        );

        let mut negative = base_input();
        negative.wait_months = Some(8);
        negative.start_now_monthly_income = Cost::student(0);
        negative.retake_monthly_income = Cost::student(35_000);
        assert_eq!(
            compare(&negative).income_forgone,
            IncomeForgone::Known {
                monthly_forgone_lkr: -35_000,
                total_forgone_lkr: -280_000,
                months: 8,
                by: By::Student,
            }
        );
    }

    #[test]
    fn r3_incomplete_attempt_history_returns_unknown_naming_missing_fields() {
        let history = AttemptHistory::default();
        assert_eq!(
            assess_attempts(history),
            UgcAttemptStatus::Unknown {
                missing: vec![
                    MissingAttemptField::AttemptsSatSoFar,
                    MissingAttemptField::PriorStateRegistration,
                ],
            }
        );

        let partial = AttemptHistory {
            attempts_sat: Some(1),
            prior_state_registration: None,
            common_general_passed: None,
        };
        assert_eq!(
            assess_attempts(partial),
            UgcAttemptStatus::Unknown {
                missing: vec![MissingAttemptField::PriorStateRegistration],
            }
        );
    }

    #[test]
    fn r4_three_attempts_used_warns_about_fourth_attempt_disqualification() {
        let status = assess_attempts(AttemptHistory {
            attempts_sat: Some(3),
            prior_state_registration: Some(false),
            common_general_passed: Some(true),
        });
        assert_eq!(status, UgcAttemptStatus::ThreeAttemptsUsedWarning);
    }

    #[test]
    fn r5_four_attempts_or_prior_state_registration_is_ineligible() {
        assert_eq!(
            assess_attempts(AttemptHistory {
                attempts_sat: Some(4),
                prior_state_registration: Some(false),
                common_general_passed: Some(true),
            }),
            UgcAttemptStatus::IneligibleForUgcFreeEducation {
                reason: IneligibleReason::MoreThanThreeAttempts,
            }
        );

        assert_eq!(
            assess_attempts(AttemptHistory {
                attempts_sat: Some(1),
                prior_state_registration: Some(true),
                common_general_passed: Some(true),
            }),
            UgcAttemptStatus::IneligibleForUgcFreeEducation {
                reason: IneligibleReason::PriorStateRegistration,
            }
        );
    }

    #[test]
    fn r6_eligible_attempts_remaining_and_common_general_tracking() {
        let mut input = base_input();
        input.attempts = AttemptHistory {
            attempts_sat: Some(1),
            prior_state_registration: Some(false),
            common_general_passed: Some(false),
        };
        let cmp = compare(&input);
        assert_eq!(
            cmp.ugc_status,
            UgcAttemptStatus::Eligible {
                remaining_ugc_attempts: 2,
            }
        );
        assert_eq!(
            cmp.common_general,
            CommonGeneralStatus::RequiredWithinThreeAttempts
        );
    }

    #[test]
    fn r7_unknown_wait_months_or_costs_never_default_to_zero() {
        let input = RetakeInput {
            wait_months: None,
            prep_upfront: Cost::Unknown,
            prep_monthly: Cost::student(8_000),
            route_direct_total: Cost::Unknown,
            start_now_monthly_income: Cost::Unknown,
            retake_monthly_income: Cost::student(0),
            attempts: AttemptHistory::default(),
        };
        let cmp = compare(&input);
        assert_eq!(
            cmp.prep_direct_cost,
            DirectPrepCost::Unknown {
                missing: vec![MissingCostField::WaitMonths, MissingCostField::PrepUpfront],
            }
        );
        assert_eq!(
            cmp.income_forgone,
            IncomeForgone::Unknown {
                missing: vec![
                    MissingCostField::WaitMonths,
                    MissingCostField::StartNowMonthlyIncome,
                ],
            }
        );
    }
}
