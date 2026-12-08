//! Case G11 from docs/cases/eligibility.md: static course pages and sitemap.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use unipath_tools::history_data::{CutoffHistory, HISTORY};
use unipath_tools::pages::{self, Page, SITE_URL, SiteData};
use unipath_tools::requirements_data::{self, RequirementsCatalog};
use unipath_tools::{
    COURSE_STREAMS, CURATED_CUTOFFS, CourseStreams, CuratedCutoffs, REQUIREMENTS, SOURCES,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo_root().join(path)).expect(path)
}

struct Real {
    cutoffs: CuratedCutoffs,
    streams: CourseStreams,
    requirements: RequirementsCatalog,
    history: CutoffHistory,
}

fn real() -> Real {
    Real {
        cutoffs: serde_json::from_str(&read(CURATED_CUTOFFS)).expect("cutoffs"),
        streams: serde_json::from_str(&read(COURSE_STREAMS)).expect("streams"),
        requirements: requirements_data::parse(&read(REQUIREMENTS)).expect("requirements"),
        history: serde_json::from_str(&read(HISTORY)).expect("history"),
    }
}

fn site(r: &Real) -> SiteData<'_> {
    SiteData {
        cutoffs: &r.cutoffs,
        streams: &r.streams,
        requirements: &r.requirements,
        ugc_published_on: "2026-07-31",
        history: &r.history,
    }
}

fn page<'a>(pages: &'a [Page], path: &str) -> &'a Page {
    pages
        .iter()
        .find(|p| p.path == path)
        .unwrap_or_else(|| panic!("no page {path}"))
}

#[test]
fn g11_one_page_per_row_plus_index() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let course_pages: Vec<&Page> = pages
        .iter()
        .filter(|p| p.path != "courses/index.html")
        .collect();
    assert_eq!(course_pages.len(), r.cutoffs.courses.len());
    assert_eq!(course_pages.len(), 260);
    assert_eq!(pages.len(), 261);
    let unique: HashSet<&str> = pages.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(unique.len(), pages.len(), "page paths are unique");
    for p in &course_pages {
        assert!(p.path.starts_with("courses/") && p.path.ends_with("/index.html"));
        // Readable with JavaScript off: no app bundle, all content in the HTML.
        // The one script is the external theme and offline loader (CSP: no
        // inline script).
        assert_eq!(p.html.matches("<script").count(), 1, "{}", p.path);
        assert!(
            p.html.contains("<script src=\"/boot.js\"></script>"),
            "{}",
            p.path
        );
        assert!(!p.html.contains(".wasm"), "{}", p.path);
        // Each page reports errors about itself.
        assert!(
            p.html.contains("issues/new?title=Data%20error%3A%20"),
            "{}",
            p.path
        );
        assert!(p.html.contains("href=\"/changelog/\""), "{}", p.path);
        assert_eq!(
            p.html.matches("<th scope=\"row\">").count(),
            25,
            "{}",
            p.path
        );
        // Past intakes: a keyboard-scrollable region that "Past intakes" links to.
        assert!(p.html.contains("id=\"history\""), "{}", p.path);
    }
}

#[test]
fn g11_engineering_moratuwa_page_matches_the_data() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let p = page(
        &pages,
        "courses/engineering-university-of-moratuwa/index.html",
    );
    let h = &p.html;
    assert!(h.contains("<h1 class=\"page-title\">Engineering</h1>"));
    assert!(h.contains("University of Moratuwa"));
    // Spot values checked against the UGC PDF in step 2 (same as the mockup).
    assert!(h.contains("<th scope=\"row\">Kurunegala</th><td class=\"num figure\">2.0573</td>"));
    assert!(h.contains("<th scope=\"row\">Mannar</th>"));
    assert!(h.contains("No cut-off published"));
    assert!(
        h.contains("Why \"No Qualified Candidates\"?") || h.contains("No Qualified Candidates")
    );
    assert!(h.contains(&format!(
        "<link rel=\"canonical\" href=\"{SITE_URL}/courses/engineering-university-of-moratuwa/\">"
    )));
    assert!(h.contains(&r.cutoffs.source_url));
    assert!(h.contains("31 Jul 2026"));
    assert!(h.contains("05 Dec 2026"));
    assert!(h.contains("Physical Science"));
    // Subject rule with a link to the handbook page (printed page + 7).
    assert!(h.contains("student_handbook_english.pdf#page="));
    assert!(h.contains("Combined Mathematics"));
    // Credit for the CC BY 4.0 dataset.
    assert!(h.contains("CC BY 4.0"));
    assert!(h.contains("does not predict or guarantee"));
}

#[test]
fn g11_unencoded_rule_says_not_checked() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let arts = pages
        .iter()
        .find(|p| p.path.starts_with("courses/arts-university-of-colombo"))
        .expect("arts page");
    assert!(arts.html.contains("Not checked here"));
}

#[test]
fn g11_text_is_escaped() {
    let mut r = real();
    r.cutoffs.courses.truncate(1);
    r.cutoffs.courses[0].course = "A<B & \"C\"".into();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let p = &pages[0];
    assert!(p.html.contains("A&lt;B &amp; &quot;C&quot;"));
    assert!(!p.html.contains("A<B"));
    // A course with no stream or requirement record says so instead of guessing.
    assert!(p.html.contains("not in our data"));
}

#[test]
fn g11_same_path_twice_is_an_error() {
    let mut r = real();
    let mut twin = r.cutoffs.courses[0].clone();
    twin.course = format!("{}!", twin.course);
    r.cutoffs.courses.push(twin);
    let problems = pages::build_pages(&site(&r)).unwrap_err();
    assert!(
        problems.iter().any(|e| e.contains("same page path")),
        "{problems:?}"
    );
}

#[test]
fn g11_index_and_sitemap_list_every_page() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let index = page(&pages, "courses/index.html");
    for p in pages.iter().filter(|p| p.path != "courses/index.html") {
        let url = pages::url_path(&p.path);
        assert!(
            index.html.contains(&format!("href=\"{url}\"")),
            "index misses {url}"
        );
    }
    let xml = pages::sitemap(SITE_URL, &pages, "2026-12-05");
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert_eq!(
        xml.matches("<loc>").count(),
        262,
        "home + index + 260 pages"
    );
    assert!(xml.contains(&format!("<loc>{SITE_URL}/</loc>")));
    assert!(xml.contains(&format!(
        "<loc>{SITE_URL}/courses/engineering-university-of-moratuwa/</loc>"
    )));
    assert_eq!(xml.matches("<lastmod>2026-12-05</lastmod>").count(), 262);
}

#[test]
fn g11_published_date_comes_from_sources() {
    assert_eq!(
        unipath_tools::ugc_published_on(&read(SOURCES)).expect("date"),
        "2026-07-31"
    );
}

// Case G14: past intakes on the course pages (build time only; never in the WASM).

fn history_section(html: &str) -> &str {
    let start = html.find("id=\"history\"").expect("history section");
    let end = html[start..].find("</section>").expect("section end");
    &html[start..start + end]
}

#[test]
fn g14_past_intakes_table_newest_first_with_sticky_districts() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let p = page(&pages, "courses/medicine-university-of-colombo/index.html");
    let h = history_section(&p.html);
    // Scrolls inside a focusable, labelled region instead of widening the page.
    assert!(h.contains(
        "<div class=\"history-scroll\" role=\"region\" aria-labelledby=\"history-title\" tabindex=\"0\">"
    ));
    // The caption names the table for screen readers; a caption is as wide as
    // the table, so the visible hint sits outside the scrolling box.
    assert!(h.contains("<caption class=\"visually-hidden\">Minimum Z-score by district"));
    assert!(h.contains("<p class=\"history-hint\">"));
    let order: Vec<usize> = [
        "2025/26",
        "2024/25",
        "2023/24",
        "2022/23",
        "2021/22",
        "2020/21 New",
        "2019/20 New",
        "2019/20 Old",
        "2018/19",
        "2016/17",
    ]
    .iter()
    .map(|l| {
        h.find(&format!("<th scope=\"col\" class=\"num\">{l}</th>"))
            .unwrap_or_else(|| panic!("no column {l}"))
    })
    .collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "newest first");
    assert_eq!(
        h.matches("<th scope=\"row\" class=\"history__district\">")
            .count(),
        25
    );
    // 2024/25 Colombo, spot-checked against the UGC PDF.
    assert!(h.contains(
        "<th scope=\"row\" class=\"history__district\">Colombo</th><td class=\"num figure\">"
    ));
    let colombo = &h[h.find(">Colombo</th>").expect("Colombo row")..];
    let colombo = &colombo[..colombo.find("</tr>").expect("row end")];
    assert_eq!(colombo.matches("<td").count(), 10);
    assert!(colombo.contains("<td class=\"num figure\">2.3517</td>"));
}

#[test]
fn g14_nqc_and_not_listed_are_words_never_numbers() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let p = page(
        &pages,
        "courses/engineering-university-of-moratuwa/index.html",
    );
    let h = history_section(&p.html);
    let mannar = &h[h.find(">Mannar</th>").expect("Mannar row")..];
    let mannar = &mannar[..mannar.find("</tr>").expect("row end")];
    // 2025/26 and 2024/25 have no qualified candidate from Mannar.
    assert!(mannar.contains(
        "<td class=\"num history__word\"><abbr title=\"No Qualified Candidates\">NQC</abbr></td>"
    ));
    assert!(!mannar.contains(">0.0000<"));
    // A legend explains both words with an icon and text, not colour.
    assert!(h.contains("<dl class=\"legend\">"));
    assert!(h.contains("Not listed"));
    assert!(h.contains("No Qualified Candidates"));
    assert!(h.contains("#i-nqc"));
    // A course missing from an intake shows "Not listed" in every district.
    let p = page(&pages, "courses/medicine-university-of-colombo/index.html");
    assert!(!history_section(&p.html).contains("history__none"));
    let gis = page(
        &pages,
        "courses/geographical-information-systems-university-of-ruhuna/index.html",
    );
    let h = history_section(&gis.html);
    assert!(h.contains("not in any past intake"));
    assert!(!h.contains("history-scroll"), "no table of dashes");
    let (slug, rows) = r
        .history
        .courses
        .iter()
        .find(|(_, rows)| rows[8].is_none() && rows[0].is_some())
        .expect("a course not listed in 2016/17");
    let missing = rows.iter().filter(|r| r.is_none()).count();
    let h = history_section(&page(&pages, &format!("courses/{slug}/index.html")).html);
    let none = "<td class=\"num history__none\"><span aria-hidden=\"true\">–</span><span class=\"visually-hidden\">Not listed</span></td>";
    assert_eq!(h.matches(none).count(), 25 * missing, "{slug}");
}

#[test]
fn g14_notes_sources_and_no_prediction() {
    let r = real();
    let pages = pages::build_pages(&site(&r)).expect("pages");
    let p = page(&pages, "courses/medicine-university-of-colombo/index.html");
    let h = history_section(&p.html);
    assert!(h.contains("not a prediction"));
    assert!(h.contains("2021/22 figures are from before re-scrutiny"));
    assert!(h.contains("2017/18"));
    assert!(h.contains("old-syllabus"));
    assert!(
        h.contains(
            &r.history
                .verification
                .replace("docs/history-spot-check.md", "")[..40]
        )
    );
    for i in &r.history.intakes {
        assert!(
            h.contains(&format!("href=\"{}\"", i.source_url)),
            "{}",
            i.label
        );
        assert!(h.contains(&i.exam), "{}", i.exam);
    }
    assert!(h.contains("madukamalruk/sri-lanka-ugc-cutoffs-dataset"));
    assert!(h.contains("MIT"));
}
