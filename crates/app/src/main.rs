// Shared with unipath-tools so both read the requirements file the same way.
// The app does not use every field the validator reads.
#[allow(dead_code)]
#[path = "../../tools/src/requirements_data.rs"]
mod requirements_data;
// Same sharing as above, for the programmes and progressions file.
mod artwork;
mod cashflow;
mod plan;
#[allow(dead_code)]
#[path = "../../tools/src/programmes_data.rs"]
mod programmes_data;
mod results;
mod routes;
mod search;
mod share;
mod workspace;

use leptos::ev::{KeyboardEvent, SubmitEvent};
use leptos::prelude::*;
use unipath_core::eligibility::{Cutoff, District, Outcome, ZScore, ZScoreError};
use unipath_core::requirements::{
    AlResults, Grade, OTHER_SUBJECT, Rule, SubjectOutcome, UnknownReason, describe,
};
use unipath_core::streams::Stream;

use results::{Catalog, Groups, Row, grouped_with};
use unipath_core::text::{course_history_path, course_slug, course_title, long_date};
use workspace::Tab;

/// Publication date of the UGC cut-off PDF (see data/sources.json).
const UGC_PUBLISHED: &str = "31 Jul 2026";
const DATASET_URL: &str = "https://hirantha.me/updates/university-cutoff-marks";
const LICENCE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";
const THEME_KEY: &str = "unipath-theme";

use share::{SaveButton, Saved};

fn main() {
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    // A share link's fragment wins; otherwise a shortlist the student chose
    // to keep on this device.
    let hash = window().location().hash().unwrap_or_default();
    let mut shared = share::decode(&hash);
    let kept = share::load();
    if shared.saved.is_empty() {
        shared.saved = kept.clone().unwrap_or_default();
    }
    let state = share::State::new(&shared);
    state.keep.set(kept.is_some());
    provide_context(state);
    let active_tab = RwSignal::new(Tab::from_hash(&hash).unwrap_or(Tab::Checker));
    provide_context(active_tab);
    let body = match Catalog::embedded() {
        // The catalogue lives as long as the page; leaking gives the
        // closures below a plain `&'static` to read from.
        Ok(catalog) => Checker(CheckerProps {
            catalog: Box::leak(Box::new(catalog)),
            programmes: routes::embedded().map(|p| &*Box::leak(Box::new(p))),
        })
        .into_any(),
        Err(e) => view! {
            <main class="page" id="main">
                <div class="notice" role="alert">
                    <p><strong>"The cut-off data could not be read."</strong>" "{e}</p>
                </div>
            </main>
        }
        .into_any(),
    };
    view! {
        <a class="skip-link" href="#main">"Skip to planning tools"</a>
        <Shell />
        <Hero />
        <TabRail />
        {body}
        <Footer />
    }
}

#[component]
fn Shell() -> impl IntoView {
    let initial = document()
        .document_element()
        .and_then(|el| el.get_attribute("data-theme"))
        .unwrap_or_default();
    let mode = RwSignal::new(match initial.as_str() {
        "light" => "light",
        "dark" => "dark",
        _ => "system",
    });
    let next = move |_| {
        let new = match mode.get() {
            "system" => "light",
            "light" => "dark",
            _ => "system",
        };
        mode.set(new);
        if let Some(el) = document().document_element() {
            let _ = if new == "system" {
                el.remove_attribute("data-theme")
            } else {
                el.set_attribute("data-theme", new)
            };
        }
        // Only the theme is stored on the device; no profile data.
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item(THEME_KEY, new);
        }
    };
    let label = move || match mode.get() {
        "light" => "Light",
        "dark" => "Dark",
        _ => "System",
    };
    view! {
        <header class="shell">
            <div class="shell__inner">
                <a class="wordmark" href="/">
                    <img src="/assets/mark.svg" width="32" height="32" alt="" />
                    <span>"UniPath "<em>"LK"</em></span>
                </a>
                <nav class="nav" aria-label="Main">
                    <a href="/" aria-current="page">"Planner"</a>
                    <a href="/courses/">"Course pages"</a>
                    <a href="/photography/">"Photography"</a>
                    <a href="/changelog/">"Changelog"</a>
                </nav>
                <button class="theme-toggle" type="button" on:click=next>
                    <svg class="icon" aria-hidden="true"><use href="#icon-theme"></use></svg>
                    <span class="visually-hidden">"Colour theme: "</span>
                    {label}
                </button>
            </div>
        </header>
    }
}

#[component]
fn Hero() -> impl IntoView {
    view! {
        <section class="hero" aria-labelledby="hero-title">
            <div class="hero__inner">
                <div class="hero__copy">
                    <h1 id="hero-title">"Plan your next step after A/L."</h1>
                    <p class="hero__lede">
                        "Compare your Z-score against last intake's minimums across 260 university choices, check alternative routes, and map out your monthly costs."
                    </p>
                    <div class="hero__actions">
                        <button
                            type="button"
                            class="button hero__cta"
                            on:click=move |_| routes::focus_tab(Tab::Checker, "stream")
                        >
                            <Icon name="icon-zscore" />
                            <span>"Check my Z-score"</span>
                        </button>
                        <a class="hero__link" href="/courses/">"Browse 260 course pages"</a>
                    </div>
                </div>
                <div class="hero__visual">
                    <artwork::PathwaysArt />
                    <figure class="hero__photo">
                        <img
                            src="/assets/hero-students.webp"
                            width="960"
                            height="640"
                            decoding="async"
                            alt="Students working together outdoors with a laptop and notebooks"
                        />
                        <figcaption>
                            <span>"Illustrative photo · "</span>
                            <a href="/photography/">"Credits"</a>
                        </figcaption>
                    </figure>
                </div>
            </div>
        </section>
    }
}

#[component]
fn TabRail() -> impl IntoView {
    let active_tab = expect_context::<RwSignal<Tab>>();
    let st = expect_context::<share::State>();
    let pill = move || {
        let stream = Stream::from_id(&st.stream.get()).map(|s| s.name());
        let district = st.district.get();
        let z = st.z.get();
        match (stream, district.is_empty(), z.trim().is_empty()) {
            (Some(s), false, false) => format!("{s} · {district} · Z {}", minus(z.trim())),
            (Some(s), false, true) => format!("{s} · {district}"),
            _ => "Set up your A/L profile".to_string(),
        }
    };
    let on_key = move |ev: KeyboardEvent, idx: usize| {
        let next_idx = match ev.key().as_str() {
            "ArrowRight" => (idx + 1) % Tab::ALL.len(),
            "ArrowLeft" => (idx + Tab::ALL.len() - 1) % Tab::ALL.len(),
            "Home" => 0,
            "End" => Tab::ALL.len() - 1,
            _ => return,
        };
        ev.prevent_default();
        let tab = Tab::ALL[next_idx];
        active_tab.set(tab);
        routes::focus(&format!("tab-{}", tab.id()));
    };
    view! {
        <div class="tabrail">
            <div class="tabrail__inner">
                <div class="workspace-tabs" role="tablist" aria-label="Planning tools">
                    {Tab::ALL
                        .into_iter()
                        .enumerate()
                        .map(|(idx, tab)| {
                            let is_active = move || active_tab.get() == tab;
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    id=format!("tab-{}", tab.id())
                                    class="workspace-tab"
                                    aria-selected=move || is_active().to_string()
                                    aria-controls=format!("panel-{}", tab.id())
                                    tabindex=move || if is_active() { "0" } else { "-1" }
                                    on:click=move |_| active_tab.set(tab)
                                    on:keydown=move |ev| on_key(ev, idx)
                                >
                                    <Icon name=tab.icon() />
                                    <span>{tab.label()}</span>
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <button
                    type="button"
                    class="button button--quiet profile-pill"
                    on:click=move |_| routes::focus_tab(Tab::Checker, "stream")
                >
                    <Icon name="icon-ol" />
                    <span>{pill}</span>
                </button>
            </div>
        </div>
    }
}

#[derive(Clone, PartialEq)]
pub struct Profile {
    pub stream: Stream,
    pub district: District,
    pub z: ZScore,
    /// `None` when the student left the optional subjects blank.
    pub subjects: Option<AlResults>,
}

const SUBJECTS_PARTIAL: &str =
    "Choose all three subjects with their grades, or leave all of them blank.";
const SUBJECTS_TWICE: &str = "Choose each subject once. Only \"Other subject\" can repeat.";

/// Reads the three optional subject rows. Blank everywhere is `Ok(None)`.
fn read_subjects(rows: &[(String, String); 3]) -> Result<Option<AlResults>, &'static str> {
    if rows.iter().all(|(s, g)| s.is_empty() && g.is_empty()) {
        return Ok(None);
    }
    let mut picked = Vec::with_capacity(3);
    for (s, g) in rows {
        match (s.is_empty(), Grade::from_letter(g)) {
            (false, Some(grade)) => picked.push((s.clone(), grade)),
            _ => return Err(SUBJECTS_PARTIAL),
        }
    }
    let three: [(String, Grade); 3] = picked.try_into().map_err(|_| SUBJECTS_PARTIAL)?;
    AlResults::new(three).map(Some).map_err(|_| SUBJECTS_TWICE)
}

fn z_error_text(e: ZScoreError) -> &'static str {
    match e {
        ZScoreError::NotANumber => "Enter a number, for example 1.6500.",
        ZScoreError::TooManyDecimals => "Use at most 4 decimal places, as on your result sheet.",
        ZScoreError::OutOfRange => "A Z-score is between −5 and 5.",
    }
}

#[component]
fn Checker(
    catalog: &'static Catalog,
    programmes: Result<&'static programmes_data::ProgrammeCatalog, String>,
) -> impl IntoView {
    let st = expect_context::<share::State>();
    let (stream_in, district_in, z_in) = (st.stream, st.district, st.z);
    let (subj_in, grade_in) = (st.subj, st.grade);
    let stream_err = RwSignal::new(None::<&'static str>);
    let district_err = RwSignal::new(None::<&'static str>);
    let z_err = RwSignal::new(None::<&'static str>);
    let subj_err = RwSignal::new(None::<&'static str>);
    let profile = RwSignal::new(None::<Profile>);
    let mut subject_options: Vec<(String, String)> = catalog.subjects.clone();
    subject_options.sort_by(|a, b| a.1.cmp(&b.1));
    subject_options.push((OTHER_SUBJECT.to_string(), "Other subject".to_string()));
    let show_all = RwSignal::new(false);
    let student = Signal::derive(move || {
        profile
            .get()
            .map(|p| (Some(p.stream), p.subjects, Some(p.district)))
            .unwrap_or((None, None, None))
    });
    let progs = programmes.as_ref().ok().copied();
    let open = Signal::derive(move || match progs {
        Some(c) => routes::with_student(&student.get(), &st, |s| routes::open_by_area(c, s)),
        None => Vec::new(),
    });
    let routes_view = match programmes {
        Ok(programmes) => view! { <routes::RoutesPanel catalog=programmes student /> }.into_any(),
        Err(e) => view! {
            <div class="notice notice--spaced" role="alert">
                <p><strong>"The routes data could not be read."</strong>" "{e}</p>
            </div>
        }
        .into_any(),
    };

    let apply = move || {
        let stream = Stream::from_id(&stream_in.get_untracked());
        let district = district_in.get_untracked().parse::<District>().ok();
        let z_text = z_in.get_untracked().trim().replace('−', "-");
        let z = if z_text.is_empty() {
            Err("Enter your Z-score.")
        } else {
            ZScore::parse(&z_text).map_err(z_error_text)
        };
        stream_err.set(stream.is_none().then_some("Choose your stream."));
        district_err.set(
            district
                .is_none()
                .then_some("Choose your admission district."),
        );
        z_err.set(z.err());
        let rows: [(String, String); 3] =
            std::array::from_fn(|i| (subj_in[i].get_untracked(), grade_in[i].get_untracked()));
        let subjects = read_subjects(&rows);
        subj_err.set(subjects.as_ref().err().copied());
        // Clear old results on an error so they are never shown beside
        // inputs they do not belong to.
        profile.set(match (stream, district, z, subjects) {
            (Some(stream), Some(district), Ok(z), Ok(subjects)) => Some(Profile {
                stream,
                district,
                z,
                subjects,
            }),
            _ => None,
        });
    };
    let on_submit = move |ev: SubmitEvent| {
        // Never let the browser submit: the inputs have no `name`, and
        // nothing about the student leaves this page.
        ev.prevent_default();
        apply();
    };
    // A share link restores the inputs; show its results straight away.
    if !z_in.get_untracked().is_empty() {
        apply();
    }

    let active_tab = expect_context::<RwSignal<Tab>>();
    view! {
        <main class="page" id="main">
            <div
                id="panel-checker"
                class="panel"
                role="tabpanel"
                aria-labelledby="tab-checker"
                hidden=move || active_tab.get() != Tab::Checker
            >
                <div class="layout-split">
                    <div class="sticky">
                        <h2 class="page-title" id="checker-title">"Check your Z-score"</h2>
                    <form class="leaf form" aria-label="Your details" novalidate on:submit=on_submit>
                        <div class="field">
                            <label for="stream">"Stream"</label>
                            <select
                                class="select"
                                id="stream"
                                aria-invalid=move || stream_err.get().is_some().to_string()
                                aria-describedby="stream-error"
                                on:change:target=move |ev| stream_in.set(ev.target().value())
                            >
                                <option value="" selected=move || stream_in.get().is_empty()>"Choose your stream"</option>
                                {Stream::ALL
                                    .iter()
                                    .map(|s| view! {
                                        <option value=s.id() selected=move || stream_in.get() == s.id()>{s.name()}</option>
                                    })
                                    .collect_view()}
                            </select>
                            <FieldError id="stream-error" error=stream_err />
                        </div>
                        <div class="field">
                            <label for="district">"Admission district"</label>
                            <select
                                class="select"
                                id="district"
                                aria-invalid=move || district_err.get().is_some().to_string()
                                aria-describedby="district-error"
                                on:change:target=move |ev| district_in.set(ev.target().value())
                            >
                                <option value="" selected=move || district_in.get().is_empty()>"Choose your district"</option>
                                {District::ALL
                                    .iter()
                                    .map(|d| view! {
                                        <option value=d.name() selected=move || district_in.get() == d.name()>{d.name()}</option>
                                    })
                                    .collect_view()}
                            </select>
                            <FieldError id="district-error" error=district_err />
                        </div>
                        <div class="field">
                            <label for="z">"Z-score"</label>
                            <input
                                class="input figure"
                                id="z"
                                inputmode="decimal"
                                autocomplete="off"
                                spellcheck="false"
                                placeholder="1.6500"
                                aria-invalid=move || z_err.get().is_some().to_string()
                                aria-describedby="z-hint z-error"
                                prop:value=move || z_in.get()
                                on:input:target=move |ev| z_in.set(ev.target().value())
                            />
                            <span class="hint" id="z-hint">
                                "As printed on your result sheet: between −5 and 5, up to 4 decimals."
                            </span>
                            <FieldError id="z-error" error=z_err />
                        </div>
                        <fieldset
                            class="field subjects"
                            aria-describedby="subjects-hint subjects-error"
                        >
                            <legend>"A/L subjects and grades "<span class="optional">"(optional)"</span></legend>
                            <span class="hint" id="subjects-hint">
                                "Add them to check each course's subject rule from the 2025/26 handbook."
                            </span>
                            {(0..3)
                                .map(|i| {
                                    let n = i + 1;
                                    let options = subject_options.clone();
                                    view! {
                                        <div class="subject-row">
                                            <label class="visually-hidden" for=format!("subject-{n}")>
                                                {format!("Subject {n}")}
                                            </label>
                                            <select
                                                class="select"
                                                id=format!("subject-{n}")
                                                aria-invalid=move || subj_err.get().is_some().to_string()
                                                on:change:target=move |ev| subj_in[i].set(ev.target().value())
                                            >
                                                <option value="" selected=move || subj_in[i].get().is_empty()>{format!("Subject {n}")}</option>
                                                {options
                                                    .into_iter()
                                                    .map(|(id, name)| {
                                                        let mine = id.clone();
                                                        view! {
                                                            <option value=id selected=move || subj_in[i].get() == mine>{name}</option>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </select>
                                            <label class="visually-hidden" for=format!("grade-{n}")>
                                                {format!("Grade for subject {n}")}
                                            </label>
                                            <select
                                                class="select grade"
                                                id=format!("grade-{n}")
                                                aria-invalid=move || subj_err.get().is_some().to_string()
                                                on:change:target=move |ev| grade_in[i].set(ev.target().value())
                                            >
                                                <option value="" selected=move || grade_in[i].get().is_empty()>"Grade"</option>
                                                {Grade::ALL
                                                    .iter()
                                                    .map(|g| view! {
                                                        <option value=g.letter() selected=move || grade_in[i].get() == g.letter()>{g.letter()}</option>
                                                    })
                                                    .collect_view()}
                                            </select>
                                        </div>
                                    }
                                })
                                .collect_view()}
                            <FieldError id="subjects-error" error=subj_err />
                        </fieldset>
                        <button class="button" type="submit">"Check against 2025/26 cut-offs"</button>
                        <p class="hint">"Your details stay on this device. Nothing is sent anywhere."</p>
                    </form>
                    <div class="notice" role="note">
                        <Icon name="i-info" />
                        <p>
                            <strong>"Last year's facts, not a prediction."</strong>
                            " These are the minimum Z-scores for the 2025/26 intake (A/L 2025), published by the UGC on 31 July 2026. This year's minimums will be different."
                        </p>
                    </div>
                </div>

                <section aria-labelledby="results-title">
                    <CourseSearch catalog />
                    <h2 class="visually-hidden" id="results-title">"Results"</h2>
                    <div aria-live="polite">
                        {move || match profile.get() {
                            None => view! {
                                <p class="empty">
                                    "Choose your stream and district and enter your Z-score to see last intake's minimum for every course open to your stream."
                                </p>
                            }
                            .into_any(),
                            Some(p) => view! { <Results catalog p show_all open /> }.into_any(),
                        }}
                    </div>
                    <div class="notice notice--spaced" role="note">
                        <Icon name="i-info" />
                        <p>
                            <strong>"Language of teaching."</strong>
                            " Some courses are not taught in all three languages. You may not be selected for such a course at some universities even if you reach the minimum Z-score."
                        </p>
                    </div>
                </section>
                </div>
            </div>
            <div
                id="panel-routes"
                class="panel"
                role="tabpanel"
                aria-labelledby="tab-routes"
                hidden=move || active_tab.get() != Tab::Routes
            >
                {routes_view}
            </div>
            <div
                id="panel-budget"
                class="panel"
                role="tabpanel"
                aria-labelledby="tab-budget"
                hidden=move || active_tab.get() != Tab::Budget
            >
                <cashflow::CashFlowPanel />
            </div>
            <div
                id="panel-plan"
                class="panel panel--plan"
                role="tabpanel"
                aria-labelledby="tab-plan"
                hidden=move || active_tab.get() != Tab::Plan
            >
                <plan::PlanPanel catalog programmes=progs profile=profile.into() student />
            </div>
            <div
                id="panel-retake"
                class="panel"
                role="tabpanel"
                aria-labelledby="tab-retake"
                hidden=move || active_tab.get() != Tab::Retake
            >
                <RetakePreview />
            </div>
            <div
                id="panel-preferences"
                class="panel"
                role="tabpanel"
                aria-labelledby="tab-preferences"
                hidden=move || active_tab.get() != Tab::Preferences
            >
                <PreferencesPreview />
            </div>
        </main>
    }
}

#[component]
fn RetakePreview() -> impl IntoView {
    let active_tab = expect_context::<RwSignal<Tab>>();
    view! {
        <section class="preview-panel" aria-labelledby="retake-title">
            <h2 class="section-title" id="retake-title">"Retake decision aid"</h2>
            <p class="group__note">
                "Compare starting an alternative route now against waiting to retake your G.C.E. A/L, including preparation costs and monthly income forgone."
            </p>
            <div class="leaf preview-card">
                <div class="art-frame">
                    <artwork::RetakeArt />
                </div>
                <div class="preview-card__body">
                    <span class="badge badge--unknown">
                        <Icon name="icon-retake" />
                        "Scheduled in Step 15"
                    </span>
                    <p>
                        "The full side-by-side retake calculator (preparation months, tuition cost, separate monthly income forgone, and UGC sitting-limit facts) is the next release step."
                    </p>
                    <div class="plan__actions">
                        <button type="button" class="button" on:click=move |_| active_tab.set(Tab::Routes)>
                            <Icon name="icon-pathway" />
                            " Explore routes you can start now"
                        </button>
                        <button type="button" class="button button--quiet" on:click=move |_| active_tab.set(Tab::Budget)>
                            <Icon name="icon-wallet" />
                            " Check monthly budget"
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn PreferencesPreview() -> impl IntoView {
    let active_tab = expect_context::<RwSignal<Tab>>();
    let st = expect_context::<share::State>();
    let count = move || {
        st.saved
            .get()
            .iter()
            .filter(|item| matches!(item, Saved::Course(_)))
            .count()
    };
    view! {
        <section class="preview-panel" aria-labelledby="preferences-title">
            <h2 class="section-title" id="preferences-title">"Preference order helper"</h2>
            <p class="group__note">
                "Build a ranked draft of your UGC course choices, inspect aptitude-test deadlines, and check all-island vs district quota warnings before submitting."
            </p>
            <div class="leaf preview-card">
                <div class="art-frame art-frame--compact">
                    <artwork::EmptyShortlistArt />
                </div>
                <div class="preview-card__body">
                    <span class="badge badge--unknown">
                        <Icon name="icon-preference" />
                        "Scheduled in Step 16"
                    </span>
                    <p>
                        {move || format!(
                            "You currently have {} university course(s) saved in your shortlist. Shortlist your top courses in the Z-score checker now so they are ready to rank.",
                            count()
                        )}
                    </p>
                    <div class="plan__actions">
                        <button type="button" class="button" on:click=move |_| routes::focus_tab(Tab::Checker, "stream")>
                            <Icon name="icon-zscore" />
                            " Go to Z-score checker"
                        </button>
                        <button type="button" class="button button--quiet" on:click=move |_| active_tab.set(Tab::Plan)>
                            <Icon name="icon-compare" />
                            " View shortlist"
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn FieldError(id: &'static str, error: RwSignal<Option<&'static str>>) -> impl IntoView {
    view! { <span class="error" id=id>{move || error.get()}</span> }
}

#[component]
fn Icon(name: &'static str) -> impl IntoView {
    view! {
        <svg class="icon" aria-hidden="true">
            <use href=format!("#{name}")></use>
        </svg>
    }
}

#[component]
fn Results(
    catalog: &'static Catalog,
    p: Profile,
    show_all: RwSignal<bool>,
    /// Routes that pass every check now, per area.
    open: Signal<Vec<(String, String, usize)>>,
) -> impl IntoView {
    let subjects = p.subjects.as_ref();
    let mine = grouped_with(catalog, Some(p.stream), p.district, p.z, subjects);
    let all = grouped_with(catalog, None, p.district, p.z, subjects);
    let entered = subjects.is_some();
    let (stream, district, z) = (p.stream, p.district, p.z);
    let (mine_n, all_n) = (mine.total(), all.total());
    let stamp = format!(
        "UGC PDF {UGC_PUBLISHED} · checked {}",
        long_date(&catalog.checked_on)
    );
    let groups = move || {
        if show_all.get() {
            all.clone()
        } else {
            mine.clone()
        }
    };
    let summary = move || {
        let (n, scope) = if show_all.get() {
            (all_n, "in all streams".to_string())
        } else {
            (mine_n, format!("open to {}", stream.name()))
        };
        view! {
            <strong>{n}" courses"</strong>
            {format!(" {scope}, for {} district at Z {}", district.name(), minus(&z.to_string()))}
        }
    };

    view! {
        <div class="summary">
            <p>{summary}</p>
            <a class="stamp" href=catalog.source_url.clone() rel="noopener">
                <Icon name="i-cal" />
                {stamp}
            </a>
        </div>
        <div class="segmented filter" role="group" aria-label="Which courses to show">
            <button
                class="button button--quiet"
                type="button"
                aria-pressed=move || (!show_all.get()).to_string()
                on:click=move |_| show_all.set(false)
            >
                {format!("Open to {} ({mine_n})", stream.name())}
            </button>
            <button
                class="button button--quiet"
                type="button"
                aria-pressed=move || show_all.get().to_string()
                on:click=move |_| show_all.set(true)
            >
                {format!("All courses ({all_n})")}
            </button>
        </div>
        <div class="notice notice--spaced" role="note">
            <Icon name="i-info" />
            <p>
                {if entered {
                    view! {
                        <strong>"Subject rules from the 2025/26 handbook."</strong>
                        " Some rules are not checked here yet, and O/L or test conditions are never checked. Open \"Subjects\" under a course to see its rule and handbook page."
                    }
                    .into_any()
                } else {
                    view! {
                        <strong>"Subject rules not checked."</strong>
                        " Add your A/L subjects and grades to check each course's rule, or open \"Subjects\" under a course to read it."
                    }
                    .into_any()
                }}
            </p>
        </div>
        {move || group_views(catalog, groups(), district, open)}
    }
}

fn group_views(
    catalog: &'static Catalog,
    g: Groups,
    district: District,
    open: Signal<Vec<(String, String, usize)>>,
) -> impl IntoView {
    let below = !g.below.is_empty();
    view! {
        <Group
            catalog
            title="Meets last intake's minimum"
            note=None
            rows=g.meets
        />
        <Group
            catalog
            title="Conditional on an aptitude test"
            note=Some("Your Z-score meets last intake's minimum, but these courses also select through a practical or aptitude test. Passing the test is required.".to_string())
            rows=g.conditional
        />
        <Group
            catalog
            title="Below last intake's minimum"
            note=Some("\"Your difference\" is exactly how far your Z-score is below each course's 2025/26 minimum.".to_string())
            rows=g.below
        />
        {below.then(|| view! { <GapRoutes open /> })}
        <NqcGroup catalog rows=g.nqc district />
        <Group
            catalog
            title="Your subjects do not meet the course's rule"
            note=Some("Whatever your Z-score, these courses need different A/L subjects or grades. Open \"Subjects\" to see the rule.".to_string())
            rows=g.subjects_fail
        />
    }
}

/// Under the courses below cut-off: other routes open with the same details.
#[component]
fn GapRoutes(open: Signal<Vec<(String, String, usize)>>) -> impl IntoView {
    let st = expect_context::<share::State>();
    move || {
        let list = open.get();
        if list.is_empty() {
            return view! {
                <p class="gap">
                    <Icon name="i-info" />
                    " No other route meets every checked rule with your details yet. "
                    <button type="button" class="link-button" on:click=move |_| routes::focus_tab(Tab::Routes, "routes-title")>
                        "See other routes"
                    </button>
                    " for ones that may open with O/L grades, a study mode or travel range."
                </p>
            }
            .into_any();
        }
        view! {
            <div class="gap">
                <p><Icon name="i-info" />" Other routes that meet every checked rule with your details:"</p>
                <ul class="gap__list">
                    {list
                        .into_iter()
                        .map(|(id, name, n)| view! {
                            <li>
                                // A button, not a #link: the address bar may
                                // hold a share link that must not be replaced.
                                <button
                                    type="button"
                                    class="link-button"
                                    on:click=move |_| {
                                        st.area.set(id.clone());
                                        routes::focus_tab(Tab::Routes, "routes-title");
                                    }
                                >
                                    {format!("{name} ({n})")}
                                </button>
                            </li>
                        })
                        .collect_view()}
                </ul>
            </div>
        }
        .into_any()
    }
}

#[component]
fn Group(
    catalog: &'static Catalog,
    title: &'static str,
    note: Option<String>,
    rows: Vec<Row>,
) -> impl IntoView {
    (!rows.is_empty()).then(|| {
        view! {
            <div class="group">
                <div class="group__head">
                    <h2>{title}</h2>
                    <span class="count">{rows.len()}</span>
                </div>
                {note.map(|n| view! { <p class="group__note">{n}</p> })}
                <div class="leaf">
                    <Ledger catalog rows />
                </div>
            </div>
        }
    })
}

#[component]
fn NqcGroup(catalog: &'static Catalog, rows: Vec<Row>, district: District) -> impl IntoView {
    (!rows.is_empty()).then(|| {
        view! {
            <div class="group">
                <div class="group__head">
                    <h2>"No cut-off published (NQC)"</h2>
                    <span class="count">{rows.len()}</span>
                </div>
                <p class="group__note">
                    {format!(
                        "No student from {} was selected for these courses in 2025/26, so there is no minimum to compare with. This is not a pass and not a fail.",
                        district.name()
                    )}
                </p>
                <div class="leaf">
                    <Ledger catalog rows />
                    <details class="explain">
                        <summary>"Why \"No Qualified Candidates\"?"</summary>
                        <p class="group__note">"The UGC gives three possible reasons:"</p>
                        <ol>
                            <li>"The district quota for this course was already filled by students from that district."</li>
                            <li>"The university's places for this course were already filled by students with higher Z-scores from other districts."</li>
                            <li>"No student from that district met the minimum requirements for this course."</li>
                        </ol>
                    </details>
                </div>
            </div>
        }
    })
}

/// Typographic minus for display.
fn minus(s: &str) -> String {
    s.replace('-', "−")
}

#[component]
fn Ledger(catalog: &'static Catalog, rows: Vec<Row>) -> impl IntoView {
    view! {
        <table class="ledger">
            <thead>
                <tr>
                    <th scope="col">"Course"</th>
                    <th scope="col" class="num">"Last minimum"</th>
                    <th scope="col" class="num">"Your difference"</th>
                    <th scope="col">"Status"</th>
                </tr>
            </thead>
            <tbody>
                {rows.into_iter().map(|r| ledger_row(catalog, r)).collect_view()}
            </tbody>
        </table>
    }
}

fn ledger_row(catalog: &'static Catalog, r: Row) -> impl IntoView {
    let cutoff = match r.cutoff {
        Cutoff::Minimum(z) => minus(&z.to_string()),
        Cutoff::Nqc => "NQC".to_string(),
    };
    let fmt = |v: u32| unipath_core::eligibility::format_ten_thousandths(v as i32);
    let (diff, diff_class, badge_class, icon, badge) = match (r.outcome, r.cutoff) {
        (Outcome::MeetsLastCutoff { margin }, _) => (
            format!("+{}", fmt(margin)),
            "diff figure diff--meets",
            "",
            "",
            String::new(),
        ),
        (Outcome::BelowLastCutoff { gap }, _) => (
            format!("−{}", fmt(gap)),
            "diff figure diff--below",
            "badge badge--below",
            "i-down",
            format!("Below by {}", fmt(gap)),
        ),
        (Outcome::NoCutoffPublished, _) => (
            "—".to_string(),
            "diff figure diff--nqc",
            "badge badge--nqc",
            "i-nqc",
            "No cut-off published".to_string(),
        ),
    };
    // Meets splits on the aptitude test; the grouping already decided which.
    let (badge_class, icon, badge) = if badge_class.is_empty() {
        if r.aptitude_test {
            (
                "badge badge--conditional",
                "i-test",
                "Conditional on aptitude test".to_string(),
            )
        } else {
            (
                "badge badge--meets",
                "i-check",
                "Meets last minimum".to_string(),
            )
        }
    } else {
        (badge_class, icon, badge)
    };
    let merit = r.all_island_merit.then_some(" · All-island merit");
    let why = SubjectsWhy(SubjectsWhyProps {
        catalog,
        course: r.course.clone(),
        outcome: r.subject,
    });
    view! {
        <tr>
            <td class="course">
                <a class="course__name" href=format!("/courses/{}/", course_slug(&r.course, &r.university))>{course_title(&r.course)}</a>
                <span class="uni">{r.university.clone()}{merit}</span>
                <a class="course__history" href=course_history_path(&r.course, &r.university)>
                    "Past intakes"
                    <span class="visually-hidden">
                        {format!(", {}, {}", course_title(&r.course), r.university)}
                    </span>
                </a>
                <SaveButton
                    item=Saved::Course(course_slug(&r.course, &r.university))
                    name=course_title(&r.course)
                />
                {why}
            </td>
            <td class="cutoff figure">{cutoff}</td>
            <td class=diff_class>{diff}</td>
            <td class="status">
                <span class=badge_class>
                    <Icon name=icon />
                    {badge}
                </span>
            </td>
        </tr>
    }
}

/// Most search matches shown at once.
const SEARCH_LIMIT: usize = 12;

/// Finds a course page by name or university. Runs on this device only.
#[component]
fn CourseSearch(catalog: &'static Catalog) -> impl IntoView {
    let all = search::entries(&catalog.courses);
    let query = RwSignal::new(String::new());
    let hits = move || {
        let q = query.get();
        let (found, total) = search::find(&all, &q, SEARCH_LIMIT);
        let found: Vec<search::Entry> = found.into_iter().cloned().collect();
        (q.trim().is_empty(), found, total)
    };
    view! {
        <div class="course-search" role="search">
            <label for="course-search">"Find a course page"</label>
            <input
                class="input"
                id="course-search"
                type="search"
                autocomplete="off"
                spellcheck="false"
                placeholder="Course or university, e.g. medicine peradeniya"
                aria-describedby="course-search-status"
                prop:value=move || query.get()
                on:input:target=move |ev| query.set(ev.target().value())
            />
            {move || {
                let (blank, found, total) = hits();
                let status = if blank {
                    String::new()
                } else if total == 0 {
                    "No course matches. Try fewer words.".to_string()
                } else if total > found.len() {
                    format!("Showing {} of {total}. Add a word to narrow it.", found.len())
                } else {
                    format!("{total} found.")
                };
                view! {
                    <p class="hint" id="course-search-status" aria-live="polite">{status}</p>
                    {(!found.is_empty()).then(|| view! {
                        <ul class="search-hits">
                            {found
                                .into_iter()
                                .map(|e| view! {
                                    <li>
                                        <a href=e.href>{e.title}</a>
                                        <span class="uni">{e.university}</span>
                                    </li>
                                })
                                .collect_view()}
                        </ul>
                    })}
                }
            }}
            <p class="hint"><a href="/courses/">"All course pages"</a></p>
        </div>
    }
}

/// Printed handbook pages start 7 PDF pages in.
const HANDBOOK_PAGE_OFFSET: u16 = 7;

/// The expandable "why" panel for one course's subject rule.
#[component]
fn SubjectsWhy(
    catalog: &'static Catalog,
    course: String,
    outcome: SubjectOutcome,
) -> impl IntoView {
    let (icon, status) = match outcome {
        SubjectOutcome::Meets => ("i-check", "Subjects: meet the rule"),
        SubjectOutcome::DoesNotMeet => ("i-down", "Subjects: do not meet the rule"),
        SubjectOutcome::Unknown(UnknownReason::SubjectsNotGiven) => {
            ("i-info", "Subjects: not entered")
        }
        SubjectOutcome::Unknown(UnknownReason::RuleNotEncoded) => {
            ("i-nqc", "Subjects: not checked here")
        }
    };
    let body = match catalog.requirements.get(&course) {
        None => view! {
            <p>"This course's subject rule is not in our data. Read it in the UGC handbook."</p>
        }
        .into_any(),
        Some(cr) => {
            let req = &cr.requirement;
            let lines = match (&cr.text, req.rule()) {
                (_, Rule::Unencoded { summary }) => vec![summary.clone()],
                (Some(text), _) => vec![text.clone()],
                (None, rule) => describe(rule, &|id| catalog.subject_name(id)),
            };
            let lead = match req.rule() {
                Rule::Unencoded { .. } => "Not checked here. The handbook rule, in short:",
                Rule::AnyOf(_) if lines.len() > 1 => "One of these:",
                Rule::AnyOf(_) => "Required:",
            };
            let from_text = cr.text.is_some() || matches!(req.rule(), Rule::Unencoded { .. });
            let also = req.also().to_vec();
            let pages = req.pages();
            let first = pages.first().copied().unwrap_or(0);
            let page_text = match pages {
                [one] => format!("page {one}"),
                many => format!(
                    "pages {}",
                    many.iter()
                        .map(u16::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            let href = format!(
                "{}#page={}",
                catalog.handbook_url,
                first + HANDBOOK_PAGE_OFFSET
            );
            let cite = format!(
                "UGC Student Handbook 2025/26, section {}, {page_text}",
                req.section()
            );
            view! {
                <p>{lead}</p>
                <ul>
                    {lines
                        .into_iter()
                        .map(|l| {
                            // `describe` joins the three slots with "; ".
                            let parts: Vec<String> = l.split("; ").map(str::to_string).collect();
                            if from_text || parts.len() < 2 {
                                view! { <li>{l}</li> }.into_any()
                            } else {
                                view! {
                                    <li>
                                        "All three:"
                                        <ul>{parts.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}</ul>
                                    </li>
                                }
                                .into_any()
                            }
                        })
                        .collect_view()}
                </ul>
                {(!also.is_empty()).then(|| view! {
                    <p>"Also required (not checked here):"</p>
                    <ul>{also.into_iter().map(|l| view! { <li>{l}</li> }).collect_view()}</ul>
                })}
                <p><a href=href rel="noopener">{cite}</a></p>
            }
            .into_any()
        }
    };
    view! {
        <details class=if outcome == SubjectOutcome::DoesNotMeet { "why why--fail" } else { "why" }>
            <summary>
                <Icon name=icon />
                {status}
            </summary>
            <div class="why__body">{body}</div>
        </details>
    }
}

#[component]
fn Footer() -> impl IntoView {
    view! {
        <footer class="footer">
            <p>
                "Cut-off data: "
                <a href=DATASET_URL rel="noopener">"Sri Lanka university cut-off marks"</a>
                " by Hirantha Sandaruwan Lakshan, licensed under "
                <a href=LICENCE_URL rel="noopener">"CC BY 4.0"</a>
                ". Changes: converted to exact figures, checked cell by cell against the "
                <a href="https://www.ugc.ac.lk/downloads/admissions/cutoff_2026/COP_2025_2026-ENGLISH_Final.pdf" rel="noopener">
                    "official UGC PDF"
                </a>
                ", aptitude-test marks corrected on 4 courses. Which streams may apply and A/L subject rules: "
                <a href="https://www.ugc.ac.lk/downloads/admissions/Handbook_2025_26/student_handbook_english.pdf" rel="noopener">
                    "UGC Student Handbook 2025/26"
                </a>
                "."
            </p>
            <p>
                "Past intakes (2016/17 to 2024/25, on each course page): "
                <a href="https://github.com/madukamalruk/sri-lanka-ugc-cutoffs-dataset" rel="noopener">
                    "Sri Lanka UGC cut-offs dataset"
                </a>
                " (MIT), extracted from the official UGC PDFs and spot-checked, not checked cell by cell."
            </p>
            <p>"Other routes: entry rules and next steps from each provider's official page or document, linked on every step with the date it was checked."</p>
            <p>"UniPath LK shows historical cut-offs. It does not predict or guarantee selection."</p>
            <p class="no-print">
                <a href=unipath_core::text::report_url("Z-score checker") rel="noopener">"Report an error"</a>
                " (opens GitHub; do not include your results) · "
                <a href="/changelog/">"Data changelog"</a>
                " · "
                <a href="/photography/">"Photography credits"</a>
            </p>
        </footer>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(r: [(&str, &str); 3]) -> [(String, String); 3] {
        r.map(|(s, g)| (s.to_string(), g.to_string()))
    }

    #[test]
    fn subjects_are_optional_but_all_or_nothing() {
        assert_eq!(
            read_subjects(&rows([("", ""), ("", ""), ("", "")])),
            Ok(None)
        );
        let ok = read_subjects(&rows([
            ("biology", "A"),
            ("chemistry", "B"),
            ("other", "S"),
        ]));
        assert!(matches!(ok, Ok(Some(_))));
        let partial = read_subjects(&rows([("biology", "A"), ("chemistry", ""), ("", "")]));
        assert_eq!(partial, Err(SUBJECTS_PARTIAL));
        let twice = read_subjects(&rows([("biology", "A"), ("biology", "B"), ("other", "S")]));
        assert_eq!(twice, Err(SUBJECTS_TWICE));
        let others = read_subjects(&rows([("biology", "A"), ("other", "B"), ("other", "S")]));
        assert!(matches!(others, Ok(Some(_))));
    }
}
