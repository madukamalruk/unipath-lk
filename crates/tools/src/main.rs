//! `unipath-tools <command>`, run from the repository root.

use std::path::Path;
use std::process::ExitCode;

use unipath_tools::{
    CORRECTIONS, COURSE_STREAMS, CURATED_CUTOFFS, CourseStreams, CuratedCutoffs, FileCheck,
    RAW_CUTOFFS, REQUIREMENTS, SOURCES, apply_corrections, import_dataset, to_curated_json,
    ugc_source_url, validate_course_streams, validate_cutoffs, validate_requirements,
    validate_sources,
};

const USAGE: &str = "Usage: unipath-tools <command>

Commands:
  import     data/raw dataset + data/corrections -> data/curated/cutoffs-2025-2026.json
  validate   check data/sources.json, raw file hashes, cut-offs, stream map and requirements";

fn main() -> ExitCode {
    let root = Path::new(".");
    if !root.join(SOURCES).exists() {
        eprintln!("error: run from the repository root ({SOURCES} not found)");
        return ExitCode::FAILURE;
    }
    let result = match std::env::args().nth(1).as_deref() {
        Some("import") => import(root),
        Some("validate") => validate(root),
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
    Ok(())
}
