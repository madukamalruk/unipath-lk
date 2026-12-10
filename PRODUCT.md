# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
Primary: a Sri Lankan student who has just received (or is about to receive) G.C.E. A/L results, usually alone on a phone, often anxious, trying to work out which routes are actually open with their Z-score, district and money. Secondary: parents, teachers and counsellors helping that student.

## Product Purpose
From stream, admission district and Z-score, show every state university course against last intake's cut-off, then realistic alternative routes (including multi-step ones) and what each route costs month by month. Success: a student understands their options in minutes, trusts every number because it carries a source and a date, and leaves calmer than they arrived.

## Positioning
Honest, sourced answers: every cut-off cell is cross-checked against the official UGC PDF; cut-offs are shown as historical facts for a named intake, never predictions; unknown stays unknown instead of becoming zero, pass or fail. It also goes past cut-offs to alternative routes and cash flow, which existing cut-off search tools do not.

## Operating Context
Used on a phone on mobile data, often right after results day, sometimes together with a parent. Students compare with the official UGC cut-off PDF and handbook. Course pages are reached from search engines.

## Capabilities and Constraints
- Runs fully in the browser (Rust/WASM, Leptos); no accounts; profile data never leaves the device; share links use the URL fragment.
- Study guide (Panel 07): offline answers are deterministic, built from `core` rules and the curated data. Online, only the typed question and any course or programme IDs the student picks go to `POST /api/guide`; never the Z-score, grades, district, money figures or a name.
- English UI in v1. First-load budget 400 KB compressed including data.
- Status labels: meets last intake's minimum, below by an exact gap, conditional on an aptitude test, no cut-off published (NQC). NQC can mean: district quota filled; places taken by higher Z-scores from other districts; no candidate met the minimum requirements. Some courses are not taught in all three languages.
- A/L subject rules come from the UGC handbook 2025/26: meets, does not meet, or unknown (rule not encoded, or subjects not entered). Unknown never hides a course. O/L, language and test conditions are shown, never checked.

## Brand Commitments
Name: UniPath LK. Mark: the v1 "U-path" tile, redrawn as a 552-byte SVG (`crates/app/assets/mark.svg`). Brand teal `#0f766e` (`--color-brand`) for wordmark, section numbers and KPI rules. No v1 code or layout is reused.

## Evidence on Hand
Official UGC cut-off PDF for 2025/2026 (A/L 2025), community dataset by Hirantha Sandaruwan Lakshan (CC BY 4.0, credit required), curated table in `data/curated/`. No testimonials, user counts or partner logos exist: never fabricate them. Alternative-route programmes and costs are not collected yet; mockups must label such figures as sample data.

## Product Principles
- Historical facts, never promises: every cut-off names its intake.
- Unknown is shown as unknown, with the reason when the source gives one.
- Calm over hype: no gamification, celebration or ad-like gloss; lower stress, never raise it.
- Every fact is one tap from its source and checked date.
- Light on the phone: fast on mobile data, readable in sunlight and at night.

## Accessibility & Inclusion
WCAG 2.2 AA. Status always shown with icon and text, never colour alone. Respect reduced motion. Readers may have English as a second language: plain words, short sentences.
