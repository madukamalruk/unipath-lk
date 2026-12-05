//! Alternative routes: programmes outside the UGC intake and the progressions
//! their providers state. Search runs in `unipath_core::routes`; this module
//! only labels and draws the result. Nothing about the student leaves the page.

use leptos::prelude::*;
use unipath_core::requirements::AlResults;
use unipath_core::routes::{Route, StepStatus, Student, UnknownWhy, Via, find_routes};
use unipath_core::streams::Stream;
use unipath_core::text::long_date;

use crate::Icon;
use crate::programmes_data::{self, ProgrammeCatalog};

const PROGRAMMES_JSON: &str = include_str!("../../../data/curated/programmes/programmes-2026.json");

pub fn embedded() -> Result<ProgrammeCatalog, String> {
    programmes_data::parse(PROGRAMMES_JSON).map_err(|e| e.join("; "))
}

/// Badge class, icon and words for one step. Colour is never the only signal.
fn step_badge(status: StepStatus, via: Via) -> (&'static str, &'static str, &'static str) {
    match (status, via) {
        (StepStatus::Pass, Via::Progression(_)) => {
            ("badge badge--meets", "i-check", "Stated next step")
        }
        (StepStatus::Pass, Via::Direct) => ("badge badge--meets", "i-check", "Entry rule met"),
        (StepStatus::Fail, _) => ("badge badge--below", "i-down", "Entry rule not met"),
        (StepStatus::Unknown(UnknownWhy::RuleNotEncoded), _) => {
            ("badge badge--nqc", "i-nqc", "Entry rule not checked here")
        }
        (StepStatus::Unknown(UnknownWhy::StreamNotGiven), _) => {
            ("badge badge--nqc", "i-nqc", "Stream not entered")
        }
        (StepStatus::Unknown(UnknownWhy::SubjectsNotGiven), _) => {
            ("badge badge--nqc", "i-nqc", "Subjects not entered")
        }
    }
}

/// Whole-route badge: the worst step decides.
fn route_badge(status: StepStatus) -> (&'static str, &'static str, &'static str) {
    match status {
        StepStatus::Pass => ("badge badge--meets", "i-check", "Entry rules met"),
        StepStatus::Fail => ("badge badge--below", "i-down", "An entry rule is not met"),
        StepStatus::Unknown(_) => ("badge badge--nqc", "i-nqc", "Partly unknown"),
    }
}

/// "Open 3 · unknown 2 · not met 1", in that order.
fn tally(routes: &[Route]) -> String {
    let mut n = [0usize; 3];
    for r in routes {
        n[match r.status() {
            StepStatus::Pass => 0,
            StepStatus::Unknown(_) => 1,
            StepStatus::Fail => 2,
        }] += 1;
    }
    format!("{} met · {} partly unknown · {} not met", n[0], n[1], n[2])
}

fn source_text(page: Option<u16>, checked_on: &str) -> String {
    match page {
        Some(p) => format!(
            "Official source, page {p} · checked {}",
            long_date(checked_on)
        ),
        None => format!("Official source · checked {}", long_date(checked_on)),
    }
}

/// PDF sources open at the cited page.
fn source_href(url: &str, page: Option<u16>) -> String {
    match page {
        Some(p) if url.to_ascii_lowercase().ends_with(".pdf") => format!("{url}#page={p}"),
        _ => url.to_string(),
    }
}

#[component]
pub fn RoutesPanel(
    catalog: &'static ProgrammeCatalog,
    /// Stream and subjects from the checker, once the student has entered them.
    student: Signal<(Option<Stream>, Option<AlResults>)>,
) -> impl IntoView {
    let area = RwSignal::new(
        catalog
            .areas
            .first()
            .map(|(id, _)| id.clone())
            .unwrap_or_default(),
    );
    let routes = move || {
        let (stream, results) = student.get();
        let s = Student {
            stream,
            results: results.as_ref(),
        };
        find_routes(&catalog.programmes, &catalog.progressions, &s, &area.get())
    };
    let context = move || match student.get() {
        (Some(stream), Some(_)) => format!(
            "Checked against your stream ({}) and A/L subjects.",
            stream.name()
        ),
        (Some(stream), None) => format!(
            "Checked against your stream ({}). Add your A/L subjects above to check grade rules.",
            stream.name()
        ),
        _ => "Enter your details above to check entry rules. Until then they show as unknown."
            .to_string(),
    };
    view! {
        <section class="routes" aria-labelledby="routes-title">
            <h2 class="section-title" id="routes-title">"Other routes"</h2>
            <p class="group__note">
                "Diplomas, Open University, external and private degrees, with the next steps their providers state. Entry rules come from each provider's official page."
            </p>
            <div class="field routes__area">
                <label for="route-area">"Area of study"</label>
                <select
                    class="select"
                    id="route-area"
                    on:change:target=move |ev| area.set(ev.target().value())
                >
                    {catalog
                        .areas
                        .iter()
                        .map(|(id, name)| view! { <option value=id.clone()>{name.clone()}</option> })
                        .collect_view()}
                </select>
            </div>
            <div aria-live="polite">
                {move || {
                    let found = routes();
                    view! {
                        <p class="summary-line">
                            <strong>{format!("{} routes", found.len())}</strong>
                            {format!(" · {}", tally(&found))}
                        </p>
                        <p class="hint">{context()}</p>
                        <div class="routes__list">
                            {found
                                .into_iter()
                                .enumerate()
                                .map(|(i, r)| view! { <RouteCard catalog route=r n=i + 1 /> })
                                .collect_view()}
                        </div>
                    }
                }}
            </div>
            <div class="notice notice--spaced" role="note">
                <Icon name="i-info" />
                <p>
                    <strong>"Entry rules only."</strong>
                    " Fees and application dates are not collected yet, and O/L results, tests and interviews are not checked. A next step is shown only where the provider states it. Check with the provider before you apply."
                </p>
            </div>
        </section>
    }
}

#[component]
fn RouteCard(catalog: &'static ProgrammeCatalog, route: Route, n: usize) -> impl IntoView {
    let (class, icon, words) = route_badge(route.status());
    let last = route.steps.last().map(|s| s.programme).unwrap_or(0);
    let title = catalog.info[last].name.clone();
    let sub = match route.steps.len() {
        1 => format!("{} · direct entry", catalog.info[last].provider),
        k => format!("{} · {k} steps", catalog.info[last].provider),
    };
    let id = format!("route-{n}");
    let labelled_by = id.clone();
    let steps = route.steps.clone();
    view! {
        <article class="leaf route" aria-labelledby=labelled_by>
            <div class="route__head">
                <div>
                    <h3 id=id>{title}</h3>
                    <p class="route__sub">{sub}</p>
                </div>
                <span class=class>
                    <Icon name=icon />
                    {words}
                </span>
            </div>
            <ol class="steps">
                {steps
                    .into_iter()
                    .enumerate()
                    .map(|(k, step)| {
                        let info = &catalog.info[step.programme];
                        let (class, icon, words) = step_badge(step.status, step.via);
                        let how = match step.via {
                            Via::Direct => {
                                let entry = view! { <p>{info.entry_text.clone()}</p> };
                                let also = info.also.clone();
                                view! {
                                    {entry}
                                    {(!also.is_empty()).then(|| view! {
                                        <p>"Also (not checked here):"</p>
                                        <ul>{also.into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul>
                                    })}
                                    <p>
                                        <a href=source_href(&info.source_url, info.source_page) rel="noopener">
                                            {source_text(info.source_page, &info.checked_on)}
                                        </a>
                                    </p>
                                }
                                .into_any()
                            }
                            Via::Progression(p) => {
                                let l = &catalog.progression_info[p];
                                let conditions = l.conditions.clone();
                                view! {
                                    <p>{format!("After step {k}: {}", l.statement)}</p>
                                    {(!conditions.is_empty()).then(|| view! {
                                        <p>"Conditions (not checked here):"</p>
                                        <ul>{conditions.into_iter().map(|c| view! { <li>{c}</li> }).collect_view()}</ul>
                                    })}
                                    <p>
                                        <a href=source_href(&l.source_url, l.source_page) rel="noopener">
                                            {source_text(l.source_page, &l.checked_on)}
                                        </a>
                                    </p>
                                }
                                .into_any()
                            }
                        };
                        let meta = format!(
                            "{} · {} · {}",
                            info.provider, info.duration, info.mode
                        );
                        view! {
                            <li>
                                <span class="step-dot" aria-hidden="true">{k + 1}</span>
                                <div>
                                    <p class="step__title">
                                        <span class="visually-hidden">{format!("Step {}: ", k + 1)}</span>
                                        {info.name.clone()}
                                    </p>
                                    <p class="step__meta">
                                        <span class=class>
                                            <Icon name=icon />
                                            {words}
                                        </span>
                                        <span>{meta}</span>
                                    </p>
                                    <details class="why">
                                        <summary>"Entry and source"</summary>
                                        <div class="why__body">{how}</div>
                                    </details>
                                </div>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </article>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_programmes_parse() {
        let c = embedded().expect("programmes");
        assert!(c.programmes.len() >= 25);
        assert!(!c.areas.is_empty());
    }

    #[test]
    fn unknown_is_never_shown_as_met_or_not_met() {
        for why in [
            UnknownWhy::RuleNotEncoded,
            UnknownWhy::StreamNotGiven,
            UnknownWhy::SubjectsNotGiven,
        ] {
            let (class, icon, _) = step_badge(StepStatus::Unknown(why), Via::Direct);
            assert_eq!((class, icon), ("badge badge--nqc", "i-nqc"));
        }
        assert_eq!(route_badge(StepStatus::Fail).1, "i-down");
    }

    #[test]
    fn pdf_sources_open_at_the_page() {
        assert_eq!(
            source_href("https://x.lk/a.pdf", Some(9)),
            "https://x.lk/a.pdf#page=9"
        );
        assert_eq!(source_href("https://x.lk/p", Some(9)), "https://x.lk/p");
        assert_eq!(
            source_href("https://x.lk/a.pdf", None),
            "https://x.lk/a.pdf"
        );
    }
}
