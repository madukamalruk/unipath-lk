//! Panel 07: the study guide drawer. Offline it answers ready questions from
//! `core::guide` on this device. Online it may also send a typed question to
//! `POST /api/guide`, and falls back to the ready answers on any failure.

use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use serde::{Deserialize, Serialize};
use unipath_core::eligibility::Outcome;
use unipath_core::guide::{self, BelowCourse, DISCLAIMER, Facts, Fee, Link, Question};
use unipath_core::text::course_title;

use crate::programmes_data::ProgrammeCatalog;
use crate::results::{Catalog, grouped_with};
use crate::share::{self, Saved};
use crate::{Icon, Profile, routes};

/// Longest question the Worker accepts; the input stops at the same length.
pub const MAX_QUESTION: usize = 500;
const UGC_PDF_LABEL: &str = "UGC cut-off PDF 2025/26";
const HANDBOOK_LABEL: &str = "UGC Student Handbook 2025/26";

/// Whether the drawer is open, and which control gets focus back on close.
#[derive(Clone, Copy)]
pub struct GuideState {
    pub open: RwSignal<bool>,
    opener: RwSignal<&'static str>,
}

impl GuideState {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            opener: RwSignal::new("guide-tab"),
        }
    }

    /// `opener` is the id of the control that opened it.
    pub fn show(self, opener: &'static str) {
        self.opener.set(opener);
        self.open.set(true);
    }

    fn close(self) {
        self.open.set(false);
        routes::focus(self.opener.get_untracked());
    }
}

/// `navigator.onLine`, kept current by the window's online/offline events.
#[derive(Clone, Copy)]
pub struct Online(pub RwSignal<bool>);

impl Online {
    pub fn watch() -> Self {
        let on = RwSignal::new(window().navigator().on_line());
        // The page lives as long as these listeners; they are never removed.
        let _ = window_event_listener(leptos::ev::online, move |_| on.set(true));
        let _ = window_event_listener(leptos::ev::offline, move |_| on.set(false));
        Self(on)
    }
}

/// "Online · Agentic ready" or "Offline · Deterministic ready", with an icon.
#[component]
pub fn StatusPill(#[prop(optional)] always_long: bool) -> impl IntoView {
    let Online(on) = expect_context::<Online>();
    let class = move || {
        let mode = if on.get() { "online" } else { "offline" };
        if always_long {
            format!("status-pill status-pill--{mode} status-pill--full")
        } else {
            format!("status-pill status-pill--{mode}")
        }
    };
    view! {
        <span class=class role="status">
            <svg class="icon" aria-hidden="true">
                <use href=move || if on.get() { "#icon-online" } else { "#icon-offline" }></use>
            </svg>
            {move || if on.get() { "Online" } else { "Offline" }}
            <span class="status-pill__long">
                {move || if on.get() { " · Agentic ready" } else { " · Deterministic ready" }}
            </span>
        </span>
    }
    .into_any()
}

/// The guide tab's mode marker: a dot plus hidden words, never colour alone.
#[component]
pub fn ModeIcon() -> impl IntoView {
    let Online(on) = expect_context::<Online>();
    view! {
        <span
            class=move || if on.get() { "status-dot status-dot--online" } else { "status-dot status-dot--offline" }
            aria-hidden="true"
        ></span>
        <span class="visually-hidden">
            {move || if on.get() { ", online" } else { ", offline: ready answers only" }}
        </span>
    }
}

#[derive(Clone, PartialEq)]
enum Msg {
    User(String),
    Answer {
        lines: Vec<String>,
        links: Vec<Link>,
        /// Online answers: the model's checklist and the facts to check.
        checklist: Vec<String>,
        missing: Vec<String>,
        live: bool,
    },
    Notice(String),
}

#[derive(Deserialize)]
struct Reply {
    answer: String,
    #[serde(default)]
    checklist: Vec<String>,
    #[serde(default)]
    missing: Vec<String>,
    #[serde(default)]
    sources: Vec<SourceRef>,
}

#[derive(Deserialize)]
struct SourceRef {
    label: String,
    url: String,
}

/// What the offline guide may use, built from the curated data and, when the
/// student has checked, their results on this device.
fn facts(
    catalog: &Catalog,
    programmes: Option<&ProgrammeCatalog>,
    profile: Option<&Profile>,
) -> Facts {
    let below = profile.map(|p| {
        grouped_with(
            catalog,
            Some(p.stream),
            p.district,
            p.z,
            p.subjects.as_ref(),
        )
        .below
        .into_iter()
        .filter_map(|r| match r.outcome {
            Outcome::BelowLastCutoff { gap } => Some(BelowCourse {
                course: course_title(&r.course),
                university: r.university,
                gap,
            }),
            _ => None,
        })
        .collect()
    });
    let private_fees = programmes
        .map(|c| {
            c.info
                .iter()
                .filter(|p| p.provider_kind == "private")
                .map(|p| Fee {
                    programme: p.name.clone(),
                    provider: p.provider.clone(),
                    summary: p.fee_summary.clone(),
                    source_url: p.source_url.clone(),
                    checked_on: p.checked_on.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    Facts {
        cutoff_source: Link {
            label: UGC_PDF_LABEL.into(),
            url: catalog.source_url.clone(),
        },
        handbook: Link {
            label: HANDBOOK_LABEL.into(),
            url: catalog.handbook_url.clone(),
        },
        below,
        private_fees,
    }
}

/// The JSON body for `/api/guide`: the question and, only if the student
/// ticked the box, the public ids of their shortlist. Nothing else.
pub fn request_body(question: &str, saved: &[Saved], include_ids: bool) -> String {
    let (mut courses, mut programmes) = (Vec::new(), Vec::new());
    if include_ids {
        for s in saved {
            match s {
                Saved::Course(slug) => courses.push(slug.clone()),
                Saved::Route(ids) => programmes.extend(ids.iter().cloned()),
            }
        }
    }
    #[derive(Serialize)]
    struct Body<'a> {
        question: &'a str,
        course_slugs: Vec<String>,
        programme_ids: Vec<String>,
    }
    serde_json::to_string(&Body {
        question: question.trim(),
        course_slugs: courses,
        programme_ids: programmes,
    })
    .unwrap_or_default()
}

/// `Err(status)`: 0 for a network or parse failure, else the HTTP status.
async fn post_guide(body: String) -> Result<Reply, u16> {
    use leptos::__reexports::wasm_bindgen_futures::JsFuture;
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&JsValue::from_str(&body));
    let headers = web_sys::Headers::new().map_err(|_| 0u16)?;
    headers
        .set("content-type", "application/json")
        .map_err(|_| 0u16)?;
    init.set_headers(&headers);
    let req = web_sys::Request::new_with_str_and_init("/api/guide", &init).map_err(|_| 0u16)?;
    let resp: web_sys::Response = JsFuture::from(window().fetch_with_request(&req))
        .await
        .map_err(|_| 0u16)?
        .dyn_into()
        .map_err(|_| 0u16)?;
    if !resp.ok() {
        return Err(resp.status());
    }
    let text = JsFuture::from(resp.text().map_err(|_| 0u16)?)
        .await
        .map_err(|_| 0u16)?
        .as_string()
        .ok_or(0u16)?;
    serde_json::from_str(&text).map_err(|_| 0u16)
}

fn failure_text(status: u16) -> String {
    match status {
        429 => "Too many questions in a minute. Wait a moment, or use a ready answer below.".into(),
        400 | 413 => "That question could not be sent. Keep it under 500 characters.".into(),
        _ => "The live guide is not available right now. Ready answers below work on this device."
            .into(),
    }
}

#[component]
pub fn Guide(
    catalog: &'static Catalog,
    programmes: Option<&'static ProgrammeCatalog>,
    profile: RwSignal<Option<Profile>>,
) -> impl IntoView {
    let gs = expect_context::<GuideState>();
    let Online(on) = expect_context::<Online>();
    let st = expect_context::<share::State>();
    let thread = RwSignal::new(Vec::<Msg>::new());
    let draft = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let include_ids = RwSignal::new(false);
    let aside = NodeRef::<leptos::html::Aside>::new();

    Effect::new(move |_| {
        if gs.open.get() {
            request_animation_frame(|| routes::focus("guide-close"));
        }
    });

    let ask_ready = move |q: Question| {
        let f = facts(catalog, programmes, profile.get_untracked().as_ref());
        let a = guide::answer(q, &f);
        thread.update(|t| {
            t.push(Msg::User(q.text().into()));
            t.push(Msg::Answer {
                lines: a.lines,
                links: a.links,
                checklist: vec![],
                missing: vec![],
                live: false,
            });
        });
    };

    let send = move || {
        let q = draft.get_untracked();
        if q.trim().is_empty() || pending.get_untracked() {
            return;
        }
        let body = request_body(&q, &st.saved.get_untracked(), include_ids.get_untracked());
        thread.update(|t| t.push(Msg::User(q.trim().to_string())));
        draft.set(String::new());
        pending.set(true);
        leptos::task::spawn_local(async move {
            let msg = match post_guide(body).await {
                Ok(r) => Msg::Answer {
                    lines: vec![r.answer],
                    links: r
                        .sources
                        .into_iter()
                        .map(|s| Link {
                            label: s.label,
                            url: s.url,
                        })
                        .collect(),
                    checklist: r.checklist,
                    missing: r.missing,
                    live: true,
                },
                Err(status) => Msg::Notice(failure_text(status)),
            };
            thread.update(|t| t.push(msg));
            pending.set(false);
        });
    };

    let on_key = move |ev: KeyboardEvent| match ev.key().as_str() {
        "Escape" => {
            ev.prevent_default();
            gs.close();
        }
        "Tab" => {
            let Some(root) = aside.get() else { return };
            let Ok(list) = root.query_selector_all(
                "button:not([disabled]), a[href], input:not([disabled]), textarea:not([disabled])",
            ) else {
                return;
            };
            let n = list.length();
            let (Some(first), Some(last)) = (list.item(0), list.item(n.saturating_sub(1))) else {
                return;
            };
            let active = document().active_element().map(JsValue::from);
            let edge = if ev.shift_key() { &first } else { &last };
            if active.as_ref() == Some(&JsValue::from(edge.clone())) {
                let target = if ev.shift_key() { last } else { first };
                if let Ok(el) = target.dyn_into::<web_sys::HtmlElement>() {
                    ev.prevent_default();
                    let _ = el.focus();
                }
            }
        }
        _ => {}
    };

    // One delegated listener for every ready question keeps the WASM small.
    let on_quick = move |ev: leptos::ev::MouseEvent| {
        let q = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("button[data-q]").ok().flatten())
            .and_then(|b| b.get_attribute("data-q"))
            .and_then(|i| i.parse::<usize>().ok())
            .and_then(|i| Question::ALL.get(i).copied());
        if let Some(q) = q {
            ask_ready(q);
        }
    };

    view! {
        <Show when=move || gs.open.get()>
            <button
                class="guide-scrim"
                type="button"
                tabindex="-1"
                aria-label="Close study guide"
                on:click=move |_| gs.close()
            ></button>
            <aside
                class="guide"
                id="guide"
                role="dialog"
                aria-modal="true"
                aria-labelledby="guide-title"
                node_ref=aside
                on:keydown=on_key
            >
                <div class="guide__head">
                    <div class="guide__title-row">
                        <div class="section-head__meta">
                            <span class="section-num">"07"</span>
                            <h2 id="guide-title" class="guide__title">"AI Study Guide"</h2>
                        </div>
                        <button
                            class="menu-toggle guide__close"
                            id="guide-close"
                            type="button"
                            aria-label="Close study guide"
                            on:click=move |_| gs.close()
                        >
                            <Icon name="icon-close" />
                        </button>
                    </div>
                    <StatusPill always_long=true />
                    <p class="guide__mode-note">
                        {move || if on.get() {
                            "Typed questions go to the live guide (Workers AI, built with Llama). Only the question you type is sent — never your Z-score, district, subjects or money figures. Ready questions are answered on this device."
                        } else {
                            "No connection. Answers come from rules and the data saved on this device, so they are the same every time."
                        }}
                    </p>
                </div>
                <div class="guide__body" aria-live="polite">
                    {move || {
                        thread
                            .get()
                            .iter()
                            .map(|m| view! { <div class="guide-item" inner_html=msg_html(m)></div> })
                            .collect_view()
                    }}
                    {move || pending.get().then(|| view! {
                        <p class="guide-msg guide-msg--guide hint">"Checking our data…"</p>
                    })}
                    <ul
                        class="guide-quick"
                        aria-label="Ready questions"
                        on:click=on_quick
                        inner_html=quick_html()
                    ></ul>
                </div>
                <div class="guide__foot">
                    {move || if on.get() {
                        view! {
                            <form
                                class="guide__composer"
                                on:submit=move |ev| {
                                    ev.prevent_default();
                                    send();
                                }
                            >
                                <label for="guide-question" class="visually-hidden">"Your question"</label>
                                <input
                                    class="input"
                                    id="guide-question"
                                    type="text"
                                    autocomplete="off"
                                    maxlength=MAX_QUESTION.to_string()
                                    placeholder="Ask about courses, cut-offs or costs"
                                    prop:value=move || draft.get()
                                    on:input:target=move |ev| draft.set(ev.target().value())
                                />
                                <button
                                    class="button"
                                    type="submit"
                                    prop:disabled=move || pending.get()
                                >
                                    <Icon name="icon-send" />
                                    <span class="visually-hidden">"Send question"</span>
                                </button>
                            </form>
                            <label class="guide__ids">
                                <input
                                    type="checkbox"
                                    prop:checked=move || include_ids.get()
                                    on:change:target=move |ev| include_ids.set(ev.target().checked())
                                />
                                " Also send my shortlist's course and route IDs (public names only, no results)"
                            </label>
                        }
                        .into_any()
                    } else {
                        view! {
                            <button class="button button--quiet" type="button" disabled>
                                <Icon name="icon-offline" />
                                "Typing a question needs a connection"
                            </button>
                        }
                        .into_any()
                    }}
                    <p class="guide__disclaimer">
                        "The guide can be wrong. Cut-offs are historical 2025/26 facts — not a prediction. Check the linked source."
                    </p>
                </div>
            </aside>
        </Show>
    }
    .into_any()
}

/// Links the guide may show: official https documents, or one of this site's
/// course pages. Anything else (javascript:, other paths) is dropped.
fn safe_link(url: &str) -> bool {
    if url.starts_with("https://") {
        return true;
    }
    url.strip_prefix("/courses/").is_some_and(|slug| {
        let slug = slug.trim_end_matches('/');
        !slug.is_empty()
            && slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}

/// Text made safe to place inside HTML elements and quoted attributes.
fn esc(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

fn icon_html(name: &str) -> String {
    format!(r##"<svg class="icon" aria-hidden="true"><use href="#{name}"></use></svg>"##)
}

/// The ready questions as buttons; `data-q` is the index into `Question::ALL`.
fn quick_html() -> String {
    Question::ALL
        .iter()
        .enumerate()
        .map(|(i, q)| {
            format!(
                r#"<li><button type="button" class="button button--secondary" data-q="{i}">{}<span>{}</span></button></li>"#,
                icon_html("icon-spark"),
                esc(q.text())
            )
        })
        .collect()
}

fn list_html(tag: &str, title: &str, items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let lis: String = items
        .iter()
        .map(|l| format!("<li>{}</li>", esc(l)))
        .collect();
    format!("<p><strong>{title}</strong></p><{tag}>{lis}</{tag}>")
}

/// One thread message as HTML. Every piece of text is escaped, and links are
/// limited by `safe_link`, so model output cannot add markup or scripts.
fn msg_html(m: &Msg) -> String {
    match m {
        Msg::User(q) => format!(
            r#"<div class="guide-msg guide-msg--user"><span class="visually-hidden">You asked: </span><p>{}</p></div>"#,
            esc(q)
        ),
        Msg::Notice(t) => format!(
            r#"<p class="guide-msg guide-msg--guide notice" role="note">{}</p>"#,
            esc(t)
        ),
        Msg::Answer {
            lines,
            links,
            checklist,
            missing,
            live,
        } => {
            let who = if *live {
                "Live guide"
            } else {
                "Ready answer · on this device"
            };
            let body: String = lines.iter().map(|l| format!("<p>{}</p>", esc(l))).collect();
            let sources: String = links
                .iter()
                .filter(|l| safe_link(&l.url))
                .map(|l| {
                    format!(
                        r#"<a class="stamp" href="{}" rel="noopener">{}{}</a>"#,
                        esc(&l.url),
                        icon_html("i-cal"),
                        esc(&l.label)
                    )
                })
                .collect();
            format!(
                r#"<div class="guide-msg guide-msg--guide"><span class="hint">{who}</span>{body}{}{}<p class="guide-msg__sources">{sources}</p><p class="hint">{}</p></div>"#,
                list_html("ol", "Next steps", checklist),
                list_html("ul", "Check these yourself", missing),
                esc(DISCLAIMER)
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_official_or_course_page_links_are_shown() {
        assert!(safe_link("https://www.ugc.ac.lk/x.pdf"));
        assert!(safe_link("/courses/medicine-university-of-colombo/"));
        assert!(!safe_link("http://example.com"));
        assert!(!safe_link("javascript:alert(1)"));
        assert!(!safe_link("/courses/../admin"));
        assert!(!safe_link("//evil.example/"));
    }

    #[test]
    fn request_body_sends_only_the_question_unless_ids_are_ticked() {
        let saved = vec![
            Saved::Course("medicine-university-of-colombo".into()),
            Saved::Route(vec!["sliate-hndit".into(), "ousl-bse".into()]),
        ];
        let v: serde_json::Value =
            serde_json::from_str(&request_body("  What is NQC? ", &saved, false)).unwrap();
        assert_eq!(v["question"], "What is NQC?");
        assert_eq!(v["course_slugs"], serde_json::json!([]));
        assert_eq!(v["programme_ids"], serde_json::json!([]));
        assert_eq!(v.as_object().unwrap().len(), 3);

        let v: serde_json::Value = serde_json::from_str(&request_body("Q", &saved, true)).unwrap();
        assert_eq!(
            v["course_slugs"],
            serde_json::json!(["medicine-university-of-colombo"])
        );
        assert_eq!(
            v["programme_ids"],
            serde_json::json!(["sliate-hndit", "ousl-bse"])
        );
    }

    #[test]
    fn model_text_cannot_add_markup() {
        let html = msg_html(&Msg::Answer {
            lines: vec!["<img src=x onerror=alert(1)>".into()],
            links: vec![
                Link {
                    label: "<b>UGC</b>".into(),
                    url: "https://ugc.ac.lk/a\"onclick=\"x".into(),
                },
                Link {
                    label: "bad".into(),
                    url: "javascript:alert(1)".into(),
                },
            ],
            checklist: vec!["a & b".into()],
            missing: vec![],
            live: true,
        });
        assert!(!html.contains("<img"));
        assert!(!html.contains("<b>"));
        assert!(!html.contains("\"onclick"));
        assert!(!html.contains("javascript:"));
        assert!(html.contains("a &amp; b"));
        assert!(html.contains("&lt;img"));
        assert!(!html.contains("Check these yourself"));
    }

    #[test]
    fn quick_buttons_index_every_ready_question() {
        let html = quick_html();
        for (i, q) in Question::ALL.iter().enumerate() {
            assert!(html.contains(&format!("data-q=\"{i}\"")));
            assert!(html.contains(&esc(q.text())));
        }
    }

    #[test]
    fn failures_point_back_to_ready_answers() {
        assert!(failure_text(503).contains("Ready answers"));
        assert!(failure_text(0).contains("Ready answers"));
        assert!(failure_text(429).contains("Too many"));
    }
}
