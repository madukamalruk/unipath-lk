//! Static course pages: one HTML file per course–university row, an index and
//! a sitemap. Plain templates on the app's `tokens.css` and `app.css` (plus
//! `pages.css`): rendering Leptos views to HTML needs the `ssr` feature, which
//! would mix with the app's `csr` build (see docs/decisions.md). The pages
//! work with JavaScript off; the only script is `/boot.js` (theme before
//! first paint, offline worker), external so the CSP needs no inline script.

use std::collections::HashSet;

use unipath_core::eligibility::{District, format_ten_thousandths};
use unipath_core::history::{HistoryCell, history_cell};
use unipath_core::requirements::{Rule, describe};
use unipath_core::text::{course_slug, course_title, long_date, report_url};

use crate::site::ChangeEntry;

use crate::history_data::{CutoffHistory, DATASET_COMMIT};
use crate::requirements_data::RequirementsCatalog;
use crate::{CourseStreams, CuratedCourse, CuratedCutoffs};

/// Where the site is served. Canonical links and the sitemap use it.
pub const SITE_URL: &str = "https://unipath-lk.madukz.workers.dev";
/// Stylesheets the pages link to, copied next to them by `unipath-tools pages`.
pub const STYLE_DIR: &str = "static";
const INDEX_PATH: &str = "courses/index.html";
/// Printed handbook pages start 7 PDF pages in.
const HANDBOOK_PAGE_OFFSET: u16 = 7;
const DATASET_URL: &str = "https://hirantha.me/updates/university-cutoff-marks";
const LICENCE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";
const HISTORY_DATASET_URL: &str = "https://github.com/madukamalruk/sri-lanka-ugc-cutoffs-dataset";

pub struct SiteData<'a> {
    pub cutoffs: &'a CuratedCutoffs,
    pub streams: &'a CourseStreams,
    pub requirements: &'a RequirementsCatalog,
    /// `published_on` of the UGC cut-off PDF, YYYY-MM-DD.
    pub ugc_published_on: &'a str,
    /// Past intakes, shown on the course pages only (never in the app bundle).
    pub history: &'a CutoffHistory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// File path under the output directory, e.g. `courses/x/index.html`.
    pub path: String,
    pub html: String,
}

/// `courses/x/index.html` -> `/courses/x/`.
pub fn url_path(path: &str) -> String {
    format!("/{}", path.trim_end_matches("index.html"))
}

/// Escapes text for HTML element content and quoted attribute values.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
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

fn course_path(c: &CuratedCourse) -> String {
    format!(
        "courses/{}/index.html",
        course_slug(&c.course, &c.university)
    )
}

/// Every course page, then the index. Fails if two rows share a path.
pub fn build_pages(site: &SiteData) -> Result<Vec<Page>, Vec<String>> {
    let mut seen = HashSet::new();
    let mut problems = Vec::new();
    let mut pages = Vec::with_capacity(site.cutoffs.courses.len() + 1);
    for c in &site.cutoffs.courses {
        let path = course_path(c);
        if !seen.insert(path.clone()) {
            problems.push(format!(
                "{:?} at {:?} gets the same page path as another row: {path}",
                c.course, c.university
            ));
            continue;
        }
        match course_page(site, c, &path) {
            Ok(html) => pages.push(Page { html, path }),
            Err(e) => problems.push(format!("{path}: {e}")),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    pages.push(Page {
        path: INDEX_PATH.to_string(),
        html: index_page(site),
    });
    Ok(pages)
}

/// `sitemap.xml`: the checker, the index and every course page.
pub fn sitemap(base_url: &str, pages: &[Page], lastmod: &str) -> String {
    let mut urls = vec!["/".to_string()];
    let mut rest: Vec<String> = pages.iter().map(|p| url_path(&p.path)).collect();
    rest.sort();
    urls.extend(rest);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for u in urls {
        xml.push_str(&format!(
            "  <url><loc>{}{}</loc><lastmod>{}</lastmod></url>\n",
            esc(base_url),
            esc(&u),
            esc(lastmod)
        ));
    }
    xml.push_str("</urlset>\n");
    xml
}

fn head(title: &str, description: &str, canonical: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<link rel="canonical" href="{SITE_URL}{canonical}">
<meta name="referrer" content="no-referrer">
<script src="/boot.js"></script>
<link rel="manifest" href="/manifest.webmanifest">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<link rel="stylesheet" href="/{STYLE_DIR}/tokens.css">
<link rel="stylesheet" href="/{STYLE_DIR}/app.css">
<link rel="stylesheet" href="/{STYLE_DIR}/pages.css">
</head>
<body>
<svg width="0" height="0" class="visually-hidden" aria-hidden="true">
<symbol id="i-nqc" viewBox="0 0 24 24"><circle cx="12" cy="12" r="8" stroke-dasharray="3.2 3" /></symbol>
<symbol id="i-info" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9" /><path d="M12 11v6M12 7.5v.5" /></symbol>
<symbol id="i-cal" viewBox="0 0 24 24"><rect x="4" y="5" width="16" height="15" rx="2" /><path d="M4 10h16M9 3v4M15 3v4" /></symbol>
</svg>
<header class="shell">
<div class="shell__inner">
<a class="wordmark" href="/"><img src="/assets/mark.svg" width="32" height="32" alt="">UniPath <span>LK</span></a>
<nav class="nav" aria-label="Main">
<a href="/">Z-score checker</a>
<a href="/courses/"{current}>Course pages</a>
<a href="/photography/"{photo_current}>Photography</a>
<a href="/changelog/"{changelog_current}>Changelog</a>
</nav>
</div>
</header>
"#,
        title = esc(title),
        description = esc(description),
        canonical = esc(canonical),
        current = if canonical == "/courses/" {
            r#" aria-current="page""#
        } else {
            ""
        },
        photo_current = if canonical == "/photography/" {
            r#" aria-current="page""#
        } else {
            ""
        },
        changelog_current = if canonical == "/changelog/" {
            r#" aria-current="page""#
        } else {
            ""
        },
    )
}

fn icon(name: &str) -> String {
    format!(r##"<svg class="icon" aria-hidden="true"><use href="#{name}"></use></svg>"##)
}

/// `about` names the page in a pre-filled error report.
fn footer(site: &SiteData, about: &str) -> String {
    format!(
        r#"<footer class="footer">
<p>Cut-off data: <a href="{DATASET_URL}" rel="noopener">Sri Lanka university cut-off marks</a> by Hirantha Sandaruwan Lakshan, licensed under <a href="{LICENCE_URL}" rel="noopener">CC BY 4.0</a>. Changes: converted to exact figures, checked cell by cell against the <a href="{ugc}" rel="noopener">official UGC PDF</a>, aptitude-test marks corrected on 4 courses. Which streams may apply and A/L subject rules: <a href="{handbook}" rel="noopener">UGC Student Handbook 2025/26</a>.</p>
<p>Past intakes (2016/17 to 2024/25): <a href="{HISTORY_DATASET_URL}" rel="noopener">Sri Lanka UGC cut-offs dataset</a> (MIT), extracted from the official UGC PDFs and spot-checked, not checked cell by cell.</p>
<p>UniPath LK shows historical cut-offs. It does not predict or guarantee selection.</p>
<p><a href="{report}" rel="noopener">Report an error on this page</a> (opens GitHub; do not include your results) · <a href="/changelog/">Data changelog</a> · <a href="/photography/">Photography credits</a></p>
</footer>
</body>
</html>
"#,
        ugc = esc(&site.cutoffs.source_url),
        handbook = esc(&site.requirements.source_url),
        report = esc(&report_url(about)),
    )
}

/// `changelog/index.html`: what changed in the data, newest first.
pub fn changelog_page(site: &SiteData, entries: &[ChangeEntry]) -> Page {
    let mut html = head(
        "Data changelog · UniPath LK",
        "What changed in UniPath LK's data, with the date and the source of each change.",
        "/changelog/",
    );
    html.push_str(
        r#"<main class="page course-index" id="main">
<div>
<h1 class="page-title">Data changelog</h1>
<p class="lede">Every change to the cut-offs, subject rules and other routes, newest first. Each fact in the app also shows its own source and checked date.</p>
</div>
<ol class="changelog">
"#,
    );
    for e in entries {
        let source = e.source_url.as_deref().map_or(String::new(), |u| {
            format!(r#" <a href="{}" rel="noopener">Source</a>"#, esc(u))
        });
        html.push_str(&format!(
            "<li><time datetime=\"{}\">{}</time> <span>{}</span>{source}</li>\n",
            esc(&e.date),
            esc(&long_date(&e.date)),
            esc(&e.change)
        ));
    }
    html.push_str("</ol>\n</main>\n");
    html.push_str(&footer(site, "Data changelog"));
    Page {
        path: "changelog/index.html".to_string(),
        html,
    }
}

/// `photography/index.html`: photographers, source links and licences for
/// every self-hosted WebP photograph. Required for CC BY-SA 4.0 attribution.
pub fn photography_page(site: &SiteData) -> Page {
    let mut html = head(
        "Photography credits · UniPath LK",
        "Photographers, original sources, and licences for the images used by UniPath LK.",
        "/photography/",
    );
    html.push_str(
        r#"<main class="page course-index" id="main">
<div>
<h1 class="page-title">Photography credits</h1>
<p class="lede">Photographers, original sources, and licences for the self-hosted images used by UniPath LK. Adapted files remain under their stated licences.</p>
</div>
<div class="photo-grid">
<article class="leaf photo-card">
<img class="card-photo" src="/assets/hero-students.webp" width="960" height="640" loading="lazy" decoding="async" alt="Three students working together outdoors with a laptop and books">
<div class="photo-card__body">
<h2>Students studying outdoors</h2>
<p>Illustrative photo taken in India. Photograph by <a href="https://www.pexels.com/photo/indian-students-doing-homework-in-campus-meadow-4622108/" rel="noopener">Kiran Pokuri Photography</a>.</p>
<p class="hint"><a href="https://www.pexels.com/license/" rel="noopener">Pexels License</a>. Resized and converted to WebP.</p>
</div>
</article>
<article class="leaf photo-card">
<img class="card-photo" src="/assets/state-campus.webp" width="816" height="500" loading="lazy" decoding="async" alt="University of Peradeniya campus grounds at sunset">
<div class="photo-card__body">
<h2>University of Peradeniya</h2>
<p>Campus grounds at sunset. Photograph by <a href="https://commons.wikimedia.org/wiki/File:Peradeniya_campus.jpg" rel="noopener">Ruwan 14</a>.</p>
<p class="hint"><a href="https://creativecommons.org/licenses/by-sa/4.0/" rel="noopener">CC BY-SA 4.0</a>. Cropped, resized, and converted to WebP. The adapted photo is available under the same licence.</p>
</div>
</article>
<article class="leaf photo-card">
<img class="card-photo" src="/assets/private-campus.webp" width="816" height="500" loading="lazy" decoding="async" alt="Aerial view of the NSBM Green University campus in Sri Lanka">
<div class="photo-card__body">
<h2>NSBM Green University</h2>
<p>An aerial photograph of the campus. Photograph by <a href="https://commons.wikimedia.org/wiki/File:NSBM_Green_University_Sri_Lanka.jpg" rel="noopener">Osanda97</a>.</p>
<p class="hint"><a href="https://creativecommons.org/licenses/by-sa/4.0/" rel="noopener">CC BY-SA 4.0</a>. Cropped, resized, and converted to WebP. The adapted photo is available under the same licence.</p>
</div>
</article>
<article class="leaf photo-card">
<img class="card-photo" src="/assets/planning-desk.webp" width="720" height="432" loading="lazy" decoding="async" alt="A calculator, pen, and financial report on a wooden desk">
<div class="photo-card__body">
<h2>Budget planning</h2>
<p>An illustrative desk setup. Photograph by <a href="https://www.pexels.com/photo/office-desk-with-calculator-and-financial-report-33175669/" rel="noopener">Bia Limova</a>.</p>
<p class="hint"><a href="https://www.pexels.com/license/" rel="noopener">Pexels License</a>. Cropped, resized, and converted to WebP.</p>
</div>
</article>
</div>
<p><a href="/">Return to planner</a></p>
</main>
"#,
    );
    html.push_str(&footer(site, "Photography credits"));
    Page {
        path: "photography/index.html".to_string(),
        html,
    }
}

fn stamp(site: &SiteData) -> String {
    format!(
        r#"<a class="stamp" href="{}" rel="noopener">{}UGC PDF {} · checked {}</a>"#,
        esc(&site.cutoffs.source_url),
        icon("i-cal"),
        esc(&long_date(site.ugc_published_on)),
        esc(&long_date(&site.cutoffs.checked_on)),
    )
}

fn course_page(site: &SiteData, c: &CuratedCourse, path: &str) -> Result<String, String> {
    let title = course_title(&c.course);
    let url = url_path(path);
    let basis = if c.all_island_merit {
        "selected on all-island merit"
    } else {
        "selected on district merit"
    };
    let mut html = head(
        &format!("{title}, {} · 2025/26 cut-offs · UniPath LK", c.university),
        &format!(
            "Minimum Z-score by district for {title} at {}, 2025/26 intake (A/L 2025), from the UGC. Historical facts, not a prediction.",
            c.university
        ),
        &url,
    );
    html.push_str(&format!(
        r#"<main class="page course-page" id="main">
<p><a href="/courses/">All course pages</a></p>
<div>
<h1 class="page-title">{}</h1>
<p class="lede">{} · {basis} · 2025/26 intake (A/L 2025)</p>
</div>
{}
"#,
        esc(&title),
        esc(&c.university),
        stamp(site),
    ));

    let streams = site
        .streams
        .streams_of(&c.course)
        .map(|s| s.iter().map(|s| s.name()).collect::<Vec<_>>().join(", "));
    let minima: Vec<i32> = c.minimum_z.iter().flatten().copied().collect();
    let range = match (minima.iter().min(), minima.iter().max()) {
        (Some(lo), Some(hi)) if lo == hi => format_ten_thousandths(*lo),
        (Some(lo), Some(hi)) => format!(
            "{} to {}",
            format_ten_thousandths(*lo),
            format_ten_thousandths(*hi)
        ),
        _ => "None published".to_string(),
    }
    .replace('-', "−");
    html.push_str(&format!(
        r#"<dl class="leaf facts">
<div class="fact"><dt>Streams that may apply</dt><dd>{}</dd></div>
<div class="fact"><dt>Last minimums</dt><dd class="figure">{}</dd></div>
<div class="fact"><dt>Districts with a minimum</dt><dd>{} of {}</dd></div>
<div class="fact"><dt>Aptitude or practical test</dt><dd>{}</dd></div>
</dl>
"#,
        esc(&streams.unwrap_or_else(|| "Not in our data. Check the UGC handbook.".to_string())),
        esc(&range),
        minima.len(),
        c.minimum_z.len(),
        if c.aptitude_test {
            "Required: selection also depends on the test"
        } else {
            "Not required"
        },
    ));
    html.push_str(&format!(
        r#"<div class="notice" role="note">{}<p><strong>Last year's facts, not a prediction.</strong> These minimums are from the 2025/26 intake. This year's will be different. <a href="/">Check your Z-score against every course</a></p></div>
"#,
        icon("i-info")
    ));

    // District table.
    let mut rows = String::new();
    for (district, value) in site.cutoffs.districts.iter().zip(&c.minimum_z) {
        let cell = match value {
            Some(v) => format!(
                r#"<td class="num figure">{}</td>"#,
                esc(&format_ten_thousandths(*v).replace('-', "−"))
            ),
            None => format!(
                r#"<td class="num"><span class="badge badge--nqc">{}No cut-off published</span></td>"#,
                icon("i-nqc")
            ),
        };
        rows.push_str(&format!(
            "<tr><th scope=\"row\">{}</th>{cell}</tr>\n",
            esc(district)
        ));
    }
    let nqc = c.minimum_z.iter().any(Option::is_none);
    html.push_str(&format!(
        r#"<section class="narrow" aria-labelledby="districts-title">
<h2 class="section-title" id="districts-title">Minimum Z-score by district</h2>
<div class="leaf">
<table class="districts">
<caption>All {} admission districts, 2025/26 intake.{}</caption>
<thead><tr><th scope="col">District</th><th scope="col" class="num">Last minimum</th></tr></thead>
<tbody>
{rows}</tbody>
</table>
{}</div>
</section>
"#,
        c.minimum_z.len(),
        if c.all_island_merit {
            " Selected on all-island merit: one minimum for every district."
        } else {
            ""
        },
        if nqc {
            r#"<details class="explain">
<summary>Why "No Qualified Candidates"?</summary>
<p class="group__note">No student from that district was selected, so there is no minimum to compare with. This is not a pass and not a fail. The UGC gives three possible reasons:</p>
<ol>
<li>The district quota for this course was already filled by students from that district.</li>
<li>The university's places for this course were already filled by students with higher Z-scores from other districts.</li>
<li>No student from that district met the minimum requirements for this course.</li>
</ol>
</details>
"#
        } else {
            ""
        },
    ));

    html.push_str(&history_section(site, c)?);
    html.push_str(&subject_section(site, &c.course));
    html.push_str(&format!(
        r#"<div class="notice" role="note">{}<p><strong>Language of teaching.</strong> Some courses are not taught in all three languages. You may not be selected for such a course at some universities even if you reach the minimum Z-score.</p></div>
<p><a href="{}" rel="noopener">Open the official UGC PDF</a></p>
</main>
"#,
        icon("i-info"),
        esc(&site.cutoffs.source_url),
    ));
    html.push_str(&footer(site, &format!("{title}, {}", c.university)));
    Ok(html)
}

fn history_td(cell: HistoryCell) -> String {
    match cell {
        HistoryCell::Minimum(v) => format!(
            r#"<td class="num figure">{}</td>"#,
            esc(&format_ten_thousandths(v).replace('-', "−"))
        ),
        HistoryCell::Nqc => {
            r#"<td class="num history__word"><abbr title="No Qualified Candidates">NQC</abbr></td>"#
                .to_string()
        }
        HistoryCell::NotListed => r#"<td class="num history__none"><span aria-hidden="true">–</span><span class="visually-hidden">Not listed</span></td>"#.to_string(),
    }
}

/// `#history`: every district's minimum in each past intake, newest first,
/// beside 2025/26. Historical facts only: no trend line, no estimate.
fn history_section(site: &SiteData, c: &CuratedCourse) -> Result<String, String> {
    let h = site.history;
    let slug = course_slug(&c.course, &c.university);
    let rows = h.courses.get(&slug);
    let listed = rows.is_some_and(|r| r.iter().any(Option::is_some));
    let mut out = String::from(
        r#"<section class="history" id="history" aria-labelledby="history-title">
<h2 class="section-title" id="history-title">Past intakes</h2>
"#,
    );
    out.push_str(&format!(
        r#"<div class="notice" role="note">{}<p><strong>Past facts, not a prediction.</strong> Each column is the minimum Z-score the UGC published for one intake. Minimums move from year to year, so no past figure tells you this year's.</p></div>
"#,
        icon("i-info")
    ));
    if !listed {
        out.push_str(&format!(
            "<p class=\"narrow\">This course at {} is not in any past intake in the dataset ({} to {}) under this name, so there is nothing to compare.</p>\n",
            esc(&c.university),
            esc(h.intakes.last().map_or("", |i| i.label.as_str())),
            esc(h.intakes.first().map_or("", |i| i.label.as_str())),
        ));
    } else {
        let mut head = String::from(
            r#"<th scope="col" class="history__district">District</th><th scope="col" class="num">2025/26</th>"#,
        );
        for i in &h.intakes {
            head.push_str(&format!(
                r#"<th scope="col" class="num">{}</th>"#,
                esc(&i.label)
            ));
        }
        let mut body = String::new();
        for (d, (district, latest)) in District::ALL
            .iter()
            .zip(site.cutoffs.districts.iter().zip(&c.minimum_z))
        {
            body.push_str(&format!(
                r#"<tr><th scope="row" class="history__district">{}</th>"#,
                esc(district)
            ));
            body.push_str(&history_td(match latest {
                Some(v) => HistoryCell::Minimum(*v),
                None => HistoryCell::Nqc,
            }));
            for (n, intake) in h.intakes.iter().enumerate() {
                let row = rows.and_then(|r| r.get(n)).and_then(|r| r.as_deref());
                let cell = history_cell(row, *d)
                    .map_err(|e| format!("{} row has {} cells", intake.label, e.len))?;
                body.push_str(&history_td(cell));
            }
            body.push_str("</tr>\n");
        }
        out.push_str(&format!(
            r#"<p class="history-hint">Newest first. On a narrow screen, scroll the table sideways for older intakes.</p>
<div class="history-scroll" role="region" aria-labelledby="history-title" tabindex="0">
<table class="districts history__table">
<caption class="visually-hidden">Minimum Z-score by district in each intake, newest first.</caption>
<thead><tr>{head}</tr></thead>
<tbody>
{body}</tbody>
</table>
</div>
<dl class="legend">
<div><dt>{nqc}<abbr title="No Qualified Candidates">NQC</abbr></dt><dd>No Qualified Candidates: no student from that district was selected. Not a score, not zero, not a pass or fail.</dd></div>
<div><dt><span class="legend__mark" aria-hidden="true">–</span>Not listed</dt><dd>The course was not in that intake's list under this name at this university. It may have had another name, or not been offered.</dd></div>
</dl>
"#,
            nqc = icon("i-nqc"),
        ));
    }
    out.push_str(
        r#"<ul class="history-notes">
<li>2019/20 had two separate lists: New (new A/L syllabus) and Old (old syllabus).</li>
<li>2020/21 shows the new-syllabus list only. The old-syllabus list for that intake, and the 2017/18 intake, are not in the dataset, so they are not shown.</li>
<li>2021/22 figures are from before re-scrutiny: the first list the UGC published for that intake.</li>
</ul>
<h3 class="history-sources__title">Sources</h3>
<ul class="history-sources">
"#,
    );
    for i in &h.intakes {
        out.push_str(&format!(
            "<li>{}: {} · <a href=\"{}\" rel=\"noopener\">UGC PDF</a></li>\n",
            esc(&i.label),
            esc(&i.exam),
            esc(&i.source_url)
        ));
    }
    out.push_str(&format!(
        r#"</ul>
<p class="history-credit">{} Data from the <a href="{HISTORY_DATASET_URL}" rel="noopener">Sri Lanka UGC cut-offs dataset</a> (madukamalruk/sri-lanka-ugc-cutoffs-dataset, MIT), commit {}. 2025/26 comes from the checked table above.</p>
</section>
"#,
        esc(&h.verification),
        esc(&DATASET_COMMIT[..7]),
    ));
    Ok(out)
}

fn subject_section(site: &SiteData, course: &str) -> String {
    let req = site.requirements;
    let body = match req.courses.get(course) {
        None => "<p>This course's A/L subject rule is not in our data. Read it in the UGC handbook.</p>\n".to_string(),
        Some(cr) => {
            let r = &cr.requirement;
            let unencoded = matches!(r.rule(), Rule::Unencoded { .. });
            let lines = match (&cr.text, r.rule()) {
                (_, Rule::Unencoded { summary }) => vec![summary.clone()],
                (Some(text), _) => vec![text.clone()],
                (None, rule) => describe(rule, &|id| req.subject_name(id)),
            };
            let lead = if unencoded {
                "Not checked here. The handbook rule, in short:"
            } else if lines.len() > 1 {
                "One of these:"
            } else {
                "Required:"
            };
            let mut out = format!("<p>{lead}</p>\n<ul>\n");
            for l in lines {
                let parts: Vec<&str> = l.split("; ").collect();
                if unencoded || cr.text.is_some() || parts.len() < 2 {
                    out.push_str(&format!("<li>{}</li>\n", esc(&l)));
                } else {
                    out.push_str("<li>All three:<ul>");
                    for p in parts {
                        out.push_str(&format!("<li>{}</li>", esc(p)));
                    }
                    out.push_str("</ul></li>\n");
                }
            }
            out.push_str("</ul>\n");
            if !r.also().is_empty() {
                out.push_str("<p>Also required (not checked here):</p>\n<ul>\n");
                for a in r.also() {
                    out.push_str(&format!("<li>{}</li>\n", esc(a)));
                }
                out.push_str("</ul>\n");
            }
            let pages = r.pages();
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
            out.push_str(&format!(
                "<p><a href=\"{}#page={}\" rel=\"noopener\">UGC Student Handbook 2025/26, section {}, {page_text}</a></p>\n",
                esc(&req.source_url),
                first + HANDBOOK_PAGE_OFFSET,
                esc(r.section()),
            ));
            out
        }
    };
    format!(
        r#"<section class="narrow" aria-labelledby="subjects-title">
<h2 class="section-title" id="subjects-title">A/L subject rule</h2>
<div class="leaf rule">
{body}</div>
</section>
"#
    )
}

fn index_page(site: &SiteData) -> String {
    let mut rows: Vec<(String, &CuratedCourse)> = site
        .cutoffs
        .courses
        .iter()
        .map(|c| (course_title(&c.course), c))
        .collect();
    rows.sort_by(|a, b| (&a.0, &a.1.university).cmp(&(&b.0, &b.1.university)));
    let mut html = head(
        "Course pages · 2025/26 cut-offs · UniPath LK",
        "Every university course in Sri Lanka with last intake's minimum Z-score by district, 2025/26 (A/L 2025), from the UGC.",
        "/courses/",
    );
    html.push_str(&format!(
        r#"<main class="page course-index" id="main">
<div>
<h1 class="page-title">Course pages</h1>
<p class="lede">{} courses at {} universities and institutes: {} pages, one for each course at each university. Each lists last intake's minimum Z-score in every district, 2025/26 intake (A/L 2025).</p>
</div>
{}
<p><a href="/">Check your Z-score against every course</a></p>
"#,
        rows.iter()
            .map(|(t, _)| t.as_str())
            .collect::<HashSet<_>>()
            .len(),
        rows.iter()
            .map(|(_, c)| c.university.as_str())
            .collect::<HashSet<_>>()
            .len(),
        rows.len(),
        stamp(site),
    ));
    let mut current: Option<&str> = None;
    for (title, c) in &rows {
        if current != Some(title.as_str()) {
            if current.is_some() {
                html.push_str("</ul>\n</section>\n");
            }
            html.push_str(&format!(
                "<section class=\"course-group\">\n<h2 class=\"section-title\">{}</h2>\n<ul>\n",
                esc(title)
            ));
            current = Some(title.as_str());
        }
        html.push_str(&format!(
            "<li><a href=\"{}\">{}</a></li>\n",
            esc(&url_path(&course_path(c))),
            esc(&c.university)
        ));
    }
    if current.is_some() {
        html.push_str("</ul>\n</section>\n");
    }
    html.push_str("</main>\n");
    html.push_str(&footer(site, "Course pages index"));
    html
}
