//! Case G13: build-time site files (CSP header, offline worker, data changelog).

use std::path::{Path, PathBuf};

use unipath_tools::pages::{SiteData, changelog_page, photography_page};
use unipath_tools::requirements_data;
use unipath_tools::site::{
    base64, csp_hash, headers_with_csp, inline_scripts, parse_changelog, precache_list,
    service_worker,
};
use unipath_tools::{COURSE_STREAMS, CURATED_CUTOFFS, REQUIREMENTS};

fn read(path: &str) -> String {
    let root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).expect(path)
}

#[test]
fn base64_matches_rfc_4648_vectors() {
    let cases = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];
    for (input, want) in cases {
        assert_eq!(base64(input.as_bytes()), want, "{input}");
    }
}

#[test]
fn csp_hash_is_sha256_base64() {
    assert_eq!(
        csp_hash(""),
        "'sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU='"
    );
}

#[test]
fn only_inline_script_bodies_are_hashed() {
    let html = r#"<head><script src="/boot.js"></script>
<script type="module">import init from '/a.js';
init();</script><script>B</script></head>"#;
    assert_eq!(
        inline_scripts(html),
        vec!["import init from '/a.js';\ninit();", "B"]
    );
}

#[test]
fn csp_goes_under_the_site_wide_rule_without_unsafe_inline() {
    let base = "/*\n  X-Frame-Options: DENY\n\n/sw.js\n  Cache-Control: no-cache\n";
    let out = headers_with_csp(base, &["'sha256-abc='".to_string()]).expect("has /*");
    let first_rule: Vec<&str> = out.split("\n\n").next().unwrap_or("").lines().collect();
    let csp = first_rule
        .iter()
        .find(|l| l.trim_start().starts_with("Content-Security-Policy:"))
        .expect("CSP line in the /* rule");
    for part in [
        "default-src 'self'",
        "script-src 'self' 'wasm-unsafe-eval' 'sha256-abc='",
        "style-src 'self'",
        "object-src 'none'",
        "base-uri 'none'",
        "form-action 'none'",
        "frame-ancestors 'none'",
    ] {
        assert!(csp.contains(part), "{part} missing from {csp}");
    }
    assert!(!out.contains("unsafe-inline"));
    assert!(out.contains("/sw.js\n  Cache-Control: no-cache"));
    assert!(headers_with_csp("/sw.js\n  X: y\n", &[]).is_err());
    // Running `pages` twice on one build must not stack two policies.
    let again = headers_with_csp(&out, &["'sha256-new='".to_string()]).expect("has /*");
    assert_eq!(again.matches("Content-Security-Policy").count(), 1);
    assert!(again.contains("'sha256-new='") && !again.contains("'sha256-abc='"));
}

#[test]
fn precache_lists_pages_by_url_and_skips_build_files() {
    let files = [
        "index.html",
        "_headers",
        "sw.js",
        ".assetsignore",
        "unipath-app-1a2b_bg.wasm",
        "courses/index.html",
        "courses/medicine-x/index.html",
        "static/app.css",
    ]
    .map(String::from);
    assert_eq!(
        precache_list(&files),
        vec![
            "/",
            "/courses/",
            "/courses/medicine-x/",
            "/static/app.css",
            "/unipath-app-1a2b_bg.wasm",
        ]
    );
}

#[test]
fn service_worker_names_its_cache_by_version() {
    let sw = service_worker("abc123", &["/".to_string(), "/a b.css".to_string()]);
    assert!(sw.contains(r#"const CACHE = "unipath-abc123";"#));
    assert!(sw.contains(r#"const FILES = ["/","/a b.css"];"#));
    // Old caches go on activate, so an update never mixes versions.
    assert!(sw.contains("caches.delete"));
    assert!(sw.contains(r#"cache: "reload""#));
}

#[test]
fn service_worker_never_answers_api_requests() {
    let sw = service_worker("v", &["/".to_string()]);
    // The study guide's POST /api/guide must always reach the network: a cached
    // or offline-page answer would look like a real reply.
    let bypass = "if (url.pathname.startsWith(\"/api/\")) return;";
    let at = sw.find(bypass).expect("sw.js skips /api/");
    let respond = sw
        .find("e.respondWith")
        .expect("sw.js answers other requests");
    assert!(at < respond, "the /api/ check runs before any respondWith");
}

#[test]
fn changelog_entries_are_dated_newest_first_and_render() {
    let entries = parse_changelog(&read("data/changelog.json")).expect("valid changelog");
    assert!(!entries.is_empty());
    let cutoffs = serde_json::from_str(&read(CURATED_CUTOFFS)).expect("cutoffs");
    let streams = serde_json::from_str(&read(COURSE_STREAMS)).expect("streams");
    let requirements = requirements_data::parse(&read(REQUIREMENTS)).expect("requirements");
    let history =
        serde_json::from_str(&read(unipath_tools::history_data::HISTORY)).expect("history");
    let site = SiteData {
        cutoffs: &cutoffs,
        streams: &streams,
        requirements: &requirements,
        ugc_published_on: "2026-07-31",
        history: &history,
    };
    let page = changelog_page(&site, &entries);
    assert_eq!(page.path, "changelog/index.html");
    for e in &entries {
        assert!(page.html.contains(&unipath_core::text::long_date(&e.date)));
        assert!(page.html.contains("<script src=\"/boot.js\"></script>"));
    }
    assert!(
        !page.html.contains("<script>"),
        "no inline script on static pages"
    );
    assert!(
        parse_changelog(
            r#"[{"date":"2026-01-02","change":"a"},{"date":"2026-03-04","change":"b"}]"#
        )
        .is_err()
    );
    assert!(parse_changelog(r#"[{"date":"2 Jan","change":"a"}]"#).is_err());
    assert!(parse_changelog(r#"[{"date":"2026-01-02","change":" "}]"#).is_err());
    // Links on the page must be https, never javascript: or data:.
    assert!(
        parse_changelog(
            r#"[{"date":"2026-01-02","change":"a","source_url":"javascript:alert(1)"}]"#
        )
        .is_err()
    );
}

#[test]
fn photography_page_carries_cc_by_sa_and_pexels_credits() {
    let cutoffs = serde_json::from_str(&read(CURATED_CUTOFFS)).expect("cutoffs");
    let streams = serde_json::from_str(&read(COURSE_STREAMS)).expect("streams");
    let requirements = requirements_data::parse(&read(REQUIREMENTS)).expect("requirements");
    let history =
        serde_json::from_str(&read(unipath_tools::history_data::HISTORY)).expect("history");
    let site = SiteData {
        cutoffs: &cutoffs,
        streams: &streams,
        requirements: &requirements,
        ugc_published_on: "2026-07-31",
        history: &history,
    };
    let page = photography_page(&site);
    assert_eq!(page.path, "photography/index.html");
    assert!(page.html.contains("<script src=\"/boot.js\"></script>"));
    assert!(!page.html.contains("<script>"));
    for required in [
        "/assets/hero-students.webp",
        "/assets/state-campus.webp",
        "/assets/private-campus.webp",
        "/assets/planning-desk.webp",
        "Kiran Pokuri Photography",
        "Ruwan 14",
        "Osanda97",
        "Bia Limova",
        "https://creativecommons.org/licenses/by-sa/4.0/",
        "https://www.pexels.com/license/",
    ] {
        assert!(page.html.contains(required), "missing {required}");
    }
}
