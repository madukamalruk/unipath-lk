//! `unipath-tools <command>`, run from the repository root.

use std::path::Path;
use std::process::ExitCode;

use sha2::{Digest, Sha256};
use unipath_tools::{
    CORRECTIONS, COURSE_STREAMS, CURATED_CUTOFFS, CourseStreams, CuratedCutoffs, FileCheck,
    PROGRAMMES, RAW_CUTOFFS, REQUIREMENTS, SOURCES, apply_corrections, history_data,
    import_dataset, pages, requirements_data, site, to_curated_json, ugc_published_on,
    ugc_source_url, validate_course_streams, validate_cutoffs, validate_programmes,
    validate_requirements, validate_sources,
};

const CHANGELOG: &str = "data/changelog.json";
const UNICODES: &str = "data/curated/unicodes-2025-2026.json";

const USAGE: &str = "Usage: unipath-tools <command>

Commands:
  import     data/raw dataset + data/corrections -> data/curated/cutoffs-2025-2026.json
  import-history  data/raw/ugc-history -> data/curated/history/cutoffs-history.json (past intakes)
  validate   check data/sources.json, raw file hashes, cut-offs, stream map, requirements and programmes
  pages DIR  after trunk build: course pages, changelog, sitemap, robots.txt, CSP in _headers, sw.js";

fn main() -> ExitCode {
    let root = Path::new(".");
    if !root.join(SOURCES).exists() {
        eprintln!("error: run from the repository root ({SOURCES} not found)");
        return ExitCode::FAILURE;
    }
    let result = match std::env::args().nth(1).as_deref() {
        Some("import") => import(root),
        Some("import-history") => import_history(root),
        Some("validate") => validate(root),
        Some("pages") => match std::env::args().nth(2) {
            Some(dir) => write_pages(root, Path::new(&dir)),
            None => Err(vec![format!("pages needs an output directory\n\n{USAGE}")]),
        },
        None | Some("help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(vec![format!("unknown command: {other}\n\n{USAGE}")]),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problems) => {
            for p in problems {
                eprintln!("error: {p}");
            }
            ExitCode::FAILURE
        }
    }
}

fn read(root: &Path, path: &str) -> Result<String, Vec<String>> {
    std::fs::read_to_string(root.join(path)).map_err(|e| vec![format!("cannot read {path}: {e}")])
}

/// Raw dataset plus corrections, exactly as `import` writes it.
fn build_curated(root: &Path) -> Result<(CuratedCutoffs, usize), Vec<String>> {
    let sources = read(root, SOURCES)?;
    validate_sources(root, &sources)?;
    let url = ugc_source_url(&sources).map_err(|e| vec![e])?;
    let checked_on = checked_on_of_dataset(&sources)?;
    let mut curated = import_dataset(&read(root, RAW_CUTOFFS)?, &url, &checked_on)?;
    let applied = apply_corrections(&mut curated, &read(root, CORRECTIONS)?)?;
    validate_cutoffs(&curated)?;
    Ok((curated, applied))
}

fn import(root: &Path) -> Result<(), Vec<String>> {
    let (curated, applied) = build_curated(root)?;
    let out = root.join(CURATED_CUTOFFS);
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| vec![e.to_string()])?;
    }
    std::fs::write(&out, to_curated_json(&curated)).map_err(|e| vec![e.to_string()])?;
    println!(
        "wrote {CURATED_CUTOFFS} ({} courses, {applied} corrections applied)",
        curated.courses.len()
    );
    Ok(())
}

fn import_history(root: &Path) -> Result<(), Vec<String>> {
    let curated: CuratedCutoffs = serde_json::from_str(&read(root, CURATED_CUTOFFS)?)
        .map_err(|e| vec![format!("{CURATED_CUTOFFS}: {e}")])?;
    let h = history_data::build_history(root, &read(root, SOURCES)?, &curated)?;
    let out = root.join(history_data::HISTORY);
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| vec![e.to_string()])?;
    }
    std::fs::write(&out, history_data::to_history_json(&h)).map_err(|e| vec![e.to_string()])?;
    println!(
        "wrote {} ({} past intakes, {} courses)",
        history_data::HISTORY,
        h.intakes.len(),
        h.courses.len()
    );
    Ok(())
}

fn checked_on_of_dataset(sources: &str) -> Result<String, Vec<String>> {
    let v: serde_json::Value = serde_json::from_str(sources).map_err(|e| vec![e.to_string()])?;
    v["sources"]
        .as_array()
        .and_then(|list| {
            list.iter()
                .find(|s| s["file"] == RAW_CUTOFFS)
                .and_then(|s| s["checked_on"].as_str())
        })
        .map(str::to_string)
        .ok_or_else(|| vec![format!("no checked_on for {RAW_CUTOFFS} in {SOURCES}")])
}

fn validate(root: &Path) -> Result<(), Vec<String>> {
    for (id, check) in validate_sources(root, &read(root, SOURCES)?)? {
        match check {
            FileCheck::Verified => println!("ok    {id}: file present, sha256 matches"),
            FileCheck::NotPresent => println!("skip  {id}: not downloaded (not committed)"),
            FileCheck::LinkOnly => println!("link  {id}: web page, linked not stored"),
        }
    }
    let curated: CuratedCutoffs = serde_json::from_str(&read(root, CURATED_CUTOFFS)?)
        .map_err(|e| vec![format!("{CURATED_CUTOFFS}: {e}")])?;
    let s = validate_cutoffs(&curated)?;
    println!(
        "ok    {CURATED_CUTOFFS}: {} courses, {} cells, {} NQC, {} all-island merit, {} aptitude test",
        s.courses, s.cells, s.nqc, s.all_island_merit, s.aptitude_test
    );
    // The shipped file must be exactly what import produces: no hand edits.
    let (rebuilt, applied) = build_curated(root)?;
    if rebuilt != curated {
        return Err(vec![format!(
            "{CURATED_CUTOFFS} differs from raw data + {CORRECTIONS}; run `import`"
        )]);
    }
    println!("ok    {CURATED_CUTOFFS} = raw dataset + {applied} corrections");
    let streams: CourseStreams = serde_json::from_str(&read(root, COURSE_STREAMS)?)
        .map_err(|e| vec![format!("{COURSE_STREAMS}: {e}")])?;
    let n = validate_course_streams(&streams, &curated, &read(root, SOURCES)?)?;
    println!("ok    {COURSE_STREAMS}: {n} courses, every cut-off course mapped");
    let r = validate_requirements(&read(root, REQUIREMENTS)?, &streams, &read(root, SOURCES)?)?;
    println!(
        "ok    {REQUIREMENTS}: {} courses, {} rules encoded, {} unknown (not encoded)",
        r.courses, r.encoded, r.unencoded
    );
    let subjects: Vec<String> = requirements_data::parse(&read(root, REQUIREMENTS)?)?
        .subjects
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let p = validate_programmes(&read(root, PROGRAMMES)?, &subjects, &read(root, SOURCES)?)?;
    println!(
        "ok    {PROGRAMMES}: {} programmes ({} A/L rules encoded, {} not encoded), {} stated progressions",
        p.programmes, p.encoded, p.unencoded, p.progressions
    );
    let h = history_data::validate_history(
        root,
        &read(root, SOURCES)?,
        &curated,
        &read(root, history_data::HISTORY)?,
    )?;
    println!(
        "ok    {}: {} past intakes, {} courses, {} listed course-intakes; dataset 2025/26 = ours ({} cells)",
        history_data::HISTORY,
        h.intakes,
        h.courses,
        h.listed,
        h.latest_cells_checked
    );
    let log = site::parse_changelog(&read(root, CHANGELOG)?)?;
    println!(
        "ok    {CHANGELOG}: {} entries, dated, newest first",
        log.len()
    );
    let u = validate_unicodes(&read(root, UNICODES)?, &curated)?;
    println!("ok    {UNICODES}: {u} course Uni-Codes mapped");
    Ok(())
}

fn validate_unicodes(json: &str, cutoffs: &CuratedCutoffs) -> Result<usize, Vec<String>> {
    #[derive(serde::Deserialize)]
    struct Row {
        course: String,
        university: String,
        uni_code: String,
    }
    #[derive(serde::Deserialize)]
    struct File {
        source_id: String,
        source_url: String,
        checked_on: String,
        courses: Vec<Row>,
    }
    let file: File = serde_json::from_str(json).map_err(|e| vec![format!("{UNICODES}: {e}")])?;
    if file.source_id.trim().is_empty()
        || !file.source_url.starts_with("https://")
        || file.checked_on.trim().is_empty()
    {
        return Err(vec![format!("{UNICODES}: invalid source metadata")]);
    }
    if file.courses.len() != cutoffs.courses.len() {
        return Err(vec![format!(
            "{UNICODES}: expected {} rows, got {}",
            cutoffs.courses.len(),
            file.courses.len()
        )]);
    }
    for (a, b) in file.courses.iter().zip(&cutoffs.courses) {
        if a.course != b.course || a.university != b.university {
            return Err(vec![format!(
                "{UNICODES}: mismatch on {} / {}",
                b.course, b.university
            )]);
        }
        let bytes = a.uni_code.as_bytes();
        let valid_code = bytes.len() == 4
            && bytes[..3].iter().all(u8::is_ascii_digit)
            && bytes[3].is_ascii_uppercase();
        if !valid_code {
            return Err(vec![format!(
                "{UNICODES}: bad uni_code {:?} on {}",
                a.uni_code, a.course
            )]);
        }
    }
    Ok(file.courses.len())
}

/// Stylesheets the static pages link to, copied as they are.
const PAGE_STYLES: [&str; 3] = [
    "crates/app/style/tokens.css",
    "crates/app/style/app.css",
    "crates/app/style/pages.css",
];

fn write_pages(root: &Path, out: &Path) -> Result<(), Vec<String>> {
    let err = |e: std::io::Error| vec![e.to_string()];
    let cutoffs: CuratedCutoffs = serde_json::from_str(&read(root, CURATED_CUTOFFS)?)
        .map_err(|e| vec![format!("{CURATED_CUTOFFS}: {e}")])?;
    let streams: CourseStreams = serde_json::from_str(&read(root, COURSE_STREAMS)?)
        .map_err(|e| vec![format!("{COURSE_STREAMS}: {e}")])?;
    let requirements = requirements_data::parse(&read(root, REQUIREMENTS)?)?;
    let published = ugc_published_on(&read(root, SOURCES)?).map_err(|e| vec![e])?;
    let history: history_data::CutoffHistory =
        serde_json::from_str(&read(root, history_data::HISTORY)?)
            .map_err(|e| vec![format!("{}: {e}", history_data::HISTORY)])?;
    let site = pages::SiteData {
        cutoffs: &cutoffs,
        streams: &streams,
        requirements: &requirements,
        ugc_published_on: &published,
        history: &history,
    };
    let mut built = pages::build_pages(&site)?;
    let course_pages = built.len() - 1;
    let changelog = site::parse_changelog(&read(root, CHANGELOG)?)?;
    built.push(pages::changelog_page(&site, &changelog));
    built.push(pages::photography_page(&site));
    for page in &built {
        let path = out.join(&page.path);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(err)?;
        }
        std::fs::write(&path, &page.html).map_err(err)?;
    }
    let style_dir = out.join(pages::STYLE_DIR);
    std::fs::create_dir_all(&style_dir).map_err(err)?;
    for style in PAGE_STYLES {
        let name = Path::new(style)
            .file_name()
            .ok_or_else(|| vec![style.to_string()])?;
        std::fs::copy(root.join(style), style_dir.join(name)).map_err(err)?;
    }
    std::fs::write(
        out.join("sitemap.xml"),
        pages::sitemap(pages::SITE_URL, &built, &cutoffs.checked_on),
    )
    .map_err(err)?;
    std::fs::write(
        out.join("robots.txt"),
        format!(
            "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
            pages::SITE_URL
        ),
    )
    .map_err(err)?;
    // Trunk's module loader is inline and changes every build: hash it now.
    let shell = std::fs::read_to_string(out.join("index.html")).map_err(err)?;
    let hashes: Vec<String> = site::inline_scripts(&shell)
        .iter()
        .map(|s| site::csp_hash(s))
        .collect();
    let base = std::fs::read_to_string(out.join("_headers")).map_err(err)?;
    std::fs::write(
        out.join("_headers"),
        site::headers_with_csp(&base, &hashes).map_err(|e| vec![e])?,
    )
    .map_err(err)?;
    let mut files = Vec::new();
    list_files(out, out, &mut files).map_err(err)?;
    files.sort();
    let precache = site::precache_list(&files);
    // The worker's own code counts too, so changing it starts a fresh cache.
    let mut hasher = Sha256::new();
    hasher.update(site::service_worker("", &precache).as_bytes());
    for f in &files {
        if f != "sw.js" {
            hasher.update(f.as_bytes());
            hasher.update(std::fs::read(out.join(f)).map_err(err)?);
        }
    }
    let version: String = hasher.finalize()[..6]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    std::fs::write(out.join("sw.js"), site::service_worker(&version, &precache)).map_err(err)?;
    println!(
        "wrote {course_pages} course pages + index + changelog, sitemap.xml, robots.txt, _headers (CSP, {} inline hashes) and sw.js ({} files, version {version}) into {} ({} rows in {CURATED_CUTOFFS})",
        hashes.len(),
        precache.len(),
        out.display(),
        cutoffs.courses.len()
    );
    Ok(())
}

/// Every file under `dir`, as a `/`-separated path relative to `base`.
fn list_files(base: &Path, dir: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            list_files(base, &path, out)?;
        } else if let Ok(rel) = path.strip_prefix(base) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}
