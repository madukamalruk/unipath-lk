# UniPath LK

Find the post-A/L routes that fit a Sri Lankan student's Z-score, district and budget: state university cut-offs, alternative routes, and month-by-month cost.

Live: https://unipath-lk.madukz.workers.dev

Status: early development. See [docs/plan.md](docs/plan.md).

## Stack
Rust, Leptos (runs in the browser as WebAssembly), Trunk, Cloudflare Workers static assets.

## Develop
```sh
cargo test --workspace
cargo run -p unipath-tools -- validate
cd crates/app && trunk serve
```
Release build: `trunk build --release` in `crates/app` (needs `wasm-opt` version 134 on PATH, or Trunk downloads it).

## Privacy
The checker runs entirely in the browser. Your stream, district and Z-score are never sent anywhere; the only thing stored on your device is the colour theme you pick.

## Data
- Cut-offs: the University Grants Commission's official 2025/2026 minimum Z-score publication (31 July 2026), transcribed from the
  [Sri Lanka university cut-off marks dataset](https://github.com/HiranthaSandaruwan/sri-lanka-university-cutoff-marks)
  by Hirantha Sandaruwan Lakshan, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  Changes: values converted to exact ten-thousandths, every cell checked against the official PDF, aptitude-test flag corrected on 4 courses.
- Which A/L streams may apply to each course, and the A/L subject rules: the UGC Student Handbook 2025/26, sections 2.1 and 2.2 (page per course in the app).
- Sources, dates and SHA-256 hashes: [`data/sources.json`](data/sources.json).

Cut-offs are historical facts for one intake. They do not predict or guarantee future selection.
