//! "Can you afford it?": the student's own figures run through
//! `unipath_core::cashflow`. Fees are not in the data yet, so every figure
//! here is the student's, labelled as theirs, and never leaves the page.

use leptos::prelude::*;
use unipath_core::cashflow::{Cost, CostUnknown, Ledger, Line, Plan, StepCost, WhatIf, ledger};
use unipath_core::change::{BudgetFix, budget_fix};

use crate::Icon;
use crate::share::State;

/// Largest rupee figure accepted in one field.
const MAX_LKR: u32 = 100_000_000;
/// Longest plan in months (ten years).
const MAX_MONTHS: u32 = 120;

const NOT_A_NUMBER: &str = "Enter whole rupees, for example 24,000.";
const TOO_BIG: &str = "That is more than Rs 100,000,000.";

/// Blank is `None` (not known), never zero. Commas, spaces and "Rs" are allowed.
pub(crate) fn parse_lkr(text: &str) -> Result<Option<u32>, &'static str> {
    let t = text.trim();
    let t = t
        .strip_prefix("Rs.")
        .or_else(|| t.strip_prefix("Rs"))
        .unwrap_or(t);
    let digits: String = t.chars().filter(|c| *c != ',' && *c != ' ').collect();
    if digits.is_empty() {
        return Ok(None);
    }
    if !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(NOT_A_NUMBER);
    }
    match digits.parse::<u64>() {
        Ok(n) if n <= u64::from(MAX_LKR) => Ok(u32::try_from(n).ok()),
        _ => Err(TOO_BIG),
    }
}

pub(crate) fn parse_months(text: &str) -> Result<Option<u32>, &'static str> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    match t.parse::<u32>() {
        Ok(n) if n <= MAX_MONTHS => Ok(Some(n)),
        Ok(_) => Err("At most 120 months."),
        Err(_) => Err("Enter whole months, for example 24."),
    }
}

/// "24,000", "−6,000" (with a true minus sign).
pub(crate) fn fmt_lkr(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("\u{2212}{out}") } else { out }
}

fn line_name(l: Line) -> &'static str {
    match l {
        Line::Upfront(_) => "upfront course cost",
        Line::MonthlyFee(_) => "course fee per month",
        Line::Living => "living cost per month",
        Line::Travel => "travel per month",
    }
}

fn unknown_text(u: &CostUnknown) -> String {
    let names: Vec<&str> = u.lines.iter().map(|l| line_name(*l)).collect();
    format!(
        "Not entered: {}. No total is shown until every cost is known. Enter 0 for a cost you do not have.",
        names.join(", ")
    )
}

/// Badge for a shortfall. Colour is never the only signal.
/// The minimum change to the monthly budget, in words. Never a guess when a
/// cost is unknown.
fn budget_fix_text(fix: BudgetFix) -> Option<String> {
    match fix {
        BudgetFix::Enough => None,
        BudgetFix::RaiseTo(n) => Some(format!(
            "Setting aside Rs {} a month would keep your balance at zero or above.",
            fmt_lkr(i64::from(n))
        )),
        BudgetFix::NotByBudget => Some(
            "The upfront cost is more than your savings, so no monthly figure fixes this on its own. You need more savings before you start."
                .to_string(),
        ),
        BudgetFix::CostUnknown => Some(
            "A cost is unknown, so the monthly figure you would need cannot be worked out yet."
                .to_string(),
        ),
    }
}

fn shortfall_badge(shortfall: u64) -> (&'static str, &'static str, String) {
    if shortfall == 0 {
        (
            "badge badge--meets",
            "i-check",
            "Never below zero".to_string(),
        )
    } else {
        (
            "badge badge--below",
            "i-down",
            format!("Short by Rs {}", fmt_lkr(shortfall as i64)),
        )
    }
}

/// The what-if columns, base first.
const WHAT_IFS: [(&str, WhatIf); 5] = [
    ("Your plan", WhatIf::BASE),
    (
        "2 months late",
        WhatIf {
            delay_months: 2,
            price_rise_pct: 0,
            travel_rise_pct: 0,
        },
    ),
    (
        "6 months late",
        WhatIf {
            delay_months: 6,
            price_rise_pct: 0,
            travel_rise_pct: 0,
        },
    ),
    (
        "Prices +10%",
        WhatIf {
            delay_months: 0,
            price_rise_pct: 10,
            travel_rise_pct: 0,
        },
    ),
    ("Stress: travel +40% and 6 months late", WhatIf::STRESS),
];

/// Chart geometry in a 100 × 40 box: polyline points and the zero line's y.
fn chart(balances: &[i64]) -> (String, f64) {
    const W: f64 = 100.0;
    const H: f64 = 40.0;
    let hi = balances.iter().copied().max().unwrap_or(0).max(0) as f64;
    let lo = balances.iter().copied().min().unwrap_or(0).min(0) as f64;
    let span = if hi > lo { hi - lo } else { 1.0 };
    let y = |v: f64| H - (v - lo) / span * H;
    let step = if balances.len() > 1 {
        W / (balances.len() - 1) as f64
    } else {
        0.0
    };
    let points: Vec<String> = balances
        .iter()
        .enumerate()
        .map(|(i, b)| format!("{:.2},{:.2}", i as f64 * step, y(*b as f64)))
        .collect();
    (points.join(" "), y(0.0))
}

struct Inputs {
    savings: Option<u32>,
    budget: Option<u32>,
    months: Option<u32>,
    plan: Plan,
}

#[component]
pub fn CashFlowPanel() -> impl IntoView {
    // (id, label, hint)
    let money: [(&'static str, &'static str, &'static str); 6] = [
        (
            "cf-savings",
            "Savings you have now",
            "Money ready for study.",
        ),
        (
            "cf-budget",
            "Money you can set aside each month",
            "From family, work or a scholarship.",
        ),
        (
            "cf-upfront",
            "Upfront course cost",
            "Registration and first payment.",
        ),
        (
            "cf-fee",
            "Course fee per month",
            "Enter 0 if the course is free.",
        ),
        (
            "cf-living",
            "Living cost per month",
            "Food, boarding, books. Not travel.",
        ),
        (
            "cf-travel",
            "Travel per month",
            "Bus, train or fuel. Its own line.",
        ),
    ];
    // Kept with the rest of the page's inputs so a share link can carry them.
    let texts = expect_context::<State>().cash;
    let errors = move || -> [Option<&'static str>; 7] {
        std::array::from_fn(|i| {
            let t = texts[i].get();
            if i == 6 {
                parse_months(&t).err()
            } else {
                parse_lkr(&t).err()
            }
        })
    };
    let inputs = move || -> Option<Inputs> {
        let v: Vec<Option<u32>> = (0..6)
            .map(|i| parse_lkr(&texts[i].get()))
            .collect::<Result<_, _>>()
            .ok()?;
        let months = parse_months(&texts[6].get()).ok()?;
        let cost = |o: Option<u32>| o.map_or(Cost::Unknown, Cost::student);
        Some(Inputs {
            savings: v[0],
            budget: v[1],
            months,
            plan: Plan {
                savings: v[0].unwrap_or(0),
                monthly_budget: v[1].unwrap_or(0),
                steps: vec![StepCost {
                    start: 0,
                    months: months.unwrap_or(0),
                    upfront: cost(v[2]),
                    monthly_fee: cost(v[3]),
                }],
                living: cost(v[4]),
                travel: cost(v[5]),
            },
        })
    };

    let field = move |i: usize, id: &'static str, label: &'static str, hint: &'static str| {
        let hint_id = format!("{id}-hint");
        let err_id = format!("{id}-error");
        let described = format!("{hint_id} {err_id}");
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <input
                    class="input figure"
                    id=id
                    inputmode="numeric"
                    autocomplete="off"
                    placeholder=if i == 6 { "24" } else { "Rs" }
                    aria-invalid=move || errors()[i].is_some().to_string()
                    aria-describedby=described
                    prop:value=move || texts[i].get()
                    on:input:target=move |ev| texts[i].set(ev.target().value())
                />
                <span class="hint" id=hint_id>{hint}</span>
                <span class="error" id=err_id>{move || errors()[i]}</span>
            </div>
        }
    };

    view! {
        <figure class="leaf photo-card photo-card--inline">
            <img class="card-photo" src="/assets/planning-desk.webp" width="720" height="432" loading="lazy" decoding="async" alt="A calculator, pen, and financial report on a wooden desk" />
            <figcaption class="photo-card__body">
                <strong>"Monthly cash-flow passbook"</strong>
                <span class="hint">"Track upfront deposits, monthly living, and travel separately to spot shortfalls before you commit. "</span>
                <a href="/photography/">"Photography credits"</a>
            </figcaption>
        </figure>
        <section class="cashflow" aria-labelledby="cashflow-title">
            <crate::SectionHead num="03" crumb="Cash flow" title="Can you afford it?" id="cashflow-title" />
            <p class="group__note">
                "Fees are not in our data yet, so every figure here is yours. Leave a cost blank if you do not know it: it stays unknown, never zero. Nothing you type leaves this device."
            </p>
            <div class="leaf cashflow__form">
                <div class="cashflow__grid">
                    {money
                        .into_iter()
                        .enumerate()
                        .map(|(i, (id, label, hint))| field(i, id, label, hint))
                        .collect_view()}
                    {field(6, "cf-months", "Months of study", "For example 24 for a two-year diploma.")}
                </div>
            </div>
            <div aria-live="polite">
                {move || {
                    let Some(inp) = inputs() else {
                        return view! { <p class="hint">"Fix the figures marked above."</p> }
                            .into_any();
                    };
                    if inp.savings.is_none() || inp.budget.is_none() || inp.months.is_none() {
                        return view! {
                            <p class="empty">
                                "Enter your savings, the money you can set aside each month and the months of study to see your balance month by month."
                            </p>
                        }
                        .into_any();
                    }
                    match ledger(&inp.plan, WhatIf::BASE) {
                        Err(u) => view! {
                            <p class="summary-line">
                                <span class="badge badge--nqc">
                                    <Icon name="i-nqc" />
                                    "Cost unknown"
                                </span>
                            </p>
                            <p class="hint">{unknown_text(&u)}</p>
                            <p class="hint">{budget_fix_text(BudgetFix::CostUnknown)}</p>
                        }
                        .into_any(),
                        Ok(base) => view! { <Affordability plan=inp.plan base /> }.into_any(),
                    }
                }}
            </div>
        </section>
    }
}

#[component]
fn Affordability(plan: Plan, base: Ledger) -> impl IntoView {
    let (class, icon, words) = shortfall_badge(base.shortfall);
    let balances: Vec<i64> = base.months.iter().map(|m| m.balance).collect();
    let (points, zero) = chart(&balances);
    let rows = base.months.clone();
    let n = rows.len().saturating_sub(1);
    view! {
        <p class="summary-line">
            <span class=class>
                <Icon name=icon />
                {words}
            </span>
            " "
            <span>{format!("Lowest balance Rs {}", fmt_lkr(base.lowest))}</span>
        </p>
        {budget_fix_text(budget_fix(&plan, WhatIf::BASE)).map(|t| view! {
            <p class="fix"><Icon name="i-info" />" "<span>{t}</span></p>
        })}
        {base.student_figures.then(|| view! {
            <p class="stamp cashflow__stamp">"Your figures"</p>
        })}
        <svg class="cashflow__chart" viewBox="0 0 100 40" preserveAspectRatio="none" aria-hidden="true">
            <line class="cashflow__zero" x1="0" x2="100" y1=format!("{zero:.2}") y2=format!("{zero:.2}") />
            <polyline class="cashflow__line" points=points />
        </svg>
        <table class="money">
            <caption class="visually-hidden">"Shortfall under each what if"</caption>
            <thead>
                <tr>
                    <th scope="col">"What if"</th>
                    <th scope="col">"Lowest balance"</th>
                    <th scope="col">"Shortfall"</th>
                </tr>
            </thead>
            <tbody>
                {WHAT_IFS
                    .into_iter()
                    .map(|(name, w)| {
                        let (lowest, short) = match ledger(&plan, w) {
                            Ok(l) => (fmt_lkr(l.lowest), fmt_lkr(l.shortfall as i64)),
                            Err(_) => ("unknown".to_string(), "unknown".to_string()),
                        };
                        view! {
                            <tr>
                                <th scope="row">{name}</th>
                                <td class="figure">{lowest}</td>
                                <td class="figure">{short}</td>
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
        <p class="hint">
            "Delays add months to the end of the course. Prices +10% raises course fees and living costs; travel has its own line. Amounts in rupees, rounded up."
        </p>
        <details class="why">
            <summary>{format!("Month by month ({n} months)")}</summary>
            <div class="money__scroll">
                <table class="money">
                    <thead>
                        <tr>
                            <th scope="col">"Month"</th>
                            <th scope="col">"In"</th>
                            <th scope="col">"Course"</th>
                            <th scope="col">"Living"</th>
                            <th scope="col">"Travel"</th>
                            <th scope="col">"Balance"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {rows
                            .into_iter()
                            .map(|m| {
                                let below = m.balance < 0;
                                view! {
                                    <tr>
                                        <th scope="row">
                                            {if m.month == 0 { "Start".to_string() } else { m.month.to_string() }}
                                        </th>
                                        <td class="figure">{fmt_lkr(m.income as i64)}</td>
                                        <td class="figure">{fmt_lkr(m.course as i64)}</td>
                                        <td class="figure">{fmt_lkr(m.living as i64)}</td>
                                        <td class="figure">{fmt_lkr(m.travel as i64)}</td>
                                        <td class="figure" class:diff--below=below>
                                            {fmt_lkr(m.balance)}
                                            {below.then(|| view! { <span class="visually-hidden">" (below zero)"</span> })}
                                        </td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
            </div>
        </details>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_is_unknown_not_zero() {
        assert_eq!(parse_lkr(""), Ok(None));
        assert_eq!(parse_lkr("  "), Ok(None));
        assert_eq!(parse_lkr("0"), Ok(Some(0)));
        assert_eq!(parse_lkr("Rs 24,000"), Ok(Some(24_000)));
        assert_eq!(parse_lkr("Rs.1 500"), Ok(Some(1_500)));
        assert_eq!(parse_lkr("-5"), Err(NOT_A_NUMBER));
        assert_eq!(parse_lkr("12.5"), Err(NOT_A_NUMBER));
        assert_eq!(parse_lkr("100000001"), Err(TOO_BIG));
        assert_eq!(parse_lkr("99999999999999999999999"), Err(TOO_BIG));
        assert_eq!(parse_months("24"), Ok(Some(24)));
        assert!(parse_months("121").is_err());
        assert_eq!(parse_months(""), Ok(None));
    }

    #[test]
    fn rupees_have_commas_and_a_true_minus() {
        assert_eq!(fmt_lkr(0), "0");
        assert_eq!(fmt_lkr(999), "999");
        assert_eq!(fmt_lkr(24_000), "24,000");
        assert_eq!(fmt_lkr(-6_000), "\u{2212}6,000");
        assert_eq!(fmt_lkr(1_234_567), "1,234,567");
    }

    #[test]
    fn unknown_names_the_lines_and_shows_no_total() {
        let t = unknown_text(&CostUnknown {
            lines: vec![Line::MonthlyFee(0), Line::Travel],
        });
        assert!(t.starts_with("Not entered: course fee per month, travel per month."));
        assert!(t.contains("No total"));
    }

    #[test]
    fn budget_fix_text_names_the_monthly_figure() {
        assert_eq!(budget_fix_text(BudgetFix::Enough), None);
        assert_eq!(
            budget_fix_text(BudgetFix::RaiseTo(7_500)).as_deref(),
            Some("Setting aside Rs 7,500 a month would keep your balance at zero or above.")
        );
        assert!(
            budget_fix_text(BudgetFix::NotByBudget)
                .is_some_and(|t| t.contains("upfront cost is more than your savings"))
        );
        assert!(budget_fix_text(BudgetFix::CostUnknown).is_some_and(|t| t.contains("unknown")));
    }

    #[test]
    fn shortfall_badge_uses_words_and_icon() {
        assert_eq!(shortfall_badge(0).1, "i-check");
        let (class, icon, words) = shortfall_badge(6_000);
        assert_eq!(
            (class, icon, words.as_str()),
            ("badge badge--below", "i-down", "Short by Rs 6,000")
        );
    }

    #[test]
    fn stress_column_is_the_core_preset() {
        assert_eq!(WHAT_IFS[0].1, WhatIf::BASE);
        assert_eq!(WHAT_IFS[4].1, WhatIf::STRESS);
        assert_eq!(WHAT_IFS[2].1, WhatIf::delay(6));
        assert_eq!(WHAT_IFS[3].1, WhatIf::price_rise(10));
    }

    #[test]
    fn chart_puts_zero_inside_the_box() {
        let (points, zero) = chart(&[-6_000, 0, 6_000]);
        assert_eq!(points, "0.00,40.00 50.00,20.00 100.00,0.00");
        assert_eq!(zero, 20.0);
        let (points, zero) = chart(&[5]);
        assert_eq!(points, "0.00,0.00");
        assert_eq!(zero, 40.0);
    }
}
