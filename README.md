# UniPath LK

Find the post-A/L routes that fit a Sri Lankan student's Z-score, district and budget: state university cut-offs, other routes (SLIATE, NVQ, Open University, external and private degrees), and month-by-month cost.

**Live: https://unipath-lk.madukz.workers.dev**

| Desktop | Phone (375 px) |
| --- | --- |
| ![Checker results on desktop: 122 courses open to Biological Science in Kandy, grouped by whether the Z-score meets last intake's minimum](docs/screenshots/desktop.jpg) | ![The same results on a 375 px phone screen](docs/screenshots/mobile-375.jpg) |

## What it does
- **Z-score checker:** compares your Z-score with the 2025/26 minimum for every course in your district, checks A/L subject rules, and shows which intake each figure comes from.
- **Course pages:** one static page per course (260), with every district's minimum, the subject rule and its source, plus past intakes back to 2016/17 ("Past intakes" on each result). Past figures live only on these pages, so the checker still loads one intake.
- **Other routes:** direct entries and multi-step paths across SLIATE, NVQ providers, OUSL, BIT external, and private institutes (SLIIT 2026 fee schedule plus NSBM, IIT, ICBT, APIIT, and CINEC — unpublished fees stay unverified, never guessed), with provider and fee filters.
- **Cost and cash flow:** your own fee and income figures, month by month. Unknown costs stay unknown, never zero.
- **Shortlist and plan:** save up to three courses or routes, compare them, print, or share a link.
- **Retake decision aid:** compare starting an alternative route now against waiting to retake G.C.E. A/L, with preparation expenses kept separate from monthly income forgone and official UGC 3-attempt rules linked to the handbook.
- **Preference order helper:** rank up to 125 UGC Uni-Codes top-down with aptitude-test, all-island-merit, and subject-rule warnings ready for checking against your UGC application.
- **Study guide (Panel 07):** four ready questions (what NQC means, your smallest gaps, retake rules, private fees) answered on your device from the same sourced data. When you are online you can also type a question: only that text, plus course or programme IDs you tick, goes to a small Worker that answers with Cloudflare Workers AI (built with Llama) from our curated facts, strips any link or ID it did not supply, and always adds "Historical 2025/26 facts — not a prediction. Verify official sources."
- **Works offline** once opened, and installs as an app.
- **[Data changelog](https://unipath-lk.madukz.workers.dev/changelog/)**, and a "Report an error" link on every page.

Everything about you is worked out by deterministic Rust in your browser. The only server code is the optional `/api/guide` Worker for typed questions.

## Architecture

```mermaid
flowchart LR
  raw["data/raw<br/>official files, never edited"] --> tools["unipath-tools<br/>import · validate"]
  tools --> curated["data/curated<br/>versioned JSON, source_url + checked_on"]
  curated --> app["crates/app<br/>Leptos UI (WASM)"]
  core["crates/core<br/>pure rules: eligibility, routes, cash flow"] --> app
  core --> pages
  curated --> pages["unipath-tools pages<br/>course pages, changelog, sitemap,<br/>CSP header, service worker"]
  app --> dist["dist/"]
  pages --> dist
  dist --> cf["Cloudflare Workers<br/>static assets"]
  curated --> worker["worker/<br/>POST /api/guide<br/>retrieve · Workers AI · verify"]
  worker --> cf
```

- `crates/core` has no I/O, clock or UI types, so every rule is unit-tested natively.
- The app ships its data inside the WASM; the first load is under the 450 KB gzip budget (432 KB gzip).
- `worker/` is a plain JS module with no npm dependencies. Only `/api/*` runs it (`run_worker_first`); it accepts `{question, course_slugs?, programme_ids?}` and nothing else (≤ 500 characters, ≤ 4 KB, same origin, 5 a minute), and returns 503 when Workers AI is unavailable so the app falls back to its ready answers. The service worker never caches `/api/`.
- After `trunk build`, `unipath-tools pages` writes the static pages, hashes Trunk's inline loader into the `Content-Security-Policy` (no `unsafe-inline`), and writes `sw.js`. The worker's cache name comes from a hash of every file, so a new deploy replaces the old cache instead of mixing versions.

## Privacy
- Your stream, district, Z-score, grades and money figures never leave your browser and are never stored on a server. The study guide sends only the question you type, plus course or programme IDs you choose to tick; nothing is logged or kept.
- There are no cookies, analytics or third-party requests; the CSP allows only this site.
- Stored on your device: the colour theme, and your shortlist only if you tick "Keep my shortlist on this device". "Clear my data" empties both.
- A share link carries your details after the `#`, which browsers never send to a server. Anyone you give it to can see them.
- "Report an error" opens a GitHub issue with only the page name filled in.

## Develop
```sh
cargo test --workspace
node --test worker/
cargo run -p unipath-tools -- validate
cd crates/app && trunk serve
```
Release build: `trunk build --release --offline` in `crates/app`, then `cargo run -p unipath-tools -- pages crates/app/dist` from the root. `npx wrangler dev` serves `dist` with the real headers.

## Data
- Cut-offs: the University Grants Commission's official 2025/2026 minimum Z-score publication (31 July 2026), transcribed from the
  [Sri Lanka university cut-off marks dataset](https://github.com/HiranthaSandaruwan/sri-lanka-university-cutoff-marks)
  by Hirantha Sandaruwan Lakshan, licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
  Changes: values converted to exact ten-thousandths, every cell checked against the official PDF, aptitude-test flag corrected on 4 courses.
- Past intakes (2016/17 to 2024/25): the [Sri Lanka UGC cut-offs dataset](https://github.com/madukamalruk/sri-lanka-ugc-cutoffs-dataset) (MIT), pinned to one commit, each year linked to its official UGC PDF (SHA-256 matched). Extracted from the PDFs and spot-checked, 20 cells per intake ([`docs/history-spot-check.md`](docs/history-spot-check.md)), not checked cell by cell. 2021/22 is the list from before re-scrutiny; 2017/18 and the 2020/21 old-syllabus list are not included.
- Which A/L streams may apply to each course, and the A/L subject rules: the UGC Student Handbook 2025/26, sections 2.1 and 2.2.
- Other routes: each provider's official page or document, linked with the date it was checked.
- Sources, dates and SHA-256 hashes: [`data/sources.json`](data/sources.json). What changed and when: [`data/changelog.json`](data/changelog.json).

Cut-offs are historical facts for one intake. They do not predict or guarantee future selection.
