//! Retake decision aid: side-by-side comparison of starting an alternative
//! route now versus waiting to retake G.C.E. (A/L), keeping out-of-pocket costs
//! and monthly income forgone on separate lines.

use leptos::prelude::*;
use unipath_core::cashflow::Cost;
use unipath_core::retake::{
    AttemptHistory, CommonGeneralStatus, DirectPrepCost, IncomeForgone, IneligibleReason,
    MissingAttemptField, MissingCostField, RetakeInput, UgcAttemptStatus, compare,
};

use crate::cashflow::{fmt_lkr, parse_lkr, parse_months};
use crate::routes::focus_tab;
use crate::workspace::Tab;
use crate::{Icon, artwork};

fn parse_optional_cost(text: &str) -> Result<Cost, &'static str> {
    Ok(match parse_lkr(text)? {
        Some(lkr) => Cost::student(lkr),
        None => Cost::Unknown,
    })
}

fn parse_attempts(s: &str) -> Option<u8> {
    match s {
        "0" => Some(0),
        "1" => Some(1),
        "2" => Some(2),
        "3" => Some(3),
        "4" => Some(4),
        _ => None,
    }
}

fn parse_yes_no(s: &str) -> Option<bool> {
    match s {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

fn missing_cost_label(f: MissingCostField) -> &'static str {
    match f {
        MissingCostField::WaitMonths => "wait months",
        MissingCostField::PrepUpfront => "one-off prep cost",
        MissingCostField::PrepMonthly => "monthly retake cost",
        MissingCostField::StartNowMonthlyIncome => "start-now monthly income",
        MissingCostField::RetakeMonthlyIncome => "retake monthly income",
    }
}

fn join_missing_costs(fields: &[MissingCostField]) -> String {
    fields
        .iter()
        .copied()
        .map(missing_cost_label)
        .collect::<Vec<_>>()
        .join(", ")
}

fn missing_attempt_label(f: MissingAttemptField) -> &'static str {
    match f {
        MissingAttemptField::AttemptsSatSoFar => "completed G.C.E. A/L attempts",
        MissingAttemptField::PriorStateRegistration => "prior free state-degree registration",
    }
}

fn format_income_summary(income: &IncomeForgone) -> (String, &'static str, &'static str) {
    match income {
        IncomeForgone::Known {
            monthly_forgone_lkr,
            total_forgone_lkr,
            months,
            ..
        } if *monthly_forgone_lkr > 0 => (
            format!(
                "Forgoes Rs {} / month (Rs {} over {} month(s))",
                fmt_lkr(*monthly_forgone_lkr),
                fmt_lkr(*total_forgone_lkr),
                months
            ),
            "badge badge--below",
            "icon-shortfall",
        ),
        IncomeForgone::Known {
            monthly_forgone_lkr,
            total_forgone_lkr,
            months,
            ..
        } if *monthly_forgone_lkr < 0 => (
            format!(
                "Retake path earns Rs {} / month more (+Rs {} over {} month(s))",
                fmt_lkr(monthly_forgone_lkr.abs()),
                fmt_lkr(total_forgone_lkr.abs()),
                months
            ),
            "badge badge--meets",
            "icon-check",
        ),
        IncomeForgone::Known { months, .. } => (
            format!("Rs 0 / month difference over {months} month(s)"),
            "badge badge--nqc",
            "icon-info",
        ),
        IncomeForgone::Unknown { missing } => (
            format!(
                "Income difference unknown (enter: {})",
                join_missing_costs(missing)
            ),
            "badge badge--unknown",
            "icon-unknown",
        ),
    }
}

fn format_ugc_status(status: &UgcAttemptStatus) -> (&'static str, &'static str, String) {
    match status {
        UgcAttemptStatus::Eligible {
            remaining_ugc_attempts,
        } => (
            "badge badge--meets",
            "icon-check",
            format!("{remaining_ugc_attempts} UGC attempt(s) left for free state admission"),
        ),
        UgcAttemptStatus::ThreeAttemptsUsedWarning => (
            "badge badge--conditional",
            "icon-shortfall",
            "3 attempts used: sitting a 4th cancels UGC eligibility on previous results"
                .to_string(),
        ),
        UgcAttemptStatus::IneligibleForUgcFreeEducation {
            reason: IneligibleReason::MoreThanThreeAttempts,
        } => (
            "badge badge--below",
            "icon-below",
            "Over 3 attempts: not eligible for UGC state admission".to_string(),
        ),
        UgcAttemptStatus::IneligibleForUgcFreeEducation {
            reason: IneligibleReason::PriorStateRegistration,
        } => (
            "badge badge--below",
            "icon-below",
            "Prior free state registration: not eligible under UGC".to_string(),
        ),
        UgcAttemptStatus::Unknown { missing } => {
            let names: Vec<_> = missing.iter().copied().map(missing_attempt_label).collect();
            (
                "badge badge--unknown",
                "icon-unknown",
                format!("Eligibility unknown (answer: {})", names.join(", ")),
            )
        }
    }
}

#[component]
pub fn RetakePanel(handbook_url: String) -> impl IntoView {
    let wait_months = RwSignal::new(String::new());
    let prep_upfront = RwSignal::new(String::new());
    let prep_monthly = RwSignal::new(String::new());
    let route_total = RwSignal::new(String::new());
    let start_now_income = RwSignal::new(String::new());
    let retake_income = RwSignal::new(String::new());

    let attempts_sat = RwSignal::new(String::new());
    let prior_state = RwSignal::new(String::new());
    let common_general = RwSignal::new(String::new());

    let fill_example = move |_| {
        wait_months.set("12".to_string());
        prep_upfront.set("15,000".to_string());
        prep_monthly.set("12,000".to_string());
        route_total.set("".to_string());
        start_now_income.set("35,000".to_string());
        retake_income.set("0".to_string());
        attempts_sat.set("1".to_string());
        prior_state.set("no".to_string());
        common_general.set("yes".to_string());
    };

    let clear_all = move |_| {
        wait_months.set(String::new());
        prep_upfront.set(String::new());
        prep_monthly.set(String::new());
        route_total.set(String::new());
        start_now_income.set(String::new());
        retake_income.set(String::new());
        attempts_sat.set(String::new());
        prior_state.set(String::new());
        common_general.set(String::new());
    };

    let wait_res = Memo::new(move |_| parse_months(&wait_months.get()));
    let upfront_res = Memo::new(move |_| parse_optional_cost(&prep_upfront.get()));
    let monthly_res = Memo::new(move |_| parse_optional_cost(&prep_monthly.get()));
    let route_res = Memo::new(move |_| parse_optional_cost(&route_total.get()));
    let now_inc_res = Memo::new(move |_| parse_optional_cost(&start_now_income.get()));
    let retake_inc_res = Memo::new(move |_| parse_optional_cost(&retake_income.get()));

    let comparison = Memo::new(move |_| {
        let input = RetakeInput {
            wait_months: wait_res.get().unwrap_or(None),
            prep_upfront: upfront_res.get().unwrap_or(Cost::Unknown),
            prep_monthly: monthly_res.get().unwrap_or(Cost::Unknown),
            route_direct_total: route_res.get().unwrap_or(Cost::Unknown),
            start_now_monthly_income: now_inc_res.get().unwrap_or(Cost::Unknown),
            retake_monthly_income: retake_inc_res.get().unwrap_or(Cost::Unknown),
            attempts: AttemptHistory {
                attempts_sat: parse_attempts(&attempts_sat.get()),
                prior_state_registration: parse_yes_no(&prior_state.get()),
                common_general_passed: parse_yes_no(&common_general.get()),
            },
        };
        compare(&input)
    });

    let active_tab = expect_context::<RwSignal<Tab>>();

    view! {
        <section aria-labelledby="retake-title">
            <crate::SectionHead num="05" crumb="Retake aid" title="Retake decision aid" id="retake-title" />
            <p class="group__note">
                "Compare starting an alternative route now against waiting to retake G.C.E. (A/L). Preparation expenses and monthly income forgone stay on separate lines so nothing is double-counted, and blank fields stay unknown."
            </p>

            <div class="layout-split retake__layout">
                <aside class="sticky">
                    <form class="leaf form" aria-label="Retake assumptions" on:submit=|ev| ev.prevent_default()>
                        <div class="retake__form-head">
                            <strong>"Your figures"</strong>
                            <div class="retake__quick-actions">
                                <button type="button" class="button button--quiet" on:click=fill_example>
                                    "Try example"
                                </button>
                                <button type="button" class="button button--quiet" on:click=clear_all>
                                    "Clear"
                                </button>
                            </div>
                        </div>

                        <div class="field">
                            <label for="retake-attempts">"G.C.E. (A/L) attempts already completed"</label>
                            <select
                                id="retake-attempts"
                                class="select"
                                prop:value=attempts_sat
                                on:change=move |ev| attempts_sat.set(event_target_value(&ev))
                            >
                                <option value="">"Select attempts completed..."</option>
                                <option value="0">"0 — first time sitting"</option>
                                <option value="1">"1 attempt completed"</option>
                                <option value="2">"2 attempts completed"</option>
                                <option value="3">"3 attempts completed (UGC cap reached)"</option>
                                <option value="4">"4 or more attempts completed"</option>
                            </select>
                        </div>

                        <div class="field">
                            <label for="retake-prior-state">"Registered in a free state university / 3-year diploma?"</label>
                            <select
                                id="retake-prior-state"
                                class="select"
                                prop:value=prior_state
                                on:change=move |ev| prior_state.set(event_target_value(&ev))
                            >
                                <option value="">"Unknown / prefer not to answer..."</option>
                                <option value="no">"No — never registered as an internal state student"</option>
                                <option value="yes">"Yes — registered internally (state degree / 3-yr diploma)"</option>
                            </select>
                            <span class="hint">"UGC Section 1.7 (2)–(6): internal free-education registrants cannot re-enter."</span>
                        </div>

                        <div class="field">
                            <label for="retake-cgt">"Common General Paper (>= 30%)"</label>
                            <select
                                id="retake-cgt"
                                class="select"
                                prop:value=common_general
                                on:change=move |ev| common_general.set(event_target_value(&ev))
                            >
                                <option value="">"Not checked yet"</option>
                                <option value="yes">"Obtained 30% or more"</option>
                                <option value="no">"Below 30% or not sat yet"</option>
                            </select>
                        </div>

                        <div class="field">
                            <label for="retake-wait">"Months waiting to retake & enter next intake"</label>
                            <input
                                id="retake-wait"
                                class="input figure"
                                type="text"
                                inputmode="numeric"
                                placeholder="e.g. 12"
                                prop:value=wait_months
                                aria-invalid=move || wait_res.get().is_err().then_some("true")
                                on:input=move |ev| wait_months.set(event_target_value(&ev))
                            />
                            {move || wait_res.get().err().map(|e| view! { <span class="error">{e}</span> })}
                        </div>

                        <div class="field">
                            <label for="retake-prep-upfront">"One-off retake prep cost (LKR)"</label>
                            <input
                                id="retake-prep-upfront"
                                class="input figure"
                                type="text"
                                inputmode="numeric"
                                placeholder="Exam fee, past papers, books"
                                prop:value=prep_upfront
                                aria-invalid=move || upfront_res.get().is_err().then_some("true")
                                on:input=move |ev| prep_upfront.set(event_target_value(&ev))
                            />
                            {move || upfront_res.get().err().map(|e| view! { <span class="error">{e}</span> })}
                        </div>

                        <div class="field">
                            <label for="retake-prep-monthly">"Monthly retake tuition & study travel (LKR)"</label>
                            <input
                                id="retake-prep-monthly"
                                class="input figure"
                                type="text"
                                inputmode="numeric"
                                placeholder="e.g. 12,000"
                                prop:value=prep_monthly
                                aria-invalid=move || monthly_res.get().is_err().then_some("true")
                                on:input=move |ev| prep_monthly.set(event_target_value(&ev))
                            />
                            {move || monthly_res.get().err().map(|e| view! { <span class="error">{e}</span> })}
                        </div>

                        <div class="field">
                            <label for="retake-now-income">"Monthly earnings if starting a route / working now (LKR)"</label>
                            <input
                                id="retake-now-income"
                                class="input figure"
                                type="text"
                                inputmode="numeric"
                                placeholder="e.g. 35,000 or 0 if full-time study"
                                prop:value=start_now_income
                                aria-invalid=move || now_inc_res.get().is_err().then_some("true")
                                on:input=move |ev| start_now_income.set(event_target_value(&ev))
                            />
                            {move || now_inc_res.get().err().map(|e| view! { <span class="error">{e}</span> })}
                        </div>

                        <div class="field">
                            <label for="retake-wait-income">"Monthly earnings while studying for retake (LKR)"</label>
                            <input
                                id="retake-wait-income"
                                class="input figure"
                                type="text"
                                inputmode="numeric"
                                placeholder="e.g. 0 if full-time prep"
                                prop:value=retake_income
                                aria-invalid=move || retake_inc_res.get().is_err().then_some("true")
                                on:input=move |ev| retake_income.set(event_target_value(&ev))
                            />
                            {move || retake_inc_res.get().err().map(|e| view! { <span class="error">{e}</span> })}
                        </div>

                        <div class="field">
                            <label for="retake-route-total">"Alternative route total tuition (optional, LKR)"</label>
                            <input
                                id="retake-route-total"
                                class="input figure"
                                type="text"
                                inputmode="numeric"
                                placeholder="Leave blank if unknown"
                                prop:value=route_total
                                aria-invalid=move || route_res.get().is_err().then_some("true")
                                on:input=move |ev| route_total.set(event_target_value(&ev))
                            />
                            {move || route_res.get().err().map(|e| view! { <span class="error">{e}</span> })}
                        </div>
                    </form>
                </aside>

                <div class="retake__results">
                    <div class="leaf preview-card">
                        <div class="art-frame">
                            <artwork::RetakeArt />
                        </div>
                        <div class="preview-card__body">
                            {move || {
                                let cmp = comparison.get();
                                let (cls, icon, text) = format_ugc_status(&cmp.ugc_status);
                                let cgt_line = match cmp.common_general {
                                    CommonGeneralStatus::Passed => {
                                        "Common General Paper requirement (>= 30%): marked passed."
                                    }
                                    CommonGeneralStatus::RequiredWithinThreeAttempts => {
                                        "Common General Paper (< 30%): you must obtain at least 30% within the 3 allowed attempts to register for state university (UGC Section 1.2(b))."
                                    }
                                    CommonGeneralStatus::Unknown => {
                                        "Common General Paper check not set (30% minimum required within 3 attempts)."
                                    }
                                };
                                view! {
                                    <span class=cls>
                                        <Icon name=icon />
                                        {text}
                                    </span>
                                    <p>
                                        "Official rule (UGC Handbook 2025/26 Section 1.2 & 1.7): eligibility requires at least 'S' grades in three approved subjects in one sitting within three attempts. Once you sit more than three times, both future and previous results become ineligible for UGC free state university admission."
                                    </p>
                                    <p class="group__note">{cgt_line}</p>
                                    <a href=handbook_url.clone() target="_blank" rel="noopener noreferrer">
                                        <Icon name="icon-external" />
                                        " Read UGC Handbook 2025/26 rules"
                                    </a>
                                }
                            }}
                        </div>
                    </div>

                    <div class="retake__grid">
                        <article class="leaf retake__card" aria-labelledby="opt-now-title">
                            <header class="retake__card-head">
                                <span class="badge badge--meets">
                                    <Icon name="icon-pathway" />
                                    "Option A"
                                </span>
                                <h3 id="opt-now-title">"Start an alternative route now"</h3>
                            </header>
                            <dl class="compare__facts">
                                <dt>"Wait before starting"</dt>
                                <dd class="figure">"0 months"</dd>
                                <dt>"Route tuition (direct cost)"</dt>
                                <dd class="figure">
                                    {move || match comparison.get().route_direct_total {
                                        Cost::Known { lkr, .. } => format!("Rs {} (Your figure)", fmt_lkr(i64::from(lkr))),
                                        Cost::Unknown => "Unknown (unpublished or blank)".to_string(),
                                    }}
                                </dd>
                                <dt>"Monthly income while active"</dt>
                                <dd class="figure">
                                    {move || match now_inc_res.get().unwrap_or(Cost::Unknown) {
                                        Cost::Known { lkr, .. } => format!("Rs {} / mo", fmt_lkr(i64::from(lkr))),
                                        Cost::Unknown => "Unknown".to_string(),
                                    }}
                                </dd>
                            </dl>
                            <p class="group__note">
                                "Starting SLIATE, vocational training, OUSL, BIT external, or a non-state degree avoids a year of waiting. Check UGC Section 1.7 before registering for any state-funded full-time programme if you still plan to re-apply under UGC."
                            </p>
                            <div class="plan__actions">
                                <button type="button" class="button" on:click=move |_| focus_tab(Tab::Routes, "area")>
                                    <Icon name="icon-pathway" />
                                    " Compare alternative routes"
                                </button>
                                <button type="button" class="button button--quiet" on:click=move |_| active_tab.set(Tab::Budget)>
                                    <Icon name="icon-wallet" />
                                    " Plan monthly cash flow"
                                </button>
                            </div>
                        </article>

                        <article class="leaf retake__card" aria-labelledby="opt-retake-title">
                            <header class="retake__card-head">
                                <span class="badge badge--conditional">
                                    <Icon name="icon-retake" />
                                    "Option B"
                                </span>
                                <h3 id="opt-retake-title">"Wait & retake G.C.E. (A/L)"</h3>
                            </header>
                            {move || {
                                let cmp = comparison.get();
                                let prep_line = match &cmp.prep_direct_cost {
                                    DirectPrepCost::Known { lkr, .. } => {
                                        format!("Rs {} (out-of-pocket prep only)", fmt_lkr(*lkr as i64))
                                    }
                                    DirectPrepCost::Unknown { missing } => {
                                        format!("Unknown (enter: {})", join_missing_costs(missing))
                                    }
                                };
                                let (inc_text, inc_cls, inc_icon) = format_income_summary(&cmp.income_forgone);
                                let wait_text = match cmp.wait_months {
                                    Some(m) => format!("{m} month(s)"),
                                    None => "Unknown".to_string(),
                                };
                                view! {
                                    <dl class="compare__facts">
                                        <dt>"Wait & prep horizon"</dt>
                                        <dd class="figure">{wait_text}</dd>
                                        <dt>"Direct preparation cost"</dt>
                                        <dd class="figure">{prep_line}</dd>
                                        <dt>"Monthly income forgone (separate)"</dt>
                                        <dd class="figure">
                                            <span class=inc_cls>
                                                <Icon name=inc_icon />
                                                {inc_text}
                                            </span>
                                        </dd>
                                    </dl>
                                    <p class="group__note">
                                        "Retaking offers another chance at free UGC university entry if within 3 attempts, but cut-off Z-scores vary year to year and are not predictable. Always hold an alternative backup route open."
                                    </p>
                                }
                            }}
                        </article>
                    </div>

                    <div class="notice" role="note">
                        <Icon name="i-info" />
                        <p>
                            <strong>"Keep a backup route open."</strong>
                            " Even if you plan to retake A/L, check eligible alternative programmes now so you do not miss annual intake windows if Z-score cut-offs shift."
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unipath_core::cashflow::By;

    #[test]
    fn formats_positive_zero_and_negative_income_forgone_distinctly() {
        let (pos_txt, pos_cls, _) = format_income_summary(&IncomeForgone::Known {
            monthly_forgone_lkr: 35_000,
            total_forgone_lkr: 420_000,
            months: 12,
            by: By::Student,
        });
        assert!(pos_txt.contains("Forgoes Rs 35,000 / month"));
        assert!(pos_txt.contains("Rs 420,000 over 12 month(s)"));
        assert_eq!(pos_cls, "badge badge--below");

        let (zero_txt, zero_cls, _) = format_income_summary(&IncomeForgone::Known {
            monthly_forgone_lkr: 0,
            total_forgone_lkr: 0,
            months: 6,
            by: By::Student,
        });
        assert!(zero_txt.contains("Rs 0 / month difference"));
        assert_eq!(zero_cls, "badge badge--nqc");

        let (neg_txt, neg_cls, _) = format_income_summary(&IncomeForgone::Known {
            monthly_forgone_lkr: -20_000,
            total_forgone_lkr: -160_000,
            months: 8,
            by: By::Student,
        });
        assert!(neg_txt.contains("Retake path earns Rs 20,000 / month more"));
        assert!(neg_txt.contains("+Rs 160,000 over 8 month(s)"));
        assert_eq!(neg_cls, "badge badge--meets");
    }

    #[test]
    fn formats_incomplete_and_three_attempt_ugc_statuses() {
        let (cls_unk, _, txt_unk) = format_ugc_status(&UgcAttemptStatus::Unknown {
            missing: vec![MissingAttemptField::AttemptsSatSoFar],
        });
        assert_eq!(cls_unk, "badge badge--unknown");
        assert!(txt_unk.contains("completed G.C.E. A/L attempts"));

        let (cls_three, _, txt_three) =
            format_ugc_status(&UgcAttemptStatus::ThreeAttemptsUsedWarning);
        assert_eq!(cls_three, "badge badge--conditional");
        assert!(txt_three.contains("cancels UGC eligibility on previous results"));
    }
}
