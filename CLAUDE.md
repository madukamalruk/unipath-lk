# UniPath LK

Post-A/L route finder for Sri Lankan students: Z-score cut-offs, alternative routes, cost and cash flow. A from-scratch Rust rebuild of a Jac hackathon prototype.
Requirements: `docs/prd.md`. Plan and progress: `docs/plan.md`. Decisions: `docs/decisions.md`. Sinhala overview: `docs/overview.md`.

## Working with the owner
- Chat in natural spoken Sinhala with English technical terms. Code, UI strings, commits and repo docs are English.
- The owner wants speed: ship working slices, keep explanations short.

## Machine (Windows)
- `C:` is short on space. Toolchains, caches and build output go on `D:`: `RUSTUP_HOME=D:\rust\rustup`, `CARGO_HOME=D:\rust\cargo`, `CARGO_TARGET_DIR=D:\rust\target`, extra binaries in `D:\rust\tools\bin`. Never install to `C:` or let a tool cache there without asking.
- `C:\MinGW\bin` (old 32-bit MinGW) is on PATH. Rust uses its bundled 64-bit linker (`-C link-self-contained=yes` in `D:\rust\cargo\config.toml`) and 64-bit `dlltool` + `as` from `D:\rust\tools\binutils`, which must stay ahead of `C:\MinGW\bin` on PATH. A new shell picks up the user PATH; an old one may not.
- Give exact download sizes and ask before any install.

## Stack
- Language: Rust stable (pinned in `rust-toolchain.toml`), host `x86_64-pc-windows-gnu`, targets native and `wasm32-unknown-unknown`
- Release profile is size-first (`opt-level = "z"`, LTO, one codegen unit, strip). Budget: checker first load ≤ 400 KB compressed.
- UI: Leptos 0.8 (CSR), leptos_router 0.8, built with Trunk 0.22
- Data: versioned JSON in the repo; no database
- Testing: `cargo test`; browser checks for UI flows
- Hosting: Cloudflare Workers static assets, deployed with Wrangler
- Worker: plain JS module in `worker/` (study guide `POST /api/guide`, Workers AI binding `AI`); static assets stay asset-first. Tests: `node --test worker/`. No npm dependencies.
- Check Context7 before writing library code or config.

## Commands (valid once plan step 1 is done)
- Dev: `trunk serve` in `crates/app`
- Test (all): `cargo test --workspace` and `node --test worker/`
- Test (single): `cargo test -p unipath-core <name>`
- Lint / format: `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`
- Build: `trunk build --release --offline` in `crates/app` (`--offline` stops Trunk downloading tools to `C:`), then `cargo run -p unipath-tools -- pages crates/app/dist` from the root (course pages, sitemap; Trunk empties `dist`)
- Data check: `cargo run -p unipath-tools -- validate`
- Design checks: `python -I scripts/contrast_check.py crates/app/style/tokens.css docs/design/contrast.md` and `python -I scripts/token_lint.py crates/app/style/app.css crates/app/style/pages.css crates/app/index.html`
- Deploy: `npx wrangler deploy` (ask first, every time)

## Layout
```
crates/core/    # pure rules: eligibility, routes, cash flow
crates/app/     # Leptos UI; style/tokens.css holds all design tokens
crates/tools/   # data import, validation, static course pages
worker/         # /api/guide Worker (JS): retrieve, Workers AI, validate
data/raw/       # official source files as downloaded, never edited
data/curated/   # reviewed JSON the app ships
docs/           # prd.md, plan.md, decisions.md, overview.md
```

## Code style
- Formatting by `rustfmt`; no hand formatting.
- Errors: typed errors in `core`; no `unwrap`/`expect` outside tests and build tools.
- Comments explain why, not what.

## Architecture rules
- `core` has no I/O, no clock, no UI types. Inputs in, results out.
- Unknown is its own value. Never turn a missing cost, cut-off or rule into zero, pass or fail.
- Every curated record carries `source_url` and `checked_on`. Validation fails without them.
- Student profile data never leaves the browser. Share links use the URL fragment. `/api/guide` takes only the typed question and picked public IDs.
- Cut-offs are historical facts, never predictions or guarantees. UI text must say which intake.
- Status is shown with icon and text, not colour alone.
- Styles use the custom properties in `tokens.css`; no raw colour, size or duration values elsewhere.
- Credit the cut-off dataset (CC BY 4.0) in the app and README.

## Always
- Work from `docs/plan.md`, one step at a time; tick a box only after its verification passes and output was shown.
- Write the failing test first for `core` and `tools`.
- Run format, clippy and tests before calling a step done.

## Never
- Commit secrets. `.env*` is gitignored (keep `.env.example`), as is `.claude/settings.local.json`.
- Copy code or structure from the old Jac repositories.
- Publish unverified data as verified, or invent fees, deadlines or requirements.
- Add a dependency without saying why.
- Change scope or stack silently: update the docs first and ask.
- Push, deploy, create accounts or repositories, or install tools without the owner's yes.
