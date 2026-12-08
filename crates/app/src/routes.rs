//! Alternative routes: programmes outside the UGC intake and the progressions
//! their providers state. Search runs in `unipath_core::routes`; this module
//! only labels and draws the result. Nothing about the student leaves the page.

use leptos::prelude::*;
use unipath_core::change::{Change, RouteFix, route_fix};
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
use crate::share::{SaveButton, Saved, State};
use crate::workspace::Tab;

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

/// Runs `f` with the student as the page knows them now. Reads signals, so
/// it re-runs inside reactive closures.
pub fn with_student<R>(known: &Known, st: &State, f: impl FnOnce(&Student) -> R) -> R {
    let (stream, results, home) = known;
    let chosen = st.modes.get();
    let s = Student {
        stream: *stream,
        results: results.as_ref(),
        ol: OlResults {
            maths: ol_grade(&st.ol[0].get()),
            english: ol_grade(&st.ol[1].get()),
        },
        modes: &chosen,
        home: *home,
        reach: st.reach.get(),
    };
    f(&s)
}

pub fn route_ids(catalog: &ProgrammeCatalog, route: &Route) -> Vec<String> {
    route
        .steps
        .iter()
        .map(|s| catalog.info[s.programme].id.clone())
        .collect()
}

pub fn route_title(catalog: &ProgrammeCatalog, route: &Route) -> (String, String) {
    let last = route.steps.last().map(|s| s.programme).unwrap_or(0);
    let info = &catalog.info[last];
    let sub = match route.steps.len() {
        1 => format!("{} · direct entry", info.provider),
        k => format!("{} · {k} steps", info.provider),
    };
    (info.name.clone(), sub)
}

/// A shortlisted route as it stands for the student now, found by its
/// programme ids in any area.
pub fn find_saved(
    catalog: &ProgrammeCatalog,
    ids: &[String],
    s: &Student,
) -> Option<(Route, RouteFix)> {
    catalog
        .areas
        .iter()
        .find_map(|(area, _)| {
            find_routes(&catalog.programmes, &catalog.progressions, s, area)
                .into_iter()
                .find(|r| route_ids(catalog, r) == ids)
        })
        .map(|r| {
            let fix = route_fix(&catalog.programmes, &r, s);
            (r, fix)
        })
}

/// Areas with routes whose every check passes now: (area id, name, count).
pub fn open_by_area(catalog: &ProgrammeCatalog, s: &Student) -> Vec<(String, String, usize)> {
    catalog
        .areas
        .iter()
        .filter_map(|(id, name)| {
            let n = find_routes(&catalog.programmes, &catalog.progressions, s, id)
                .iter()
                .filter(|r| r.status() == StepStatus::Pass)
                .count();
            (n > 0).then(|| (id.clone(), name.clone(), n))
        })
        .collect()
}

pub fn status_badge(status: StepStatus) -> (&'static str, &'static str, &'static str) {
    route_badge(status)
}

pub fn fix_line(fix: &RouteFix) -> Option<String> {
    fix_text(fix)
}

/// The single changes that would open a blocked route, in words.
fn fix_text(fix: &RouteFix) -> Option<String> {
    match fix {
        RouteFix::NotBlocked => None,
        RouteFix::NoSingleChange => {
            Some("No single change of study mode or travel range opens this route.".to_string())
        }
        RouteFix::Changes(list) => {
            let parts: Vec<String> = list
                .iter()
                .map(|(c, status)| {
                    let what = match c {
                        Change::AddMode(m) => format!("also accept the {} mode", m.name()),
                        Change::WidenReach(Reach::District) => "study in your district".to_string(),
                        Change::WidenReach(Reach::Province) => {
                            "travel within your province".to_string()
                        }
                        Change::WidenReach(Reach::Anywhere) => {
                            "travel anywhere in Sri Lanka".to_string()
                        }
                    };
                    match status {
                        StepStatus::Unknown(why) => {
                            // "O/L grades …" keeps its capitals; others start lower case.
                            let w = unknown_words(*why);
                            let w = if w.starts_with("O/L") {
                                w.to_string()
                            } else {
                                w.to_lowercase()
                            };
                            format!("{what} (then {w})")
                        }
                        _ => what,
                    }
                })
                .collect();
            Some(format!("Would open it: {}.", parts.join("; or ")))
        }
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

pub fn focus(id: &str) {
    use leptos::wasm_bindgen::JsCast;
    if let Some(el) = document()
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

/// Switches to `tab` first if needed, then focuses `id` on the next microtask.
pub fn focus_tab(tab: Tab, id: &str) {
    if let Some(active) = use_context::<RwSignal<Tab>>() {
        active.set(tab);
    }
    focus(id);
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
    // Preferences live in the page state (for share links) and apply as
    // they change.
    let st = expect_context::<State>();
    let area = st.area;
    let known_area = catalog
        .areas
        .iter()
        .any(|(id, _)| *id == area.get_untracked());
    if !known_area {
        area.set(
            catalog
                .areas
                .first()
                .map(|(id, _)| id.clone())
                .unwrap_or_default(),
        );
    }
    let (modes, reach) = (st.modes, st.reach);
    let routes = move || {
        let known = student.get();
        with_student(&known, &st, |s| {
            find_routes(&catalog.programmes, &catalog.progressions, s, &area.get())
                .into_iter()
                .map(|r| {
                    let fix = route_fix(&catalog.programmes, &r, s);
                    (r, fix)
                })
                .collect::<Vec<_>>()
        })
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
    let grade_select = move |id: &'static str, label: &'static str, sig: RwSignal<String>| {
        view! {
            <div class="field">
                <label for=id>{label}</label>
                <select class="select" id=id on:change:target=move |ev| sig.set(ev.target().value())>
                    <option value="" selected=move || ol_grade(&sig.get()).is_none()>"Not entered"</option>
                    {[Grade::A, Grade::B, Grade::C, Grade::S, Grade::F]
                        .into_iter()
                        .map(|g| view! {
                            <option value=ol_letter(g) selected=move || sig.get() == ol_letter(g)>
                                {ol_letter(g)}
                            </option>
                        })
                        .collect_view()}
                </select>
            </div>
        }
    };
    view! {
        <section class="routes" aria-labelledby="routes-title">
            <h2 class="section-title" id="routes-title" tabindex="-1">"Other routes"</h2>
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
                        .map(|(id, name)| {
                            let mine = id.clone();
                            view! {
                                <option value=id.clone() selected=move || area.get() == mine>
                                    {name.clone()}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </div>
            <fieldset class="leaf prefs">
                <legend>"Narrow the routes "<span class="optional">"(optional)"</span></legend>
                <div class="prefs__grid">
                    {grade_select("ol-maths", "O/L Mathematics", st.ol[0])}
                    {grade_select("ol-english", "O/L English", st.ol[1])}
                    <div class="field">
                        <label for="reach">"How far can you travel?"</label>
                        <select
                            class="select"
                            id="reach"
                            on:change:target=move |ev| reach.set(Reach::from_id(&ev.target().value()))
                        >
                            <option value="" selected=move || reach.get().is_none()>"Not stated"</option>
                            {[
                                (Reach::District, "Only in my district"),
                                (Reach::Province, "Within my province"),
                                (Reach::Anywhere, "Anywhere in Sri Lanka"),
                            ]
                                .into_iter()
                                .map(|(r, words)| view! {
                                    <option value=r.id() selected=move || reach.get() == Some(r)>{words}</option>
                                })
                                .collect_view()}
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
                    let plain: Vec<Route> = found.iter().map(|(r, _)| r.clone()).collect();
                    let prompts = missing_inputs(&plain);
                    view! {
                        <p class="summary-line">
                            <strong>{format!("{} routes", found.len())}</strong>
                            {format!(" · {}", tally(&plain))}
                        </p>
                        <p class="hint">{context()}</p>
                        {(!prompts.is_empty()).then(|| view! {
                            <ul class="prompts">
                                {prompts
                                    .into_iter()
                                    .map(|(m, n)| {
                                        let (text, target, button) = prompt(m, n);
                                        let dest_tab = if target == "ol-maths" {
                                            Tab::Routes
                                        } else {
                                            Tab::Checker
                                        };
                                        view! {
                                            <li>
                                                <Icon name="i-info" />
                                                <span>{text}</span>
                                                <button type="button" class="button button--quiet" on:click=move |_| focus_tab(dest_tab, target)>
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
                                .map(|(i, (r, fix))| view! { <RouteCard catalog route=r fix n=i + 1 /> })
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
            <div class="photo-strip">
                <figure class="leaf photo-card">
                    <img class="card-photo" src="/assets/state-campus.webp" width="816" height="500" loading="lazy" decoding="async" alt="University of Peradeniya campus grounds at sunset" />
                    <figcaption class="photo-card__body">
                        <strong>"State & open pathways"</strong>
                        <span class="hint">"University of Peradeniya campus grounds. "</span>
                        <a href="/photography/">"Photography credits"</a>
                    </figcaption>
                </figure>
                <figure class="leaf photo-card">
                    <img class="card-photo" src="/assets/private-campus.webp" width="816" height="500" loading="lazy" decoding="async" alt="Aerial view of the NSBM Green University campus in Sri Lanka" />
                    <figcaption class="photo-card__body">
                        <strong>"Non-state & technical pathways"</strong>
                        <span class="hint">"NSBM Green University campus. "</span>
                        <a href="/photography/">"Photography credits"</a>
                    </figcaption>
                </figure>
            </div>
        </section>
    }
}

#[component]
fn RouteCard(
    catalog: &'static ProgrammeCatalog,
    route: Route,
    fix: RouteFix,
    n: usize,
) -> impl IntoView {
    let (class, icon, words) = route_badge(route.status());
    let (title, sub) = route_title(catalog, &route);
    let save = Saved::Route(route_ids(catalog, &route));
    let save_name = title.clone();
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
                <div class="route__side">
                    <span class=class>
                        <Icon name=icon />
                        {words}
                    </span>
                    <SaveButton item=save name=save_name />
                </div>
            </div>
            {fix_text(&fix).map(|t| view! {
                <p class="fix"><Icon name="i-info" />" "<span>{t}</span></p>
            })}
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
    fn fix_text_lists_each_single_change() {
        use unipath_core::change::{Change, RouteFix};
        assert_eq!(fix_text(&RouteFix::NotBlocked), None);
        let t = fix_text(&RouteFix::Changes(vec![
            (Change::AddMode(StudyMode::Distance), StepStatus::Pass),
            (
                Change::WidenReach(Reach::Province),
                StepStatus::Unknown(UnknownWhy::OlNotGiven),
            ),
        ]))
        .unwrap_or_default();
        assert_eq!(
            t,
            "Would open it: also accept the Distance mode; or travel within your province (then O/L grades not entered)."
        );
        assert_eq!(
            fix_text(&RouteFix::NoSingleChange).as_deref(),
            Some("No single change of study mode or travel range opens this route.")
        );
    }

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
