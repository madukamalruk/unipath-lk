# UniPath LK — Plan

_Status: **approved 2026-12-05** · Last updated: 2026-12-05 (step 4 live)_

Each step is a vertical slice that can be run and checked. Sizes: S (an hour or two), M (about a session), L (several sessions, mostly data work). Steps 1–4 are the first release.

## First release (aim: live around the A/L 2026 results)

- [x] **1. Project setup** (S) — done 2026-12-05. fmt, clippy (`-D warnings`), tests (1 passed) and `trunk build --release --offline` green; release WASM 56.7 KB (22.3 KB gzip) without wasm-opt. Disk: `D:\rust\rustup` 1009 MB, `D:\rust\cargo` 198 MB, tools 49 MB, downloads 80 MB; nothing added on `C:` except the project.
  - Goal: an empty but healthy Rust workspace under git.
  - **Disk rule:** nothing toolchain-related goes on `C:`. User env vars `RUSTUP_HOME=D:\rust\rustup`, `CARGO_HOME=D:\rust\cargo`, `CARGO_TARGET_DIR=D:\rust\target`; extra tools in `D:\rust\tools\bin` (on PATH). See `docs/decisions.md`.
  - **Toolchain:** Rust stable `x86_64-pc-windows-gnu` with its bundled MinGW linker. Reason: Build Tools 2026 (MSVC linker) is installed but the Windows SDK libraries are missing, and adding the SDK would install onto `C:`. Fallback C compiler: `D:\msys64\ucrt64\bin\gcc.exe`.
  - Needs your yes, with measured download sizes (2026-12-05):
    - `rustup-init.exe` (GNU host) 14.9 MB, plus the toolchain with `rustfmt`, `clippy` and the `wasm32-unknown-unknown` target, 181.6 MB in total (rustc 104.2, rust-std host 28.1, rust-std wasm32 23.0, cargo 12.2, rust-mingw 5.5, clippy 5.2, rustfmt 3.4). Unpacked size is several times larger; measured after install.
    - Trunk 0.22.2 prebuilt zip, 8.9 MB (no `cargo install`).
    - wasm-bindgen CLI 0.2.130 prebuilt, 8.0 MB (same version as the crate, so Trunk does not download its own copy).
    - Later, not now: wasm-opt (Binaryen version_134 archive 119.8 MB; keep only `wasm-opt.exe`) in step 4; Wrangler 4.171.0 (9.3 MB unpacked plus its `workerd` binary, 114.1 MB unpacked) in step 4.
  - Files: `Cargo.toml` (workspace, size-optimised `[profile.release]`: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`), `rust-toolchain.toml`, `crates/{core,app,tools}`, `crates/app/{index.html,Trunk.toml}`, `.gitignore`, `.env.example`, `README.md`.
  - Verify: `cargo fmt --all --check`, clippy with `-D warnings`, `cargo test --workspace` (one smoke test), `trunk build --release`; `git check-ignore -v .env .claude/settings.local.json` before the first commit; `.env.example` is not ignored; `C:` free space unchanged apart from the project files.

- [x] **2. Verified cut-offs and the eligibility core** (M) — done 2026-12-05. Core: 36 tests red then green. Tools: 13 tests (G1–G6 written after the code; G8 red then green). `validate`: 260 courses, 6,500 cells, 1,026 NQC, 23 all-island merit, 24 aptitude test. PDF cross-check (`scripts/crosscheck_pdf.py`, report in `data/reports/`): all 6,500 cells equal; 0 unexplained differences; 4 aptitude flags corrected via `data/corrections/`; 1 explained label typo in the PDF (Social Work, "University of Jayewardenepura"). fmt, clippy `-D warnings` green.
  - Goal: trusted data and the answer to "do I pass this cut-off?".
  - Needs your yes: downloading the UGC cut-off PDF and the community dataset into `data/raw/`.
  - Files: `data/raw/`, `data/curated/cutoffs-2025-2026.json`, `data/corrections/`, `scripts/crosscheck_pdf.py`, `data/sources.json` (URL, date, SHA-256, licence), `crates/tools` (import, validate), `crates/core/src/eligibility.rs`, behaviour cases.
  - Verify: you approve the behaviour cases first (PRD F2); tests go red then green; all cells compared against the official PDF with zero unexplained differences.

- [x] **3. Design system with Claude design** (S–M, no app code) — signed off by the owner 2026-12-05.
  - Goal: approved look before UI work.
  - Output: `crates/app/style/tokens.css`, CSS custom properties for colour (light and dark through `prefers-color-scheme` plus a `data-theme` override), type scale, spacing, radius, shadow and motion (with a `prefers-reduced-motion` fallback); mockups of checker, results, course page, route compare and cash flow that use only those tokens; mobile first.
  - Verify: every text/background token pair checked against WCAG 2.2 AA; mockups render from `tokens.css` without extra hard-coded values; you sign off.
  - Result 2026-12-05: "Passbook" direction chosen. `tokens.css` written; `scripts/contrast_check.py` checks 33 pairs × light and dark, 0 failures (lowest: `ink-faint` on ground 5.06:1, `border-control` on ground 3.76:1), report in `docs/design/contrast.md`. Mockups in `docs/design/mockups/` (checker, course, routes, cashflow); `scripts/token_lint.py` finds 0 raw values. Checked in the browser at 375 px and 1280 px, light and dark; no horizontal overflow at 375 px. Open with `python -m http.server 8137 --bind 127.0.0.1` from the repo root, then `http://127.0.0.1:8137/docs/design/mockups/checker.html`.

- [x] **4. Z-score checker, live** (M)
  - Goal: stream + admission district + Z-score → results, on a public URL.
  - Files: `crates/app` (form, results, filters, notices, attribution; styles built on `style/tokens.css`), `data/curated/course-streams.json` (course to stream map, checked against the handbook), `wrangler.jsonc`, CI workflow.
  - Turn on `data-wasm-opt="z"` once `wasm-opt.exe` is in `D:\rust\tools\bin`.
  - Needs you: yes for the wasm-opt and Wrangler downloads (sizes in step 1; Wrangler goes in a folder on `D:`, not the project's `node_modules`); Cloudflare account and `wrangler login` done by you; yes for creating the public GitHub repository `unipath-lk`, the first push and the deploy to `*.workers.dev`.
  - Verify: browser check at 375 px and desktop, light and dark; network log shows no profile values; first-load size measured against the 400 KB target; live URL opens.
  - Progress 2026-12-05 (everything except the live URL):
    - wasm-opt 134 installed in `D:\rust\tools\bin` (only `wasm-opt.exe` kept from the archive). WASM builds with the `wasm-release` profile (`strip = false`, wasm-opt `-Oz`); the wasm-bindgen strip warning is gone.
    - `data/curated/course-streams.json`: 125 course names → streams from the UGC handbook (sections 2.1, 2.2, page numbers kept); handbook added to `data/sources.json`; case G9 tests red then green; `validate` checks it.
    - Checker in `crates/app`: stream, district and Z-score form with field errors; results in four groups (closest to the line first); "Open to my stream" / "All courses" filter; subject, language and 2025/26 notices; the three NQC reasons; source stamp; CC BY 4.0 credit; theme toggle. App tests 6 (red then green).
    - Size: first load 139.0 KB gzip in total (WASM 125.9 KB, JS 6.5 KB, CSS 5.0 KB, HTML 1.5 KB) against the 400 KB budget.
    - Browser (release build): 375 px and 1280 px, light and dark, no horizontal overflow; figures match the Step 3 mockup; network log shows only the five page-load files, no request after a check, no query string; `localStorage` holds only `unipath-theme`.
    - `wrangler.jsonc` (static assets from `crates/app/dist`), `crates/app/_headers`, `.github/workflows/ci.yml` (fmt, clippy native and wasm, tests, validate, token lint, release build, size budget).
    - Release 2026-12-05: Wrangler 4.171.0 in `D:\tools\wrangler` (npm cache `D:\cache\npm`); public repository https://github.com/madukamalruk/unipath-lk; CI green (run 47490942199). Binaryen tagged 134 as `version_134.a`, so CI installs wasm-opt itself (checksum verified) instead of Trunk's 404ing download. `.assetsignore` keeps `.trunk-lock` out of the upload; `_headers` lost a newline that merged two headers, fixed and redeployed.
    - Live: https://unipath-lk.madukz.workers.dev (version c4ee4e61; the owner renamed the workers.dev subdomain the same day). Four security headers present; WASM served with Brotli. Browser check on the live URL: 375 px and 1280 px, light and dark, no horizontal overflow; results match the local build; network log shows only the five page-load files, nothing after a check, no query string; no cookies, `localStorage` empty until the theme is toggled.

## After the first release

- [x] **5. Subject requirements** (L) — done 2026-12-05. `data/curated/requirements/requirements-2025-2026.json`: 125 courses, 99 rules encoded, 26 unknown (Arts baskets, aesthetic and other whole-stream rules), each with handbook section and printed page. Core `requirements.rs`: tests q1–q9 red then green; tools G10 (4 tests) red then green; app r5, r6 and the subject-input test red then green. App: optional three subjects + grades, a "Your subjects do not meet the course's rule" group, and a "Subjects" panel per course with the rule, O/L conditions (not checked) and a handbook page link. fmt, clippy `-D warnings` (native and wasm32), `cargo test --workspace` green; `validate` green; `token_lint` 0 raw values. Release first load 172.4 KB gzip (WASM 159.1 KB). Browser check at 375 px and desktop, light and dark: Medicine fails with 1 C, Engineering passes with CM/Phys/Chem, no horizontal overflow, only asset requests on the network. CI green on cac80e8; deployed 2026-12-05, live version a7bac8ae, checked on https://unipath-lk.madukz.workers.dev (Medicine fails with 1 C, 24 courses in the subject-fail group, same as local).
  - Goal: pass / fail / unknown per course, from the UGC handbook.
  - Files: `data/curated/requirements/`, `core/src/requirements.rs`, UI "why" panel.
  - Verify: rule tests; a hand-checked sample per stream with page references; unencoded rules show unknown.

- [x] **6. Course pages and search** (M) — done 2026-12-05.
  - Goal: a static, indexable page per course–university row.
  - Files: `crates/tools` (page generator, sitemap), app search.
  - First: a short spike on rendering Leptos views to HTML at build time without clashing with the CSR build features; fallback is a plain HTML template.
  - Verify: page count equals row count; pages read with JavaScript off; live check.
  - Spike done, Leptos `to_html` needs the `ssr` feature, so plain templates (`crates/tools/src/pages.rs`, see decisions). `unipath-tools pages crates/app/dist` writes 260 course pages + `/courses/` index, `sitemap.xml` (262 URLs) and `robots.txt`; page count = row count (260), checked by G11 (7 tests, red then green) and over HTTP: all 261 static pages parse with scripts not run, 25 district rows each. App: course search (s1–s3 red then green), course names link to their pages, "Course pages" in the nav. fmt, clippy `-D warnings` (native and wasm32), `cargo test --workspace`, `validate`, `token_lint` (3 files, 0 raw values) green. Checker first load 180.3 KB gzip. Checked at 375 px and desktop, no horizontal overflow. CI green on eb7cca0; deployed 2026-12-05, live version 35ac664e, checked on https://unipath-lk.madukz.workers.dev: `/`, `/courses/`, `/courses/engineering-university-of-moratuwa/` (25 district rows, Kurunegala 2.0573) and `/sitemap.xml` (262 URLs) all 200.

- [x] **7. Alternative routes** (L) — done 2026-12-05.
  - Goal: at least 25 sourced programmes and their stated progressions; route search up to 4 steps with cycle protection.
  - Files: `data/curated/programmes/`, `core/src/routes.rs`, routes UI.
  - Verify: validation rejects records without source and date; route behaviour cases; every progression has a source.
  - `data/curated/programmes/programmes-2026.json` holds 34 programmes from 5 provider kinds (15 SLIATE HNDs from the 2026 admission guideline, UCSC and UoM external BIT, 6 OUSL, 4 UoVT NVQ-based, 6 SLIIT) and 7 progressions, each only where an official source states it; 28 A/L entry rules encoded, 6 not encoded (NVQ or O/L entry, or no stated rule), no fees. 13 web pages added to `data/sources.json` as `kind: "web_page"` (link only), plus the SLIATE and SLIIT PDFs (hashes, not committed). Core `routes.rs`: r1–r10 red then green (up to 4 steps, no programme twice, pass / fail / unknown per step, worst step decides). Tools: G12 (6 tests) rejects programmes and progressions without `source_url`, `checked_on` or `source_id`, and cross-checks subjects and sources; `validate` reports the file. App: "Other routes" under the checker with an area select, route cards with numbered steps, icon + text status per step and route, entry rule, conditions not checked, and source link with page and checked date. fmt, clippy `-D warnings` (native and wasm32), `cargo test --workspace`, `validate`, `token_lint` (0 raw values) green. Checker first load 212.0 KB gzip. Checked at 375 px and desktop: arts student, IT area 13 routes (6 met, 5 partly unknown, 2 not met), engineering HNDs not met; no horizontal overflow, no console errors. CI green on 8a0e18d; deployed 2026-12-05, live version 8ba8597f, checked on https://unipath-lk.madukz.workers.dev: same counts as local (IT 13 routes, 6 met; engineering 7, 6 not met) and the routes credit in the footer.

- [x] **7b. Profile and route precision** (M), PRD F5b — done 2026-12-05
  - Goal: optional O/L Mathematics and English grades, accepted study modes, travel range; programmes carry sourced O/L conditions, study modes and locations; a missing field that leaves routes unknown gets one clear prompt.
  - Files: `core/src/routes.rs` (O/L, mode and travel checks, unknown reasons), `core/src/places.rs` (district → province), programmes data and `programmes_data.rs`, app profile fields and prompts.
  - Rules: encode an O/L condition, mode or location only where the programme's source states it; otherwise it stays unknown. Mode and travel are their own reasons, never mixed into the entry rule. Add a goal area only when sourced programmes exist for it; validation fails on an empty area.
  - Verify: core tests first (O/L pass, credit, fail, unknown; mode and travel mismatch; prompt counts); G12 extended; browser check that O/L grades settle the SLIATE O/L conditions.
  - Core `routes.rs` r11–r15 and `places.rs` p1 red then green (O/L pass, fail and unknown, study mode, district and province reach, distance skips travel, prompt counts); tools G12 extended to 8 tests; programmes data: 20 O/L conditions, 30 programmes with modes, 15 with districts, all from the sources. App: optional O/L Mathematics and English, study-mode toggles and travel range in the routes panel, live; each step names its failing check or unknown reason; details list the O/L condition, modes and places with the source page; prompts ("Add your O/L Mathematics and English grades to settle 6 routes") focus the field. fmt, clippy `-D warnings` (native and wasm32), `cargo test --workspace` (118 tests), `validate`, `token_lint` (0 raw values) green. First load 225.6 KB gzip. Browser at 375 px and desktop: arts student in Mannar, IT area: 12 partly unknown / 1 not met; O/L S S clears the O/L prompt; O/L Mathematics W gives 7 not met with HNDIT "O/L condition not met"; prompt button focuses O/L Mathematics; no horizontal overflow, no console errors. CI green on 4f18d98; deployed 2026-12-08, live version c78b0e95, checked on https://unipath-lk.madukz.workers.dev: same counts and prompts as local (12 partly unknown / 1 not met; O/L S S clears the O/L prompt; Mathematics W gives 7 not met, HNDIT "O/L condition not met"), no console errors.

- [x] **8. Cost and cash flow** (M) — done 2026-12-08
  - Goal: month-by-month ledger, shortfall, student-entered figures, delay and price-rise "what if".
  - Files: `core/src/cashflow.rs`, chart UI.
  - Travel is its own cost line, counted once per month, so it is never double counted across steps or inside fees.
  - "Stress" preset: travel +40% and a 6-month delay together, shown beside the base plan.
  - Verify: PRD F6 cases plus edge cases (unknown cost, zero budget, zero duration); fixed test fixtures for shortfall = max(0, −lowest balance), including a plan that never goes negative (0) and one that dips only in the last month.
  - Core `cashflow.rs` c1–c10 red (10 failing) then green: PRD F6 (−6,000, shortfall 6,000), never negative (savings 2,000, budget 5,000 → 0), zero budget, zero duration, dip only in the last month, `CostUnknown` naming the missing lines and settled by student figures (flagged), lines that never apply not asked, travel and living once per month across overlapping steps, delay +2/+6, price rise +10% rounded up and sparing travel, stress (travel +40% and 6 months late: −10,800). App: "Can you afford it?" panel with seven fields (blank = unknown), live result with icon + text shortfall badge, "Your figures" stamp, balance chart, what-if table (your plan, 2 and 6 months late, prices +10%, stress) and a month-by-month ledger; 6 new app tests. fmt, clippy `-D warnings` (native and wasm32), `cargo test --workspace` (134 tests), `validate`, `token_lint` (0 raw values) green. First load 250.2 KB gzip. Browser at 375 px and desktop: the F6 figures give "Short by Rs 6,000", blank living and travel give "Cost unknown" with both named, travel 1,000 gives stress 10,800 and prices +10% 11,400; a typed letter marks the field invalid; no horizontal overflow, no console errors. Fees are not in the data yet: every figure is the student's. CI green on 1e2320e; deployed 2026-12-08, live version c2c5d59f, checked on https://unipath-lk.madukz.workers.dev: same results as local ("Short by Rs 6,000", prices +10% 11,400, stress 10,800, "Cost unknown" naming living and travel); only the four app assets on the network.

- [x] **9. Shortlist, compare, gap view, action plan** (M) — done 2026-12-08. Core `change.rs` (route fix: one more study mode or the next wider travel range, re-checked with the same step checks as `find_routes`; budget fix: smallest monthly figure in steps of LKR 500, "not by budget" when savings do not cover the upfront cost, unresolved when a cost is unknown): tests m1–m5 and b1–b3 red then green. App `share.rs` (URL-fragment encode/decode, tolerant of damaged links, shortlist of 3): 4 tests red then green; fix-text and saved-course tests red then green. UI: Save on every course row and route card (max 3), "Your shortlist and plan" comparison (one column at 375 px), change-finder lines on blocked routes and in the cash panel, gap note under below-cut-off courses listing areas with routes that meet every checked rule, next steps, print styles, share link, opt-in "Keep my shortlist on this device" and "Clear my data". fmt, clippy `-D warnings` (native and wasm32), `cargo test --workspace` (149 tests) green; `validate` green; `token_lint` 0 raw values; contrast 0 failures. Release first load 285.0 KB gzip. Browser check at 375 px and desktop: a share link restores every field and shows results at once; Save stops at 3; storage stays empty until the opt-in; "Clear my data" reloads `/` with storage empty (theme back to System, shortlist gone); the gap buttons switch the routes area without touching the address bar; no horizontal overflow at 375 px; only asset requests on the network. Print checked by its CSS rule only, not by a print preview. CI green on 71c5356; deployed 2026-12-08, live version 460f0b6e, checked on https://unipath-lk.madukz.workers.dev (share link restores, gap button switches area and keeps the fragment, change-finder lines on routes and in the cash panel, opt-in stores the shortlist, "Clear my data" leaves localStorage empty).
  - Files: app pages, local storage, print styles, fragment share links, `core/src/change.rs`.
  - Minimum change finder: for a blocked or short route, the smallest single change that fixes it (budget rounded up to LKR 500, one more study mode, one wider travel range), found by re-running the core checks; never grades or Z-score.
  - Verify: browser flow; "clear my data" empties storage; share link restores state; change-finder tests (budget step, mode, travel, "no single change is enough").

- [x] **10. AI explain (optional, decision gate)** (M) — decided 2026-12-08: **no AI for v1** (see `docs/decisions.md`). Nothing built; no Worker, no secret, no provider account.
  - First decide the provider (see PRD open questions) after reading its current terms. "No AI" is a valid result.
  - If built: `crates/worker`, input limits, rate limiting, ID-only structured output, secret entered by you.
  - Verify: app works with the Worker off; tests for rejected IDs and over-limit requests.

- [x] **11. Flagship polish** (M), live 2026-12-08 as version d3cf6ae1
  - README (live link, screenshots, architecture), LICENSE, data changelog page, report-an-error link, PWA offline, accessibility and performance audit, security review.
  - Verify: audit reports with measured numbers; CI green.
  - Done locally 2026-12-08, not yet pushed or deployed: CSP with build-time hash (no `unsafe-inline`), HSTS/COOP/CORP; `boot.js`, manifest, SVG icon, generated `sw.js` (275 files precached); `/changelog/` page from `data/changelog.json`; report-an-error links on the app and every static page; README rewritten (screenshots in `docs/screenshots/`, architecture diagram, privacy). LICENSE (Apache-2.0) already present.
  - Measured with `npx wrangler dev`: every header present, 0 CSP violations in the console through a full check; app and `/changelog/` load with the server stopped; a new `sw.js` replaced the old cache (`92ee41aefe00` → `f18961d7ea8a`); 286.0 KB gzip first load; at 375 px no horizontal scroll; no unlabelled controls, images without alt or unnamed buttons. fmt, clippy (native and wasm), 157 tests, validate, token_lint, contrast all pass. Security review: inline (CSP, worker scope, report link content, changelog link scheme, which is now https-only).
  - Live: CI green on 8e58b67; deployed version d3cf6ae1. On the live site every header above is served, the console shows no errors through a full check, `/changelog/` returns 200, and the worker activated with all 275 files cached (`unipath-f18961d7ea8a`, the same build hash as the local offline test).

- [x] **12. Multi-year cut-offs (F13)** (M)
  - Goal: past intakes 2016/17–2024/25 per district on every course page, honest about gaps, with no change to the checker's first load.
  - [x] 12a. Sources: official UGC URL per past PDF where the SHA-256 matches, else the pinned dataset permalink; entries in `data/sources.json`.
  - [x] 12b. Import: raw `by_year` files in `data/raw/ugc-history/`; `import-history` → `data/curated/history/cutoffs-history.json`; `validate` rebuilds it, checks hashes, districts, intake order, no zero for NQC, every intake sourced, and the dataset's 2025/26 equal to our curated file. Tools tests first.
  - [x] 12c. Spot-check: 20 cells per past intake against the PDFs, recorded in `docs/history-spot-check.md`.
  - [x] 12d. Core `history.rs`: `HistoryCell` (Minimum, NQC, Not listed) and intake labels. Tests first.
  - [x] 12e. Course pages: a "Past intakes" table (`#history`) under the 2025/26 table, with 2025/26 and the past intakes side by side, sticky district column, keyboard-focusable scroll region at 375 px, legend, intake notes (2019/20 New and Old, 2020/21 New only and after re-scrutiny, 2021/22 before re-scrutiny, 2017/18 not available), "historical, not a prediction".
  - [x] 12f. App: "Past intakes" link on result rows and compare cards to `/courses/<slug>/#history`. Credit in footer and README; changelog entry.
  - Verify: fmt, clippy (native and wasm), tests, validate, token_lint, contrast; browser at 375 px and desktop; 0 CSP violations; first load unchanged (286 KB gzip); offline cache size measured.
  - Measured: all 9 intakes' UGC URLs match the dataset's PDF SHA-256, so no fallback permalinks were needed. `validate`: 9 past intakes, 260 courses, 1963 listed course-intakes, dataset 2025/26 equal to ours in all 6500 cells. Spot-check: 180 of 180 cells match (35 of them NQC), `docs/history-spot-check.md`. fmt, clippy (native and wasm), 169 tests, validate, token_lint (0), contrast all pass. With `npx wrangler dev`: 0 console errors through a check and on course pages; same CSP, no `unsafe-inline`; at 375 px no page overflow, the table scrolls inside a focusable region (Tab, focus ring, arrow keys) with the district column pinned; "Past intakes" links are 44 px targets and land on `#history`; a course with no past listing says so instead of showing a table. First load 289.1 KB gzip (was 286.0: the link and its CSS; WASM data unchanged). Offline cache: 275 files, 8.0 MB raw / 1.5 MB gzip (was about 3.0 MB / 1.0 MB), because each course page grew from about 8 KB to 25 KB.
  - Live: CI green on be6368a; deployed version 330ecb94. Checked with the server directly: the new CSP hash (no `unsafe-inline`) and every other header, `sw.js` version `unipath-b48f5ba9f505` (the same build as the local test), `/changelog/` lists the past-intakes entry. In the browser: the Engineering (Moratuwa) `#history` table with 11 columns and 25 rows, sticky district column, NQC as a word; Sports Science (Kelaniya) says it is in no past intake; the checker (Commerce, Galle, 1.2) shows 66 "Past intakes" links, all to `/courses/<slug>/#history`, 44 px high; footer credit; 0 console errors; a fresh worker install cached all 275 files. The old-to-new worker upgrade was not cleanly observed live (a cache I deleted during the check interrupted it); it was checked locally several times in this step.
  - Dataset follow-up: the UGC also publishes 2021/22 after re-scrutiny (`cutoff_2022/COP_2021_2022-ENGLISH_AR_FINAL_A4.pdf`); the dataset uses the earlier list, so we label it "before re-scrutiny".

## After v1.1 (Steps 13–16: Design Upgrade, Private Providers, Retake & Preference Helpers)

- [x] **13. Design system upgrade, 6-panel workspace & motion** (M) — done locally 2026-12-08 (not yet pushed or deployed)
  - Goal: transform the plain Passbook layout into an editorial Passbook workspace using the approved ChatGPT Design Handoff (`tokens.css`, 38 SVG icons, 3 editorial SVG illustrations, 4 self-hosted WebP photos, CSS-only motion, sticky 6-tab navigation), while keeping all 169 tests, strict CSP, `token_lint` (0 raw values), WCAG 2.2 AA contrast, and `< 400 KB` gzip initial load intact.
  - Files: `crates/app/assets/`, `crates/app/style/{tokens,app,pages}.css`, `crates/app/index.html`, `crates/app/src/{main,artwork,workspace,results,routes,cashflow,plan}.rs`, `crates/tools/src/{pages,main}.rs`, `crates/tools/tests/site.rs`.
  - Verify: `contrast_check.py` (33 pairs × 2 themes, 0 failures), `token_lint.py` (0 raw values), `fmt`, `clippy -D warnings` (native + wasm), `cargo test --workspace`, `validate`, `trunk build --release`, `wrangler dev` browser check at 375 px and 1280 px (light & dark, 0 CSP errors, 0 horizontal overflow, single `<select>` chevron, `/photography/` and course pages verified).

- [ ] **14. Expanded private universities & institutes directory** (L)
  - Goal: add sourced programmes, entry rules, campuses, recognition notes, and published LKR fees (explicitly `Unknown` where unpublished) for SLIIT, NIBM, ICBT, IIT, NSBM, APIIT, CINEC, Horizon, plus existing OUSL, SLIATE, UoVT; add searchable/filterable provider directory UI (`state`, `public technical/vocational`, `non-state`) with `state-campus.webp` and `private-campus.webp`.
  - Verify: official `source_url` + `checked_on` on every record in `data/sources.json`, strict TDD in `core`/`tools`, zero invented fees.

- [ ] **15. Retake decision aid (PRD F9)** (M)
  - Goal: pure `crates/core/src/retake.rs` (TDD first) comparing "Start a route now" vs "Wait & retake A/L", tracking preparation months, costs, **monthly income forgone** separately (never double-counted), official UGC sitting-limit rules, and backup route reminder, wired into the `#retake` panel with `retake.svg`.
  - Verify: TDD core tests (negative/zero/positive monthly income difference, incomplete attempt history, separate cost lines), browser check at 375 px and 1280 px.

- [ ] **16. Preference order helper (PRD F10) & flagship release** (M)
  - Goal: verify official UGC handbook preference rules, build pure `crates/core/src/preferences.rs` (TDD first — Uni-Code/course ranking, aptitude deadlines, all-island vs district warnings), wire accessible ordered list (`Move up` / `Move down` + `aria-live` + focus retention + draft save/print), full security/a11y/PWA audit, and live `wrangler deploy`.

## Later ideas
IFSLS loan calculator, Sinhala and Tamil UI.

## Candidate project skills (create only after the pattern repeats twice)
- `add-data-source`: download, hash, import, validate, attribute.
- `release`: checks, build, deploy, smoke test.

## Risks & open questions
- **Timing:** no official A/L 2026 results date as of 2026-11-30; steps 1–4 must stay small.
- **Wrong data hurts students:** official-PDF cross-check, source on every fact, historical wording, error reporting.
- **Third-party dataset:** may lag or contain errors; the official PDF wins. Keep CC BY 4.0 credit.
- **Handbook extraction (step 5) is the biggest effort.** Ship partial coverage with visible "unknown".
- **Fees are often unpublished:** unknown plus student-entered figures.
- **AI terms:** Gemini free tier looks unsuitable for an audience that can include under-18s.
- **Disk space on `C:`:** all Rust, Trunk, build output and caches live on `D:`. Watch for tools that cache under `%LOCALAPPDATA%` by default.
- **GNU toolchain:** a crate with C code may need the MSYS2 `gcc`; if that fails, the fallback is adding the Windows SDK (on `C:`) and switching to MSVC.
- **WASM size:** release profile tuned in step 1; measure at step 4; trim before adding features.
- **`strip = true` and WASM:** resolved in step 4 with the `wasm-release` profile (see `docs/decisions.md`).
- **Open:** none at the moment.

## Next up
Step 12 is live (version 330ecb94). Next step: not chosen yet.
