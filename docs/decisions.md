# Decisions

| Date | Decision | Why | Alternatives |
|------|----------|-----|--------------|
| 2026-12-05 | Rebuild from scratch in Rust; old Jac repos are reference for ideas only | Prototype was built in one day; owner's request | Port code with `rust-anything` (does not support Jac) |
| 2026-12-05 | Frontend in Leptos | Owner chose full Rust | Dioxus, a JavaScript frontend |
| 2026-12-05 | v1 = Z-score eligibility plus alternative routes with cost and cash flow | Owner's choice; the gap in tools we looked at | Cut-off search only |
| 2026-12-05 | Engine runs in the browser (WASM), static course pages, no database; small Worker only if AI is added | Free hosting limits, privacy, speed; owner's choice | Leptos SSR on Workers with D1; Axum server |
| 2026-12-05 | English UI | Owner's choice | Sinhala and Tamil (later) |
| 2026-12-05 | Free Cloudflare hosting; app must be useful without AI | Owner's budget | Paid hosting |
| 2026-12-05 | Plan approved, with three changes: toolchain on `D:`, size-optimised release profile, Step 3 delivers `tokens.css` | Owner's review | — |
| 2026-12-05 | Toolchain, caches and build output on `D:\rust\…` | `C:` has little free space | Default locations under the user profile on `C:` |
| 2026-12-05 | Rust host toolchain `x86_64-pc-windows-gnu` | Build Tools 2026 has the MSVC linker but no Windows SDK libraries; the SDK would install on `C:` | MSVC host plus Windows SDK |
| 2026-12-05 | Force self-contained MinGW linking and use 64-bit `dlltool`/`as` (copied from `D:\msys64\ucrt64`) in `D:\rust\tools\binutils` | `windows-sys` needs `dlltool`; the 32-bit one in `C:\MinGW\bin` on PATH fails, and the toolchain does not bundle `as` | Remove `C:\MinGW\bin` from PATH (may break the owner's other tools); MSVC + Windows SDK on `C:` |
| 2026-12-05 | Trunk and wasm-bindgen CLI from prebuilt release binaries | Smaller and faster than compiling with `cargo install` | `cargo install` |
| 2026-12-05 | Code licence Apache-2.0 | Owner's choice; includes a patent grant | MIT |
| 2026-12-05 | `unipathlk-v1` will be archived by the owner later; leave it untouched | Owner's choice | Make private |
| 2026-12-05 | Repository `unipath-lk`, public at first release; `*.workers.dev`, no custom domain | Owner's answer | unipath.lk (not owned) |
| 2026-12-05 | The UGC PDF stays out of git (`data/raw/*.pdf` ignored); its URL, size and SHA-256 are in `data/sources.json` | Official document with no stated licence to redistribute | Commit the PDF |
| 2026-12-05 | Dataset errors are fixed through `data/corrections/cutoffs-2025-2026.json` with PDF evidence; `data/raw/` stays byte-identical to the download | The PDF cross-check found 4 courses (Sports Science, Kelaniya; Music at USJ, UVPA and SVIAS) whose `#` aptitude-test mark is missing in the dataset; corrections stay reviewable and fail loudly if the upstream fixes them | Edit the raw file; hand-edit the curated file |
| 2026-12-05 | Process note: the `crates/tools` tests for G1–G6 were written after the code, against the plan's test-first rule. G8 was done red then green. | Honest record | — |
| 2026-12-05 | Visual direction "Passbook": bottle-green cover band, pale security-tint ground, violet stamp reserved for source and checked-date marks; status always icon + words | Owner picked it from three directions; calm and trustworthy without looking like a bank app | Two other directions on the decision page |
| 2026-12-05 | System font stack and a monospace figures stack (tabular), no web fonts | Keeps the checker inside the 400 KB first-load budget | Self-hosted web font |
| 2026-12-05 | Dark theme values written twice in `tokens.css` (system preference block and `data-theme="dark"` block) instead of `light-dark()` | Works on older phone browsers; `contrast_check.py` fails if the two blocks differ | `light-dark()` |
| 2026-12-05 | Design mockups live in `docs/design/mockups/` as static HTML on the real `tokens.css`; checked by `scripts/contrast_check.py` and `scripts/token_lint.py` | Reviewable without app code; the same tokens ship in step 4 | Figma or images |
| 2026-12-05 | Stream eligibility per course comes from the UGC Student Handbook 2025/26 sections 2.1 and 2.2 (`data/curated/course-streams.json`, built by `scripts/build_course_streams.py`, page numbers per course); A/L subject requirements are not checked and the app says so | Lets the checker filter by stream now; full subject rules are step 5 | Wait for step 5; show every course to every stream |
| 2026-12-05 | A course missing from the stream map appears only under "All courses", never as open to a stream | Unknown is not the same as open to everyone | Treat missing as open to all |
| 2026-12-05 | WASM built with a `wasm-release` Cargo profile (`strip = false`) and `data-wasm-opt="z"`; native release keeps `strip = true` | Full strip removes the `target_features` section wasm-bindgen reads; wasm-opt drops names and debug info itself. 56.7 KB → 50.8 KB on the empty app | `strip = "debuginfo"` for everything |
| 2026-12-05 | Curated JSON embedded in the WASM with `include_str!` and parsed with serde (already a Leptos dependency) | One download, works offline, no data request that could carry inputs; about 18 KB gzip | Fetch the JSON at runtime |
| 2026-12-05 | Theme choice kept in `localStorage` (`unipath-theme`), applied by a small inline script before first paint | No dark-mode flash; only the theme is stored, never profile data | Keep theme in memory only |
| 2026-12-05 | Security headers through a `_headers` file in the static assets; no Content-Security-Policy yet | Trunk's inline loader and the theme script need hashes; CSP is part of the step 11 security review | Write a CSP now |
