mod results;
mod text;

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use unipath_core::eligibility::{Cutoff, District, Outcome, ZScore, ZScoreError};
use unipath_core::streams::Stream;

use results::{Catalog, Groups, Row, grouped};
use text::{course_title, long_date};

/// Publication date of the UGC cut-off PDF (see data/sources.json).
const UGC_PUBLISHED: &str = "31 Jul 2026";
const DATASET_URL: &str = "https://hirantha.me/updates/university-cutoff-marks";
const LICENCE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";
const THEME_KEY: &str = "unipath-theme";

fn main() {
    leptos::mount::mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let body = match Catalog::embedded() {
        // The catalogue lives as long as the page; leaking gives the
        // closures below a plain `&'static` to read from.
        Ok(catalog) => Checker(CheckerProps {
            catalog: Box::leak(Box::new(catalog)),
        })
        .into_any(),
        Err(e) => view! {
            <main class="page">
                <div class="notice" role="alert">
                    <p><strong>"The cut-off data could not be read."</strong>" "{e}</p>
                </div>
            </main>
        }
        .into_any(),
    };
    view! {
        <Shell />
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
                <a class="wordmark" href="/">"UniPath "<span>"LK"</span></a>
                <nav class="nav" aria-label="Main">
                    <a href="/" aria-current="page">"Z-score checker"</a>
                </nav>
                <button class="theme-toggle" type="button" on:click=next>
                    <svg class="icon" aria-hidden="true"><use href="#i-theme"></use></svg>
                    <span class="visually-hidden">"Colour theme: "</span>
                    {label}
                </button>
            </div>
        </header>
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Profile {
    stream: Stream,
    district: District,
    z: ZScore,
}

fn z_error_text(e: ZScoreError) -> &'static str {
    match e {
        ZScoreError::NotANumber => "Enter a number, for example 1.6500.",
        ZScoreError::TooManyDecimals => "Use at most 4 decimal places, as on your result sheet.",
        ZScoreError::OutOfRange => "A Z-score is between −5 and 5.",
    }
}

#[component]
fn Checker(catalog: &'static Catalog) -> impl IntoView {
    let stream_in = RwSignal::new(String::new());
    let district_in = RwSignal::new(String::new());
    let z_in = RwSignal::new(String::new());
    let stream_err = RwSignal::new(None::<&'static str>);
    let district_err = RwSignal::new(None::<&'static str>);
    let z_err = RwSignal::new(None::<&'static str>);
    let profile = RwSignal::new(None::<Profile>);
    let show_all = RwSignal::new(false);

    let on_submit = move |ev: SubmitEvent| {
        // Never let the browser submit: the inputs have no `name`, and
        // nothing about the student leaves this page.
        ev.prevent_default();
        let stream = Stream::from_id(&stream_in.get());
        let district = district_in.get().parse::<District>().ok();
        let z_text = z_in.get().trim().replace('−', "-");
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
        // Clear old results on an error so they are never shown beside
        // inputs they do not belong to.
        profile.set(match (stream, district, z) {
            (Some(stream), Some(district), Ok(z)) => Some(Profile {
                stream,
                district,
                z,
            }),
            _ => None,
        });
    };

    view! {
        <main class="page" id="main">
            <div class="layout-split">
                <div class="sticky">
                    <h1 class="page-title">"Check your Z-score"</h1>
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
                                <option value="" selected>"Choose your stream"</option>
                                {Stream::ALL
                                    .iter()
                                    .map(|s| view! { <option value=s.id()>{s.name()}</option> })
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
                                <option value="" selected>"Choose your district"</option>
                                {District::ALL
                                    .iter()
                                    .map(|d| view! { <option value=d.name()>{d.name()}</option> })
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
                    <h2 class="visually-hidden" id="results-title">"Results"</h2>
                    <div aria-live="polite">
                        {move || match profile.get() {
                            None => view! {
                                <p class="empty">
                                    "Choose your stream and district and enter your Z-score to see last intake's minimum for every course open to your stream."
                                </p>
                            }
                            .into_any(),
                            Some(p) => view! { <Results catalog p show_all /> }.into_any(),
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
        </main>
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
fn Results(catalog: &'static Catalog, p: Profile, show_all: RwSignal<bool>) -> impl IntoView {
    let mine = grouped(catalog, Some(p.stream), p.district, p.z);
    let all = grouped(catalog, None, p.district, p.z);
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
            (mine_n, format!("open to {}", p.stream.name()))
        };
        view! {
            <strong>{n}" courses"</strong>
            {format!(" {scope}, for {} district at Z {}", p.district.name(), minus(&p.z.to_string()))}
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
                {format!("Open to {} ({mine_n})", p.stream.name())}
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
                <strong>"Subject requirements are not checked yet."</strong>
                " Which streams may apply comes from the UGC handbook. Confirm the required A/L subjects for each course in the handbook before you apply."
            </p>
        </div>
        {move || group_views(groups(), p.district)}
    }
}

fn group_views(g: Groups, district: District) -> impl IntoView {
    view! {
        <Group
            title="Meets last intake's minimum"
            note=None
            rows=g.meets
        />
        <Group
            title="Conditional on an aptitude test"
            note=Some("Your Z-score meets last intake's minimum, but these courses also select through a practical or aptitude test. Passing the test is required.".to_string())
            rows=g.conditional
        />
        <Group title="Below last intake's minimum" note=None rows=g.below />
        <NqcGroup rows=g.nqc district />
    }
}

#[component]
fn Group(title: &'static str, note: Option<String>, rows: Vec<Row>) -> impl IntoView {
    (!rows.is_empty()).then(|| {
        view! {
            <div class="group">
                <div class="group__head">
                    <h2>{title}</h2>
                    <span class="count">{rows.len()}</span>
                </div>
                {note.map(|n| view! { <p class="group__note">{n}</p> })}
                <div class="leaf">
                    <Ledger rows />
                </div>
            </div>
        }
    })
}

#[component]
fn NqcGroup(rows: Vec<Row>, district: District) -> impl IntoView {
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
                    <Ledger rows />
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
fn Ledger(rows: Vec<Row>) -> impl IntoView {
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
                {rows.into_iter().map(ledger_row).collect_view()}
            </tbody>
        </table>
    }
}

fn ledger_row(r: Row) -> impl IntoView {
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
    view! {
        <tr>
            <td class="course">
                <span class="course__name">{course_title(&r.course)}</span>
                <span class="uni">{r.university}{merit}</span>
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
                ", aptitude-test marks corrected on 4 courses. Which streams may apply to each course: "
                <a href="https://www.ugc.ac.lk/downloads/admissions/Handbook_2025_26/student_handbook_english.pdf" rel="noopener">
                    "UGC Student Handbook 2025/26"
                </a>
                "."
            </p>
            <p>"UniPath LK shows historical cut-offs. It does not predict or guarantee selection."</p>
        </footer>
    }
}
