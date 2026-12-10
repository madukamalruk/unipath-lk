//! "Your shortlist and plan": up to three saved courses or routes side by
//! side, next steps, printing, a share link and "Clear my data". Everything
//! here is worked out on this device.

use leptos::prelude::*;
use unipath_core::eligibility::{Cutoff, Outcome, check, format_ten_thousandths};
use unipath_core::text::{course_history_path, course_slug, course_title};

use crate::artwork::EmptyShortlistArt;
use crate::programmes_data::ProgrammeCatalog;
use crate::results::Catalog;
use crate::routes::{self, Known};
use crate::share::{self, SaveButton, Saved, State};
use crate::{Icon, Profile, minus};

/// Badge class, icon and words for one saved course against the profile.
fn course_status(outcome: Outcome, aptitude_test: bool) -> (&'static str, &'static str, String) {
    let fmt = |v: u32| format_ten_thousandths(v as i32);
    match outcome {
        Outcome::MeetsLastCutoff { .. } if aptitude_test => (
            "badge badge--conditional",
            "i-test",
            "Conditional on aptitude test".to_string(),
        ),
        Outcome::MeetsLastCutoff { .. } => (
            "badge badge--meets",
            "i-check",
            "Meets last minimum".to_string(),
        ),
        Outcome::BelowLastCutoff { gap } => (
            "badge badge--below",
            "i-down",
            format!("Below by {}", fmt(gap)),
        ),
        Outcome::NoCutoffPublished => (
            "badge badge--nqc",
            "i-nqc",
            "No cut-off published".to_string(),
        ),
    }
}

#[component]
fn SavedCourse(catalog: &'static Catalog, slug: String, profile: Option<Profile>) -> impl IntoView {
    let found = catalog
        .courses
        .iter()
        .find(|c| course_slug(c.course(), c.university()) == slug);
    let item = Saved::Course(slug.clone());
    let Some(c) = found else {
        return view! {
            <article class="leaf compare__item">
                <p>"This course is no longer in our data."</p>
                <SaveButton item name="this course".to_string() />
            </article>
        }
        .into_any();
    };
    let title = course_title(c.course());
    let facts = match profile {
        None => view! { <p class="hint">"Enter your details to compare with last intake's minimum."</p> }
            .into_any(),
        Some(p) => {
            let cutoff = match c.cutoff(p.district) {
                Cutoff::Minimum(z) => minus(&z.to_string()),
                Cutoff::Nqc => "NQC".to_string(),
            };
            let outcome = check(c, p.district, p.z).outcome;
            let diff = match outcome {
                Outcome::MeetsLastCutoff { margin } => {
                    format!("+{}", format_ten_thousandths(margin as i32))
                }
                Outcome::BelowLastCutoff { gap } => {
                    format!("−{}", format_ten_thousandths(gap as i32))
                }
                Outcome::NoCutoffPublished => "—".to_string(),
            };
            let (class, icon, words) = course_status(outcome, c.aptitude_test());
            view! {
                <dl class="compare__facts">
                    <dt>{format!("2025/26 minimum, {}", p.district.name())}</dt>
                    <dd class="figure">{cutoff}</dd>
                    <dt>"Your difference"</dt>
                    <dd class="figure">{diff}</dd>
                </dl>
                <p><span class=class><Icon name=icon />{words}</span></p>
            }
            .into_any()
        }
    };
    view! {
        <article class="leaf compare__item">
            <p class="compare__kind">"University course"</p>
            <h3><a href=format!("/courses/{slug}/")>{title.clone()}</a></h3>
            <p class="route__sub">{c.university().to_string()}</p>
            {facts}
            <p class="compare__history">
                <a href=course_history_path(c.course(), c.university())>
                    "Past intakes"
                    <span class="visually-hidden">{format!(", {title}")}</span>
                </a>
            </p>
            <SaveButton item name=title />
        </article>
    }
    .into_any()
}

#[component]
fn SavedRoute(
    programmes: Option<&'static ProgrammeCatalog>,
    ids: Vec<String>,
    known: Known,
) -> impl IntoView {
    let st = expect_context::<State>();
    let item = Saved::Route(ids.clone());
    let found = programmes.and_then(|cat| {
        routes::with_student(&known, &st, |s| routes::find_saved(cat, &ids, s)).map(|f| (cat, f))
    });
    let Some((cat, (route, fix))) = found else {
        return view! {
            <article class="leaf compare__item">
                <p>"This route is no longer in our data."</p>
                <SaveButton item name="this route".to_string() />
            </article>
        }
        .into_any();
    };
    let (title, sub) = routes::route_title(cat, &route);
    let (class, icon, words) = routes::status_badge(route.status());
    let steps: Vec<String> = route
        .steps
        .iter()
        .map(|s| cat.info[s.programme].name.clone())
        .collect();
    view! {
        <article class="leaf compare__item">
            <p class="compare__kind">"Other route"</p>
            <h3>{title.clone()}</h3>
            <p class="route__sub">{sub}</p>
            // A direct entry is its own title; list steps only for a path.
            {(steps.len() > 1).then(|| view! {
                <ol class="compare__steps">
                    {steps.into_iter().map(|n| view! { <li>{n}</li> }).collect_view()}
                </ol>
            })}
            <p><span class=class><Icon name=icon />{words}</span></p>
            {routes::fix_line(&fix).map(|t| view! {
                <p class="fix"><Icon name="i-info" />" "<span>{t}</span></p>
            })}
            <SaveButton item name=title />
        </article>
    }
    .into_any()
}

#[component]
pub fn PlanPanel(
    catalog: &'static Catalog,
    programmes: Option<&'static ProgrammeCatalog>,
    profile: Signal<Option<Profile>>,
    student: Signal<Known>,
) -> impl IntoView {
    let st = expect_context::<State>();
    let link = RwSignal::new(String::new());
    let make_link = move |_| {
        let location = window().location();
        let _ = location.set_hash(&share::encode(&st.snapshot()));
        link.set(location.href().unwrap_or_default());
    };
    let keep_change = move |ev| {
        let on = event_target_checked(&ev);
        st.keep.set(on);
        if on {
            share::store(&st.saved.get_untracked());
        } else {
            share::forget();
        }
    };
    let summary = move || {
        profile.get().map(|p| {
            format!(
                "{} stream, {} district, Z {}.",
                p.stream.name(),
                p.district.name(),
                minus(&p.z.to_string())
            )
        })
    };
    view! {
        <section class="plan" aria-labelledby="plan-title">
            <crate::SectionHead num="04" crumb="Shortlist & plan" title="Your shortlist and plan" id="plan-title" />
            <p class="group__note">
                {format!(
                    "Save up to {} courses or routes with the Save buttons to compare them here.",
                    share::MAX_SAVED
                )}
            </p>
            {move || summary().map(|t| view! { <p class="summary-line">{t}</p> })}
            <div class="compare" aria-live="polite">
                {move || {
                    let saved = st.saved.get();
                    if saved.is_empty() {
                        return view! {
                            <div class="leaf empty-panel">
                                <EmptyShortlistArt />
                                <p class="empty">"Nothing saved yet. Save up to three courses or alternative routes to compare them side by side."</p>
                            </div>
                        }.into_any();
                    }
                    let p = profile.get();
                    let known = student.get();
                    saved
                        .into_iter()
                        .map(|item| match item {
                            Saved::Course(slug) => {
                                view! { <SavedCourse catalog slug profile=p.clone() /> }.into_any()
                            }
                            Saved::Route(ids) => {
                                view! { <SavedRoute programmes ids known=known.clone() /> }
                                    .into_any()
                            }
                        })
                        .collect_view()
                        .into_any()
                }}
            </div>
            <h3 class="plan__heading">"Next steps"</h3>
            <ol class="plan__steps">
                <li>"Open each course or route's source and read its rules: they can change."</li>
                <li>"Fees and application dates are not in our data yet. Ask each provider, then try the figures under \"Can you afford it?\"."</li>
                <li>"Cut-offs above are the 2025/26 intake's minimums. This year's will be different."</li>
            </ol>
            <div class="plan__actions no-print">
                <button class="button" type="button" on:click=move |_| { let _ = window().print(); }>
                    <Icon name="icon-print" />
                    " Print or save as PDF"
                </button>
                <button class="button button--quiet" type="button" on:click=make_link>
                    <Icon name="icon-share" />
                    " Make a share link"
                </button>
            </div>
            {move || (!link.get().is_empty()).then(|| view! {
                <div class="field no-print">
                    <label for="share-link">"Share link"</label>
                    <input class="input" id="share-link" readonly prop:value=link.get() aria-describedby="share-link-hint" />
                    <span class="hint" id="share-link-hint">
                        "Everything you entered is in the part after #. Browsers never send that part to a server. Anyone you give the link to can see what you entered."
                    </span>
                </div>
            })}
            <div class="leaf plan__device no-print">
                <label class="check">
                    <input type="checkbox" prop:checked=move || st.keep.get() on:change=keep_change />
                    " Keep my shortlist on this device"
                </label>
                <span class="hint">"Off unless you turn it on. Only the shortlist is kept, in this browser."</span>
                <button class="button button--quiet" type="button" on:click=move |_| share::clear_my_data()>
                    "Clear my data"
                </button>
                <span class="hint">"Empties this site's storage in this browser and reloads a blank page."</span>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_course_status_names_the_gap() {
        let (class, icon, words) = course_status(Outcome::BelowLastCutoff { gap: 1234 }, false);
        assert_eq!(
            (class, icon, words.as_str()),
            ("badge badge--below", "i-down", "Below by 0.1234")
        );
        assert_eq!(
            course_status(Outcome::MeetsLastCutoff { margin: 5 }, true).2,
            "Conditional on aptitude test"
        );
        assert_eq!(course_status(Outcome::NoCutoffPublished, false).1, "i-nqc");
    }
}
