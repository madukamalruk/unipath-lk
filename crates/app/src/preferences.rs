//! UGC preference order helper: accessible ranked draft of Uni-Codes with
//! verified 2025/26 handbook warnings (never auto-removing choices).

use leptos::prelude::*;
use unipath_core::eligibility::{Outcome, check, format_ten_thousandths};
use unipath_core::preferences::{
    AddError, ItemWarning, ListWarning, MAX_UGC_PREFERENCES, PreferenceCandidate, add_key,
    evaluate_order, move_down, move_up,
};
use unipath_core::requirements::{UnknownReason, evaluate};
use unipath_core::text::{course_slug, course_title};

use crate::results::Catalog;
use crate::routes::{focus, focus_tab};
use crate::share::{Saved, State};
use crate::workspace::Tab;
use crate::{Icon, Profile, artwork};

fn warning_badge(w: &ItemWarning) -> (&'static str, &'static str, String) {
    match w {
        ItemWarning::SubjectRuleFailed => (
            "badge badge--below",
            "icon-below",
            "Subjects do not meet UGC entry rule".to_string(),
        ),
        ItemWarning::SubjectRuleUnknown => (
            "badge badge--unknown",
            "icon-unknown",
            "Check A/L & O/L rules in handbook".to_string(),
        ),
        ItemWarning::AptitudeTestRequired => (
            "badge badge--conditional",
            "icon-aptitude",
            "Practical / aptitude test required (apply before notice deadline)".to_string(),
        ),
        ItemWarning::AllIslandMerit => (
            "badge badge--nqc",
            "icon-info",
            "All-island merit only (no district quota)".to_string(),
        ),
        ItemWarning::BelowLastCutoff { gap } => (
            "badge badge--below",
            "icon-below",
            format!(
                "Below 2025/26 cut-off by {} (still allowed under Section 3.1)",
                format_ten_thousandths(*gap as i32)
            ),
        ),
        ItemWarning::NoCutoffPublished => (
            "badge badge--nqc",
            "icon-nqc",
            "No 2025/26 cut-off published (NQC)".to_string(),
        ),
        ItemWarning::DuplicateUniCode { code } => (
            "badge badge--below",
            "icon-shortfall",
            format!("Duplicate Uni-Code {code}: UGC forbids entering the same code twice"),
        ),
    }
}

fn format_draft_text(rows: &[(usize, Option<String>, String, String)]) -> String {
    rows.iter()
        .map(|(rank, code, course, uni)| {
            let tag = code.as_deref().unwrap_or("----");
            format!("{rank:>2}. [{tag}] {} — {uni}", course_title(course))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn focus_button_after_move(id: String) {
    request_animation_frame(move || focus(&id));
}

#[component]
pub fn PreferencesPanel(
    catalog: &'static Catalog,
    profile: Signal<Option<Profile>>,
) -> impl IntoView {
    let st = expect_context::<State>();
    let active_tab = expect_context::<RwSignal<Tab>>();

    let order = RwSignal::new(Vec::<String>::new());
    let picker_query = RwSignal::new(String::new());
    let selected_slug = RwSignal::new(String::new());
    let announcement = RwSignal::new(String::new());

    // Pre-seed once from saved shortlist university courses if draft is empty.
    Effect::new(move |_| {
        if order.get_untracked().is_empty() {
            let from_saved: Vec<String> = st
                .saved
                .get()
                .into_iter()
                .filter_map(|item| match item {
                    Saved::Course(slug) => Some(slug),
                    Saved::Route(_) => None,
                })
                .collect();
            if !from_saved.is_empty() {
                order.set(from_saved);
            }
        }
    });

    let shortlist_course_count = move || {
        st.saved
            .get()
            .iter()
            .filter(|item| matches!(item, Saved::Course(_)))
            .count()
    };

    let picker_options = Memo::new(move |_| {
        let q = picker_query.get().trim().to_ascii_lowercase();
        let active_stream = profile.get().map(|p| p.stream);
        catalog
            .courses
            .iter()
            .filter(|c| {
                if let Some(s) = active_stream
                    && !catalog
                        .streams
                        .get(c.course())
                        .is_some_and(|list| list.contains(&s))
                {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                let slug = course_slug(c.course(), c.university());
                let code = catalog
                    .uni_codes
                    .get(&slug)
                    .map(String::as_str)
                    .unwrap_or("");
                c.course().to_ascii_lowercase().contains(&q)
                    || c.university().to_ascii_lowercase().contains(&q)
                    || code.to_ascii_lowercase().contains(&q)
            })
            .take(60)
            .map(|c| {
                let slug = course_slug(c.course(), c.university());
                let code = catalog
                    .uni_codes
                    .get(&slug)
                    .map(String::as_str)
                    .unwrap_or("----");
                let label = format!("{code} · {} — {}", course_title(c.course()), c.university());
                (slug, label)
            })
            .collect::<Vec<_>>()
    });

    let add_selected = move |_| {
        let slug = {
            let current = selected_slug.get();
            let opts = picker_options.get();
            if current.is_empty() || !opts.iter().any(|(s, _)| s == &current) {
                opts.into_iter().next().map(|(s, _)| s)
            } else {
                Some(current)
            }
        };
        let Some(slug) = slug else {
            return;
        };
        let mut next = order.get();
        match add_key(&mut next, slug.clone()) {
            Ok(idx) => {
                order.set(next);
                let title = catalog
                    .courses
                    .iter()
                    .find(|c| course_slug(c.course(), c.university()) == slug)
                    .map(|c| course_title(c.course()))
                    .unwrap_or_else(|| slug.clone());
                announcement.set(format!("Added {title} at rank {}.", idx + 1));
            }
            Err(AddError::Duplicate) => {
                announcement.set("That course is already in your preference order.".to_string());
            }
            Err(AddError::LimitReached) => {
                announcement.set(format!(
                    "UGC applications allow at most {MAX_UGC_PREFERENCES} Uni-Codes."
                ));
            }
        }
    };

    let import_shortlist = move |_| {
        let mut next = order.get();
        let mut added = 0usize;
        for item in st.saved.get() {
            if let Saved::Course(slug) = item
                && add_key(&mut next, slug).is_ok()
            {
                added += 1;
            }
        }
        if added > 0 {
            order.set(next);
            announcement.set(format!("Imported {added} course(s) from your shortlist."));
        } else {
            announcement
                .set("All shortlisted university courses are already in your list.".to_string());
        }
    };

    let evaluated = Memo::new(move |_| {
        let prof = profile.get();
        let list = order.get();
        let candidates: Vec<PreferenceCandidate> = list
            .iter()
            .map(|slug| {
                let found = catalog
                    .courses
                    .iter()
                    .find(|c| &course_slug(c.course(), c.university()) == slug);
                let code = catalog.uni_codes.get(slug).cloned();
                match found {
                    Some(c) => {
                        let outcome = prof.as_ref().map(|p| check(c, p.district, p.z).outcome);
                        let subject = match &prof {
                            Some(p) => catalog.requirements.get(c.course()).map_or(
                                unipath_core::requirements::SubjectOutcome::Unknown(
                                    UnknownReason::RuleNotEncoded,
                                ),
                                |r| evaluate(&r.requirement, p.subjects.as_ref()),
                            ),
                            None => unipath_core::requirements::SubjectOutcome::Unknown(
                                UnknownReason::SubjectsNotGiven,
                            ),
                        };
                        PreferenceCandidate {
                            key: slug.clone(),
                            uni_code: code,
                            aptitude_test: c.aptitude_test(),
                            all_island_merit: c.all_island_merit(),
                            outcome,
                            subject,
                        }
                    }
                    None => PreferenceCandidate {
                        key: slug.clone(),
                        uni_code: code,
                        aptitude_test: false,
                        all_island_merit: false,
                        outcome: None,
                        subject: unipath_core::requirements::SubjectOutcome::Unknown(
                            UnknownReason::RuleNotEncoded,
                        ),
                    },
                }
            })
            .collect();
        evaluate_order(&candidates)
    });

    view! {
        <section aria-labelledby="preferences-title">
            <crate::SectionHead num="06" crumb="Preference order" title="Preference order helper" id="preferences-title" />
            <p class="group__note">
                "Arrange up to 125 UGC Uni-Codes in decreasing order of preference. Selection runs from #1 downwards: once assigned to a Uni-Code, lower choices are dropped and omitted choices are never allocated."
            </p>

            <div class="prefs__layout">
                <div class="leaf prefs__controls no-print">
                    <div class="prefs__picker-row">
                        <div class="field">
                            <label for="pref-search">"Find course or Uni-Code"</label>
                            <input
                                id="pref-search"
                                class="input"
                                type="search"
                                placeholder="e.g. Medicine, 001A, Moratuwa"
                                prop:value=picker_query
                                on:input=move |ev| {
                                    picker_query.set(event_target_value(&ev));
                                    selected_slug.set(String::new());
                                }
                            />
                        </div>
                        <div class="field">
                            <label for="pref-select">"Course & university (up to 60 shown)"</label>
                            <select
                                id="pref-select"
                                class="select"
                                on:change=move |ev| selected_slug.set(event_target_value(&ev))
                            >
                                {move || {
                                    let current = selected_slug.get();
                                    let opts = picker_options.get();
                                    let effective = if opts.iter().any(|(s, _)| s == &current) {
                                        current
                                    } else {
                                        opts.first().map(|(s, _)| s.clone()).unwrap_or_default()
                                    };
                                    opts.into_iter()
                                        .map(|(slug, label)| {
                                            let is_sel = slug == effective;
                                            view! { <option value=slug selected=is_sel>{label}</option> }
                                        })
                                        .collect_view()
                                }}
                            </select>
                        </div>
                        <div class="prefs__add-wrap">
                            <button type="button" class="button" on:click=add_selected>
                                <Icon name="icon-preference" />
                                " Add choice"
                            </button>
                        </div>
                    </div>

                    <div class="plan__actions">
                        <button type="button" class="button button--quiet" on:click=import_shortlist>
                            <Icon name="icon-bookmark" />
                            {move || format!(" Import saved shortlist ({})", shortlist_course_count())}
                        </button>
                        <button
                            type="button"
                            class="button button--quiet"
                            disabled=move || order.get().is_empty()
                            on:click=move |_| {
                                order.set(Vec::new());
                                announcement.set("Cleared preference draft list.".to_string());
                            }
                        >
                            "Clear draft"
                        </button>
                        <button
                            type="button"
                            class="button button--quiet"
                            on:click=move |_| { let _ = window().print(); }
                        >
                            <Icon name="icon-print" />
                            " Print"
                        </button>
                    </div>
                </div>

                <p class="visually-hidden" aria-live="polite">
                    {move || announcement.get()}
                </p>

                {move || {
                    let summary = evaluated.get();
                    if summary.items.is_empty() {
                        return view! {
                            <div class="leaf preview-card">
                                <div class="art-frame art-frame--compact">
                                    <artwork::EmptyShortlistArt />
                                </div>
                                <div class="preview-card__body">
                                    <span class="badge badge--unknown">
                                        <Icon name="icon-preference" />
                                        "No Uni-Codes ranked yet"
                                    </span>
                                    <p>
                                        "Add UGC courses above or save choices in the Z-score checker, then arrange them in true order of preference. Rank safety options carefully underneath reach courses."
                                    </p>
                                    <div class="plan__actions">
                                        <button type="button" class="button" on:click=move |_| focus_tab(Tab::Checker, "stream")>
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
                        }.into_any();
                    }

                    let draft_rows: Vec<(usize, Option<String>, String, String)> = summary
                        .items
                        .iter()
                        .map(|item| {
                            let (c_name, u_name) = catalog
                                .courses
                                .iter()
                                .find(|c| course_slug(c.course(), c.university()) == item.key)
                                .map(|c| (c.course().to_string(), c.university().to_string()))
                                .unwrap_or_else(|| (item.key.clone(), String::new()));
                            (item.rank, item.uni_code.clone(), c_name, u_name)
                        })
                        .collect();
                    let draft_text = format_draft_text(&draft_rows);
                    let list_warns = summary.list_warnings.clone();
                    let count = summary.items.len();

                    view! {
                        <div class="prefs__body">
                            <div class="summary">
                                <span class="badge badge--meets">
                                    <Icon name="icon-preference" />
                                    {format!("{count} of {MAX_UGC_PREFERENCES} Uni-Codes ranked")}
                                </span>
                                {list_warns.into_iter().map(|lw| {
                                    let msg = match lw {
                                        ListWarning::OverLimit { count, max } => {
                                            format!("List has {count} entries; UGC online form accepts at most {max} Uni-Codes.")
                                        }
                                        ListWarning::AllChoicesBelowOrFail => {
                                            "Every listed choice currently fails subjects or falls below 2025/26 cut-offs — add at least one safety option or check alternative routes."
                                                .to_string()
                                        }
                                    };
                                    view! {
                                        <div class="notice" role="note">
                                            <Icon name="icon-shortfall" />
                                            <p>{msg}</p>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>

                            <ol class="prefs__list">
                                {summary.items.into_iter().enumerate().map(|(idx, item)| {
                                    let c_opt = catalog
                                        .courses
                                        .iter()
                                        .find(|c| course_slug(c.course(), c.university()) == item.key);
                                    let (title, uni, href) = match c_opt {
                                        Some(c) => (
                                            course_title(c.course()),
                                            c.university().to_string(),
                                            format!("/courses/{}/", course_slug(c.course(), c.university())),
                                        ),
                                        None => (item.key.clone(), String::new(), "/courses/".to_string()),
                                    };
                                    let code_str = item.uni_code.clone().unwrap_or_else(|| "Check handbook".to_string());
                                    let status_line = profile.get().and_then(|p| {
                                        c_opt.map(|c| match check(c, p.district, p.z).outcome {
                                            Outcome::MeetsLastCutoff { margin } => format!(
                                                "2025/26 cut-off: met (+{})",
                                                format_ten_thousandths(margin as i32)
                                            ),
                                            Outcome::BelowLastCutoff { gap } => format!(
                                                "2025/26 cut-off: below by {}",
                                                format_ten_thousandths(gap as i32)
                                            ),
                                            Outcome::NoCutoffPublished => "2025/26 cut-off: NQC".to_string(),
                                        })
                                    });
                                    let is_first = idx == 0;
                                    let is_last = idx + 1 >= count;
                                    let title_up = title.clone();
                                    let title_down = title.clone();
                                    let title_rm = title.clone();
                                    let up_id = format!("pref-up-{idx}");
                                    let down_id = format!("pref-down-{idx}");

                                    view! {
                                        <li class="leaf prefs__item">
                                            <div class="prefs__item-main">
                                                <div class="prefs__rank">
                                                    <span class="figure prefs__num">{format!("#{}", item.rank)}</span>
                                                    <span class="stamp">{code_str}</span>
                                                </div>
                                                <div class="prefs__info">
                                                    <a class="prefs__title" href=href>{title.clone()}</a>
                                                    <span class="prefs__uni">{uni}</span>
                                                    {status_line.map(|line| view! { <span class="hint">{line}</span> })}
                                                    {(!item.warnings.is_empty()).then(|| view! {
                                                        <div class="prefs__warnings">
                                                            {item.warnings.iter().map(|w| {
                                                                let (cls, icon, text) = warning_badge(w);
                                                                view! {
                                                                    <span class=cls>
                                                                        <Icon name=icon />
                                                                        {text}
                                                                    </span>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    })}
                                                </div>
                                                <div class="prefs__actions no-print">
                                                    <button
                                                        id=up_id
                                                        type="button"
                                                        class="button button--quiet"
                                                        disabled=is_first
                                                        aria-label=format!("Move {title_up} up")
                                                        on:click=move |_| {
                                                            let mut next = order.get();
                                                            if let Some(new_idx) = move_up(&mut next, idx) {
                                                                order.set(next);
                                                                announcement.set(format!("Moved {title_up} to rank {}.", new_idx + 1));
                                                                let next_id = if new_idx == 0 {
                                                                    "pref-down-0".to_string()
                                                                } else {
                                                                    format!("pref-up-{new_idx}")
                                                                };
                                                                focus_button_after_move(next_id);
                                                            }
                                                        }
                                                    >
                                                        <Icon name="icon-up" />
                                                        " Up"
                                                    </button>
                                                    <button
                                                        id=down_id
                                                        type="button"
                                                        class="button button--quiet"
                                                        disabled=is_last
                                                        aria-label=format!("Move {title_down} down")
                                                        on:click=move |_| {
                                                            let mut next = order.get();
                                                            if let Some(new_idx) = move_down(&mut next, idx) {
                                                                let last_idx = next.len() - 1;
                                                                order.set(next);
                                                                announcement.set(format!("Moved {title_down} to rank {}.", new_idx + 1));
                                                                let next_id = if new_idx == last_idx {
                                                                    format!("pref-up-{new_idx}")
                                                                } else {
                                                                    format!("pref-down-{new_idx}")
                                                                };
                                                                focus_button_after_move(next_id);
                                                            }
                                                        }
                                                    >
                                                        <Icon name="icon-down" />
                                                        " Down"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="button button--quiet"
                                                        aria-label=format!("Remove {title_rm}")
                                                        on:click=move |_| {
                                                            let mut next = order.get();
                                                            if idx < next.len() {
                                                                next.remove(idx);
                                                                order.set(next);
                                                                announcement.set(format!("Removed {title_rm}."));
                                                            }
                                                        }
                                                    >
                                                        <Icon name="icon-close" />
                                                        " Remove"
                                                    </button>
                                                </div>
                                            </div>
                                        </li>
                                    }
                                }).collect_view()}
                            </ol>

                            <div class="leaf prefs__export">
                                <label for="pref-draft-text">"Uni-Code list ready to check against your UGC application"</label>
                                <textarea id="pref-draft-text" class="input figure prefs__textarea" readonly prop:value=draft_text />
                            </div>
                        </div>
                    }.into_any()
                }}

                <div class="notice" role="note">
                    <Icon name="i-info" />
                    <p>
                        <strong>"Non-registration & vacancy rule (UGC Section 3.2): "</strong>
                        "If you are selected for a Uni-Code and do not register, you will not be considered for the same course at higher-preferred universities under vacancy filling. You may change your Uni-Code order within two weeks of the application closing date with the signed printout. "
                        <a href=catalog.handbook_url.clone() target="_blank" rel="noopener noreferrer">
                            <Icon name="icon-external" />
                            "Read UGC Handbook Section 3"
                        </a>
                    </p>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preference_warnings_use_plain_english_and_keep_aptitude_distinct() {
        let (cls, _, msg) = warning_badge(&ItemWarning::AptitudeTestRequired);
        assert_eq!(cls, "badge badge--conditional");
        assert!(msg.contains("aptitude test"));

        let (_, _, below) = warning_badge(&ItemWarning::BelowLastCutoff { gap: 1234 });
        assert!(below.contains("0.1234"));
        assert!(below.contains("Section 3.1"));

        let draft = format_draft_text(&[(
            1,
            Some("001A".to_string()),
            "MEDICINE".to_string(),
            "University of Colombo".to_string(),
        )]);
        assert!(draft.contains(" 1. [001A] Medicine — University of Colombo"));
    }
}
