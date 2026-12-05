//! Alternative routes: programmes outside the UGC intake and the progressions
//! their providers state. Search runs in `unipath_core::routes`; this module
//! only labels and draws the result. Nothing about the student leaves the page.

use leptos::prelude::*;
use unipath_core::eligibility::District;
use unipath_core::requirements::{AlResults, Grade};
use unipath_core::routes::{
    Checks, Missing, OlResults, OlRule, Programme, Reach, Route, Step, StepStatus, Student,
    StudyMode, UnknownWhy, Via, find_routes, missing_inputs,
};
use unipath_core::streams::Stream;
use unipath_core::text::long_date;

use crate::Icon;
use crate::programmes_data::{self, ProgrammeCatalog};

const PROGRAMMES_JSON: &str = include_str!("../../../data/curated/programmes/programmes-2026.json");

pub fn embedded() -> Result<ProgrammeCatalog, String> {
    programmes_data::parse(PROGRAMMES_JSON).map_err(|e| e.join("; "))
}

/// Badge class, icon and words for one step. Colour is never the only signal.
/// A failing check is named first; otherwise the first unknown reason.
fn step_badge(step: &Step) -> (&'static str, &'static str, &'static str) {
    match step.status {
        StepStatus::Pass => match step.via {
            Via::Progression(_) => ("badge badge--meets", "i-check", "Stated next step"),
            Via::Direct => ("badge badge--meets", "i-check", "Entry rules met"),
        },
        StepStatus::Fail => ("badge badge--below", "i-down", fail_words(&step.checks)),
        StepStatus::Unknown(why) => ("badge badge--nqc", "i-nqc", unknown_words(why)),
    }
}

fn fail_words(c: &Checks) -> &'static str {
    let fail = Some(StepStatus::Fail);
    if c.entry == StepStatus::Fail {
        "A/L entry rule not met"
    } else if c.ol == fail {
        "O/L condition not met"
    } else if c.mode == fail {
        "Not in a study mode you chose"
    } else {
        "Not taught within your travel range"
    }
}

fn unknown_words(why: UnknownWhy) -> &'static str {
    match why {
        UnknownWhy::RuleNotEncoded => "Entry rule not checked here",
        UnknownWhy::StreamNotGiven => "Stream not entered",
        UnknownWhy::SubjectsNotGiven => "Subjects not entered",
        UnknownWhy::OlNotGiven => "O/L grades not entered",
        UnknownWhy::HomeNotGiven => "District not entered",
        UnknownWhy::ModeNotStated => "Study mode not stated",
        UnknownWhy::PlaceNotStated => "Place of study not stated",
    }
}

/// O/L grades as printed on the certificate: the fail grade is W.
fn ol_letter(g: Grade) -> &'static str {
    match g {
        Grade::F => "W",
        g => g.letter(),
    }
}

fn ol_grade(value: &str) -> Option<Grade> {
    match value {
        "W" => Some(Grade::F),
        v => Grade::from_letter(v).filter(|g| *g != Grade::F),
    }
}

/// "O/L Mathematics S or better, English C or better", or `None` when the
/// source states neither.
fn ol_rule_text(rule: &OlRule) -> Option<String> {
    let parts: Vec<String> = [("Mathematics", rule.maths), ("English", rule.english)]
        .into_iter()
        .filter_map(|(name, g)| g.map(|g| format!("{name} {} or better", ol_letter(g))))
        .collect();
    (!parts.is_empty()).then(|| format!("O/L {}.", parts.join(", ")))
}

fn modes_text(modes: &[StudyMode]) -> String {
    if modes.is_empty() {
        "Study mode: not stated in the source.".to_string()
    } else {
        let names: Vec<&str> = modes.iter().map(|m| m.name()).collect();
        format!("Study mode: {}.", names.join(", "))
    }
}

fn place_text(p: &Programme, page: Option<u16>) -> String {
    if p.modes == [StudyMode::Distance] {
        return "Taught at a distance: no travel to a centre is checked.".to_string();
    }
    if p.districts.is_empty() {
        return "Where it is taught: not stated in the data.".to_string();
    }
    let names: Vec<&str> = p.districts.iter().map(|d| d.name()).collect();
    match page {
        Some(n) => format!("Taught in {} (source page {n}).", names.join(", ")),
        None => format!("Taught in {}.", names.join(", ")),
    }
}

/// The prompt for one missing field: words, the field to focus, button text.
fn prompt(m: Missing, n: usize) -> (String, &'static str, &'static str) {
    let routes = if n == 1 {
        "1 route".to_string()
    } else {
        format!("{n} routes")
    };
    match m {
        Missing::Stream => (
            format!("Choose your stream above and check again to settle {routes}."),
            "stream",
            "Go to stream",
        ),
        Missing::Subjects => (
            format!("Add your A/L subjects and grades above to settle {routes}."),
            "subject-1",
            "Go to subjects",
        ),
        Missing::Ol => (
            format!("Add your O/L Mathematics and English grades to settle {routes}."),
            "ol-maths",
            "Add O/L grades",
        ),
        Missing::Home => (
            format!("Choose your district above to check where {routes} are taught."),
            "district",
            "Go to district",
        ),
    }
}

fn focus(id: &str) {
    use leptos::wasm_bindgen::JsCast;
    if let Some(el) = document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

/// Whole-route badge: the worst step decides.
fn route_badge(status: StepStatus) -> (&'static str, &'static str, &'static str) {
    match status {
        StepStatus::Pass => ("badge badge--meets", "i-check", "Entry rules met"),
        StepStatus::Fail => ("badge badge--below", "i-down", "A rule is not met"),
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

/// What the checker knows once the student has submitted it.
pub type Known = (Option<Stream>, Option<AlResults>, Option<District>);

#[component]
pub fn RoutesPanel(
    catalog: &'static ProgrammeCatalog,
    /// Stream, subjects and district from the checker, once entered.
    student: Signal<Known>,
) -> impl IntoView {
    let area = RwSignal::new(
        catalog
            .areas
            .first()
            .map(|(id, _)| id.clone())
            .unwrap_or_default(),
    );
    // Preferences live only in this panel and apply as they change.
    let ol_maths = RwSignal::new(None::<Grade>);
    let ol_english = RwSignal::new(None::<Grade>);
    let modes = RwSignal::new(Vec::<StudyMode>::new());
    let reach = RwSignal::new(None::<Reach>);
    let routes = move || {
        let (stream, results, home) = student.get();
        let chosen = modes.get();
        let s = Student {
            stream,
            results: results.as_ref(),
            ol: OlResults {
                maths: ol_maths.get(),
                english: ol_english.get(),
            },
            modes: &chosen,
            home,
            reach: reach.get(),
        };
        find_routes(&catalog.programmes, &catalog.progressions, &s, &area.get())
    };
    let context = move || match student.get() {
        (Some(stream), Some(_), _) => format!(
            "Checked against your stream ({}) and A/L subjects.",
            stream.name()
        ),
        (Some(stream), None, _) => format!(
            "Checked against your stream ({}). Add your A/L subjects above to check grade rules.",
            stream.name()
        ),
        _ => "Enter your details above to check entry rules. Until then they show as unknown."
            .to_string(),
    };
    let grade_select = move |id: &'static str,
                             label: &'static str,
                             sig: RwSignal<Option<Grade>>| {
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <select class="select" id=id on:change:target=move |ev| sig.set(ol_grade(&ev.target().value()))>
                    <option value="" selected>"Not entered"</option>
                    {[Grade::A, Grade::B, Grade::C, Grade::S, Grade::F]
                        .into_iter()
                        .map(|g| view! { <option value=ol_letter(g)>{ol_letter(g)}</option> })
                        .collect_view()}
                </select>
            </div>
        }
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
            <fieldset class="leaf prefs">
                <legend>"Narrow the routes "<span class="optional">"(optional)"</span></legend>
                <div class="prefs__grid">
                    {grade_select("ol-maths", "O/L Mathematics", ol_maths)}
                    {grade_select("ol-english", "O/L English", ol_english)}
                    <div class="field">
                        <label for="reach">"How far can you travel?"</label>
                        <select
                            class="select"
                            id="reach"
                            on:change:target=move |ev| reach.set(Reach::from_id(&ev.target().value()))
                        >
                            <option value="" selected>"Not stated"</option>
                            <option value=Reach::District.id()>"Only in my district"</option>
                            <option value=Reach::Province.id()>"Within my province"</option>
                            <option value=Reach::Anywhere.id()>"Anywhere in Sri Lanka"</option>
                        </select>
                    </div>
                </div>
                <div class="field">
                    <span class="prefs__label" id="modes-label">"Study modes you would accept"</span>
                    <div class="segmented" role="group" aria-labelledby="modes-label">
                        {StudyMode::ALL
                            .into_iter()
                            .map(|m| {
                                let on = move || modes.with(|v| v.contains(&m));
                                view! {
                                    <button
                                        type="button"
                                        class="button button--quiet"
                                        aria-pressed=move || on().to_string()
                                        on:click=move |_| modes.update(|v| {
                                            if let Some(i) = v.iter().position(|x| *x == m) {
                                                v.remove(i);
                                            } else {
                                                v.push(m);
                                            }
                                        })
                                    >
                                        {m.name()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <span class="hint">"None chosen means every mode is shown."</span>
                </div>
            </fieldset>
            <div aria-live="polite">
                {move || {
                    let found = routes();
                    let prompts = missing_inputs(&found);
                    view! {
                        <p class="summary-line">
                            <strong>{format!("{} routes", found.len())}</strong>
                            {format!(" · {}", tally(&found))}
                        </p>
                        <p class="hint">{context()}</p>
                        {(!prompts.is_empty()).then(|| view! {
                            <ul class="prompts">
                                {prompts
                                    .into_iter()
                                    .map(|(m, n)| {
                                        let (text, target, button) = prompt(m, n);
                                        view! {
                                            <li>
                                                <Icon name="i-info" />
                                                <span>{text}</span>
                                                <button type="button" class="button button--quiet" on:click=move |_| focus(target)>
                                                    {button}
                                                </button>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        })}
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
                    " Fees and application dates are not collected yet. O/L Mathematics and English are checked where the provider states a grade; other O/L conditions, tests and interviews are not. A next step is shown only where the provider states it. Check with the provider before you apply."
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
                        let prog = &catalog.programmes[step.programme];
                        let (class, icon, words) = step_badge(&step);
                        let facts = {
                            let ol = match step.via {
                                Via::Direct => ol_rule_text(&prog.ol),
                                Via::Progression(_) => None,
                            };
                            view! {
                                {ol.map(|t| view! { <p>{t}</p> })}
                                <p>{modes_text(&prog.modes)}</p>
                                <p>{place_text(prog, info.districts_page)}</p>
                            }
                        };
                        let how = match step.via {
                            Via::Direct => {
                                let entry = view! { <p>{info.entry_text.clone()}</p> };
                                let also = info.also.clone();
                                view! {
                                    {entry}
                                    {facts}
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
                                    {facts}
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

    fn step(status: StepStatus, checks: Checks) -> Step {
        Step {
            programme: 0,
            via: Via::Direct,
            status,
            checks,
        }
    }

    fn checks(entry: StepStatus) -> Checks {
        Checks {
            entry,
            ol: None,
            mode: None,
            place: None,
        }
    }

    #[test]
    fn unknown_is_never_shown_as_met_or_not_met() {
        for why in [
            UnknownWhy::RuleNotEncoded,
            UnknownWhy::StreamNotGiven,
            UnknownWhy::SubjectsNotGiven,
            UnknownWhy::OlNotGiven,
            UnknownWhy::HomeNotGiven,
            UnknownWhy::ModeNotStated,
            UnknownWhy::PlaceNotStated,
        ] {
            let u = StepStatus::Unknown(why);
            let (class, icon, _) = step_badge(&step(u, checks(u)));
            assert_eq!((class, icon), ("badge badge--nqc", "i-nqc"));
        }
        assert_eq!(route_badge(StepStatus::Fail).1, "i-down");
    }

    #[test]
    fn the_failing_check_is_named() {
        let fail = Some(StepStatus::Fail);
        let mut c = checks(StepStatus::Pass);
        c.ol = fail;
        assert_eq!(
            step_badge(&step(StepStatus::Fail, c)).2,
            "O/L condition not met"
        );
        c.ol = Some(StepStatus::Pass);
        c.place = fail;
        assert_eq!(
            step_badge(&step(StepStatus::Fail, c)).2,
            "Not taught within your travel range"
        );
        c.mode = fail;
        assert_eq!(
            step_badge(&step(StepStatus::Fail, c)).2,
            "Not in a study mode you chose"
        );
        c.entry = StepStatus::Fail;
        assert_eq!(
            step_badge(&step(StepStatus::Fail, c)).2,
            "A/L entry rule not met"
        );
    }

    #[test]
    fn ol_grades_use_w_for_the_fail_grade() {
        assert_eq!(ol_grade("W"), Some(Grade::F));
        assert_eq!(ol_grade("S"), Some(Grade::S));
        assert_eq!(ol_grade("F"), None);
        assert_eq!(ol_grade(""), None);
        let rule = OlRule {
            maths: Some(Grade::S),
            english: Some(Grade::C),
        };
        assert_eq!(
            ol_rule_text(&rule).as_deref(),
            Some("O/L Mathematics S or better, English C or better.")
        );
        assert_eq!(ol_rule_text(&OlRule::default()), None);
    }

    #[test]
    fn prompts_count_routes_and_name_the_field() {
        let (text, target, _) = prompt(Missing::Ol, 3);
        assert_eq!(
            text,
            "Add your O/L Mathematics and English grades to settle 3 routes."
        );
        assert_eq!(target, "ol-maths");
        assert!(prompt(Missing::Home, 1).0.contains("where 1 route are"));
        assert_eq!(prompt(Missing::Subjects, 2).1, "subject-1");
    }

    #[test]
    fn embedded_routes_show_place_and_mode_facts() {
        let c = embedded().expect("programmes");
        let i = c
            .info
            .iter()
            .position(|p| p.id == "sliate-hnde-civil")
            .expect("civil HND");
        assert_eq!(
            place_text(&c.programmes[i], c.info[i].districts_page),
            "Taught in Colombo, Galle, Jaffna (source page 4)."
        );
        assert_eq!(modes_text(&c.programmes[i].modes), "Study mode: Full time.");
    }

    #[test]
    fn tally_text_is_plain_utf8() {
        assert_eq!(tally(&[]), "0 met \u{b7} 0 partly unknown \u{b7} 0 not met");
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
