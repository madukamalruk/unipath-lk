# UniPath LK

Find the post-A/L routes that fit a Sri Lankan student's Z-score, district and budget: state university cut-offs, alternative routes, and month-by-month cost.

Status: early development. See [docs/plan.md](docs/plan.md).

## Stack
Rust, Leptos (runs in the browser as WebAssembly), Trunk, Cloudflare Workers static assets.

## Develop
```sh
cargo test --workspace
cd crates/app && trunk serve
```

## Data
Cut-off figures will come from the University Grants Commission's official 2025/2026 publication, cross-checked with the
[Sri Lanka university cut-off marks dataset](https://github.com/HiranthaSandaruwan/sri-lanka-university-cutoff-marks)
by Hirantha Sandaruwan Lakshan (CC BY 4.0). Cut-offs are historical and do not predict future admission.
