//! Everything the student typed, in one place, so it can go into a share
//! link and come back out. Share links keep it in the URL fragment (after
//! `#`), which browsers never send to a server. The shortlist is kept on the
//! device only when the student asks for it.

use leptos::prelude::*;
use unipath_core::routes::{Reach, StudyMode};

/// Most courses or routes in the shortlist.
pub const MAX_SAVED: usize = 3;
const SAVED_KEY: &str = "unipath-shortlist";

/// A shortlisted course (by page slug) or route (by programme ids).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saved {
    Course(String),
    Route(Vec<String>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shared {
    pub stream: String,
    pub district: String,
    pub z: String,
    pub subjects: [(String, String); 3],
    /// O/L Mathematics and English as typed ("A" … "W").
    pub ol: [String; 2],
    pub modes: Vec<StudyMode>,
    pub reach: Option<Reach>,
    pub area: String,
    pub cash: [String; 7],
    pub saved: Vec<Saved>,
}

/// Bytes outside `A-Z a-z 0-9 - . _ ~` become `%XX`.
fn esc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn unesc(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%')
            .then(|| s.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// "c:slug,r:id+id". Slugs and ids use only letters, digits and hyphens.
pub fn saved_to_text(saved: &[Saved]) -> String {
    saved
        .iter()
        .map(|s| match s {
            Saved::Course(slug) => format!("c:{slug}"),
            Saved::Route(ids) => format!("r:{}", ids.join("+")),
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn saved_from_text(text: &str) -> Vec<Saved> {
    let ok = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let mut out: Vec<Saved> = Vec::new();
    for part in text.split(',') {
        let item = match part.split_once(':') {
            Some(("c", slug)) if ok(slug) => Saved::Course(slug.to_string()),
            Some(("r", ids)) if ids.split('+').all(ok) => {
                Saved::Route(ids.split('+').map(str::to_string).collect())
            }
            _ => continue,
        };
        if !out.contains(&item) && out.len() < MAX_SAVED {
            out.push(item);
        }
    }
    out
}

pub fn encode(s: &Shared) -> String {
    let mut pairs: Vec<(String, String)> = vec![("v".into(), "1".into())];
    let mut put = |k: &str, v: &str| {
        if !v.is_empty() {
            pairs.push((k.to_string(), v.to_string()));
        }
    };
    put("s", &s.stream);
    put("d", &s.district);
    put("z", &s.z);
    for (i, (subj, grade)) in s.subjects.iter().enumerate() {
        put(&format!("s{}", i + 1), subj);
        put(&format!("g{}", i + 1), grade);
    }
    put("om", &s.ol[0]);
    put("oe", &s.ol[1]);
    let modes: Vec<&str> = s.modes.iter().map(|m| m.id()).collect();
    put("m", &modes.join(","));
    put("r", s.reach.map_or("", |r| r.id()));
    put("a", &s.area);
    for (i, c) in s.cash.iter().enumerate() {
        put(&format!("c{i}"), c);
    }
    put("sl", &saved_to_text(&s.saved));
    pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={}", esc(&v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Unknown keys and bad values are ignored: a damaged link restores what it can.
pub fn decode(fragment: &str) -> Shared {
    let mut s = Shared::default();
    for pair in fragment.trim_start_matches('#').split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let v = unesc(v);
        match k {
            "s" => s.stream = v,
            "d" => s.district = v,
            "z" => s.z = v,
            "om" => s.ol[0] = v,
            "oe" => s.ol[1] = v,
            "m" => {
                s.modes = StudyMode::ALL
                    .into_iter()
                    .filter(|m| v.split(',').any(|x| x == m.id()))
                    .collect()
            }
            "r" => s.reach = Reach::from_id(&v),
            "a" => s.area = v,
            "sl" => s.saved = saved_from_text(&v),
            _ => {
                let mut c = k.chars();
                let (head, n) = (c.next(), c.as_str().parse::<usize>().ok());
                match (head, n) {
                    (Some('s'), Some(n @ 1..=3)) => s.subjects[n - 1].0 = v,
                    (Some('g'), Some(n @ 1..=3)) => s.subjects[n - 1].1 = v,
                    (Some('c'), Some(n @ 0..=6)) => s.cash[n] = v,
                    _ => {}
                }
            }
        }
    }
    s
}

/// The page's inputs as signals, shared by the checker, routes and cash flow.
#[derive(Clone, Copy)]
pub struct State {
    pub stream: RwSignal<String>,
    pub district: RwSignal<String>,
    pub z: RwSignal<String>,
    pub subj: [RwSignal<String>; 3],
    pub grade: [RwSignal<String>; 3],
    pub ol: [RwSignal<String>; 2],
    pub modes: RwSignal<Vec<StudyMode>>,
    pub reach: RwSignal<Option<Reach>>,
    pub area: RwSignal<String>,
    pub cash: [RwSignal<String>; 7],
    pub saved: RwSignal<Vec<Saved>>,
    /// The student chose to keep the shortlist on this device.
    pub keep: RwSignal<bool>,
}

impl State {
    pub fn new(s: &Shared) -> State {
        State {
            stream: RwSignal::new(s.stream.clone()),
            district: RwSignal::new(s.district.clone()),
            z: RwSignal::new(s.z.clone()),
            subj: std::array::from_fn(|i| RwSignal::new(s.subjects[i].0.clone())),
            grade: std::array::from_fn(|i| RwSignal::new(s.subjects[i].1.clone())),
            ol: std::array::from_fn(|i| RwSignal::new(s.ol[i].clone())),
            modes: RwSignal::new(s.modes.clone()),
            reach: RwSignal::new(s.reach),
            area: RwSignal::new(s.area.clone()),
            cash: std::array::from_fn(|i| RwSignal::new(s.cash[i].clone())),
            saved: RwSignal::new(s.saved.clone()),
            keep: RwSignal::new(false),
        }
    }

    pub fn snapshot(&self) -> Shared {
        Shared {
            stream: self.stream.get_untracked(),
            district: self.district.get_untracked(),
            z: self.z.get_untracked(),
            subjects: std::array::from_fn(|i| {
                (self.subj[i].get_untracked(), self.grade[i].get_untracked())
            }),
            ol: std::array::from_fn(|i| self.ol[i].get_untracked()),
            modes: self.modes.get_untracked(),
            reach: self.reach.get_untracked(),
            area: self.area.get_untracked(),
            cash: std::array::from_fn(|i| self.cash[i].get_untracked()),
            saved: self.saved.get_untracked(),
        }
    }

    /// Adds or removes an item; never more than [`MAX_SAVED`].
    pub fn toggle(&self, item: Saved) {
        self.saved.update(|v| {
            if let Some(i) = v.iter().position(|x| *x == item) {
                v.remove(i);
            } else if v.len() < MAX_SAVED {
                v.push(item);
            }
        });
        if self.keep.get_untracked() {
            store(&self.saved.get_untracked());
        }
    }
}

/// Adds or removes one course or route. The pressed state carries the
/// meaning; the words say it too.
#[component]
pub fn SaveButton(item: Saved, name: String) -> impl IntoView {
    let st = expect_context::<State>();
    let (a, b) = (item.clone(), item.clone());
    let on = Memo::new(move |_| st.saved.with(|v| v.contains(&a)));
    let full = Memo::new(move |_| st.saved.with(|v| v.len() >= MAX_SAVED && !v.contains(&b)));
    view! {
        <button
            type="button"
            class="button button--quiet save no-print"
            aria-pressed=move || on.get().to_string()
            disabled=move || full.get()
            on:click=move |_| st.toggle(item.clone())
        >
            {move || if on.get() { "Saved" } else if full.get() { "Full" } else { "Save" }}
            <span class="visually-hidden">
                {format!(": {name}")}
                {move || full.get().then_some(" (shortlist holds 3; remove one first)")}
            </span>
        </button>
    }
}

pub fn store(saved: &[Saved]) {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.set_item(SAVED_KEY, &saved_to_text(saved));
    }
}

pub fn forget() {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.remove_item(SAVED_KEY);
    }
}

pub fn load() -> Option<Vec<Saved>> {
    let s = window().local_storage().ok()??;
    let text = s.get_item(SAVED_KEY).ok()??;
    Some(saved_from_text(&text))
}

/// Empties this site's storage (shortlist and theme) and reloads without the
/// fragment, so nothing typed survives.
pub fn clear_my_data() {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.clear();
    }
    let _ = window().location().set_href("/");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> Shared {
        Shared {
            stream: "arts".into(),
            district: "Nuwara Eliya".into(),
            z: "−1.2000".into(),
            subjects: [
                ("economics".into(), "A".into()),
                ("geography".into(), "B".into()),
                ("other".into(), "C".into()),
            ],
            ol: ["S".into(), "W".into()],
            modes: vec![StudyMode::FullTime, StudyMode::Distance],
            reach: Some(Reach::Province),
            area: "it".into(),
            cash: std::array::from_fn(|i| format!("{},000", i + 1)),
            saved: vec![
                Saved::Course("medicine-university-of-colombo".into()),
                Saved::Route(vec!["sliate-hndit".into(), "uom-bit".into()]),
            ],
        }
    }

    #[test]
    fn share_link_round_trips() {
        let s = full();
        let f = encode(&s);
        assert!(f.starts_with("v=1&s=arts&d=Nuwara%20Eliya&z=%E2%88%921.2000"));
        assert!(!f.contains(' ') && !f.contains('#'));
        assert_eq!(decode(&f), s);
        assert_eq!(decode(&format!("#{f}")), s);
    }

    #[test]
    fn empty_fields_are_left_out() {
        assert_eq!(encode(&Shared::default()), "v=1");
        assert_eq!(decode(""), Shared::default());
    }

    #[test]
    fn damaged_links_restore_what_they_can() {
        let s =
            decode("s=arts&zz=1&m=full_time,warp&r=moon&c9=5&s7=x&sl=c:ok,c:bad%20slug,x:y&d=%ZZ");
        assert_eq!(s.stream, "arts");
        assert_eq!(s.modes, vec![StudyMode::FullTime]);
        assert_eq!(s.reach, None);
        assert_eq!(s.saved, vec![Saved::Course("ok".into())]);
        assert_eq!(s.district, "%ZZ");
        assert_eq!(s.cash, <[String; 7]>::default());
    }

    #[test]
    fn shortlist_holds_three_without_repeats() {
        let v = saved_from_text("c:a,c:a,c:b,r:x+y,c:d");
        assert_eq!(
            v,
            vec![
                Saved::Course("a".into()),
                Saved::Course("b".into()),
                Saved::Route(vec!["x".into(), "y".into()]),
            ]
        );
        assert_eq!(saved_to_text(&v), "c:a,c:b,r:x+y");
    }
}
