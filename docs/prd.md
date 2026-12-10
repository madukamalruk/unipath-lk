# UniPath LK — PRD

_Status: Draft · Last updated: 2026-12-05_

## 1. Problem

After the G.C.E. A/L, a Sri Lankan student has to answer "which routes are actually open to me, with my Z-score, my district and my money?" The facts are spread across UGC PDFs and many provider sites. Existing cut-off search tools we looked at answer only the first part: they do not show costs, cash flow or multi-step alternative routes.

UniPath LK is a from-scratch Rust rebuild of a one-day hackathon prototype written in Jac. The old repositories are used for ideas and user flow only. No code or architecture is carried over.

## 2. Users

- Primary: a student with A/L results (or about to get them) choosing what to do next, usually on a phone.
- Secondary: parents, teachers and counsellors helping that student.

## 3. Goals (v1)

- G1: From stream, admission district and Z-score, show every state university course against last intake's cut-off in under a minute.
- G2: Show realistic alternative routes, including multi-step ones, when the first choice is out of reach.
- G3: Show what a route costs month by month, and where the money runs short.
- G4: Every published fact has a source link and a checked date. Unknown stays unknown.
- G5: Free to run, works fully without AI, student data stays on the device.

## 4. Non-goals

- Accounts, login, server-side database, storing student profiles.
- Predicting Z-scores or future cut-offs, or promising admission.
- Sinhala and Tamil UI (v1 is English only).
- Native mobile app.
- Applying to UGC or any provider on the student's behalf.
- Converting the old Jac code.
- A server-side planning API. All route, cost and change-finding logic runs in the browser (Rust WASM) on curated data. The online study guide (F11, step 18) only explains: it answers a typed question from our data and never receives the profile.
- Activity logs, clocks or other "agent at work" displays.
- Synthetic or sample data in the public app, including a toggle to switch it on. Unknown stays unknown.

## 5. Features & acceptance criteria

| ID | Feature | Priority | Acceptance criteria (testable) |
|----|---------|----------|--------------------------------|
| F1 | Student profile, local only | Must | Given a filled profile, when results are computed, then no network request contains Z-score, district, grades or money values. Given invalid input (for example Z-score outside −5..5), then a field-level message is shown and nothing is computed. |
| F2 | State university cut-off check | Must | Given district Colombo and Z = 2.2721, then Medicine, University of Colombo shows "at or above the 2025/26 cut-off". Given Z = 2.2700, then it shows "below by 0.0021". Given a district whose cell is NQC (Medicine Colombo, Mannar), then it shows "no cut-off published (NQC)", never "met" and never 0. Aptitude-test and all-island-merit courses are flagged. |
| F3 | Stream and subject requirements | Must | First release: results are limited to courses open to the chosen stream, with a notice that subject rules are not yet checked. Full version: each course returns pass, fail or unknown with the rule text and handbook reference. An unencoded rule returns unknown. |
| F4 | Course pages | Must | Every course–university row has a static page readable with JavaScript off, showing cut-offs by district, source link and checked date. Sitemap lists all pages. |
| F5 | Alternative routes | Must | At least 25 non-state-university programmes across SLIATE, NVQ providers, OUSL, external degrees and private institutes, each with an official source URL and checked date. A progression step appears only when a source states it. Given a goal area, then routes of up to 4 steps are listed with pass / fail / unknown per step. Every goal area offered has at least one sourced programme. |
| F5b | Profile and route precision | Must | Optional profile fields, all kept in the browser: O/L Mathematics and English grades; accepted study modes (full-time, part-time, distance, blended); how far the student will go (home district only, home province, anywhere with daily travel, will relocate). Only sourced facts are checked: an O/L condition is encoded per programme only where its source states it ("ordinary pass" = S or better, "credit pass" = C or better), study modes only where the source states the mode, and locations only where the source lists them. Given O/L Maths S and English W for a SLIATE HND whose guideline asks for ordinary passes in both, then that step fails on the O/L rule. Given no O/L grades, then that step is unknown and the page shows one prompt ("Add your O/L Mathematics and English grades to check N routes") that moves focus to the field. Each missing field gets at most one prompt, with the number of routes it would settle. A study mode or travel mismatch is shown as its own reason ("Not offered as distance"), never folded into the entry rule. A programme with no stated mode or location is unknown for that check. |
| F6 | Cost and cash flow | Must | Given savings 24,000, monthly budget 5,000, upfront 30,000 and monthly cost 4,000 for 6 months, then the lowest balance is −6,000 and the gap is 6,000 at the start. Shortfall = max(0, −lowest balance), so a plan that never goes below zero has shortfall 0. Given an unknown cost, then the route is marked "cost unknown" and no total is shown as complete. The student can enter their own figure, labelled as theirs. Travel is its own cost line, separate from course fees and living costs, and is counted once per month even when a route has several steps in the same month. A "stress" preset applies travel +40% and a 6-month delay together, and shows the new shortfall next to the base one. |
| F7 | Shortlist, compare, action plan | Should | Up to 3 routes side by side; a printable plan; a share link that keeps state in the URL fragment only. A minimum change finder lists, for a blocked or short-of-money route, the smallest single change that would unblock it, from: a higher monthly budget (rounded up to LKR 500), an extra study mode, or a wider travel range. It never suggests changing grades or Z-score, and says when no single change is enough. |
| F8 | Gap view | Should | For courses below cut-off, shows the difference and lists other routes open with the current profile. |
| F9 | Retake decision aid | Could | Shows time, cost and sitting-limit facts with sources. Never predicts a grade. Monthly income forgone while preparing is an optional student-entered figure, shown as its own line and never mixed into course costs. |
| F10 | Preference order helper | Could | Only after the handbook's preference rules are verified. |
| F11 | Study guide (Panel 07) | Could | Reopened 2026-12-10 (see `docs/decisions.md`). **Offline (deterministic):** ready questions answered from `core` rules and the curated data, the same every time, each answer with its source. **Online (agentic):** `POST /api/guide` on our Worker, Cloudflare Workers AI. The request carries only the typed question (≤ 500 characters) and optional public course slugs / programme ids the student picked; unknown fields are rejected. The Worker retrieves our records, asks the model to explain and cite only their IDs, then drops every ID or link not in our data and always adds "Historical 2025/26 facts — not a prediction. Verify official sources." No answer or question is stored. If the model is unavailable the endpoint returns 503 and the app falls back to offline answers. The app passes all Must criteria with the guide off. |
| F12 | Offline (PWA) | Could | After one visit, the checker works with the network off. |
| F13 | Multi-year cut-offs | Should | Each course page shows past intakes (2016/17, 2018/19, 2019/20 New and Old, 2020/21 New, 2021/22–2024/25) beside 2025/26, per district, with no change to the checker's first load. A course is matched to a past intake only by the exact UGC course name and university; otherwise the cell reads "Not listed", never 0, NQC or a guess. NQC stays "NQC". The page names each intake as the UGC printed it (syllabus, before or after re-scrutiny), says 2017/18 and 2020/21 Old are not available, and says the figures are historical, not a prediction. Past years are labelled "extracted from the official UGC PDF, spot-checked" with 20 cells per year checked by hand. Results and compare cards link to the course page's history. |

## 6. User flows

1. Main: landing → enter stream, district, Z-score → results grouped as at/above, below, unknown → open a course → "other ways to this goal" → routes → add budget → cash flow → shortlist → print or share.
2. Search visitor: course page from a search engine → "check my Z-score" → results.

## 7. Constraints

- Platform: web, mobile-first (375 px wide), light and dark.
- Deadline: no fixed date. Wanted soon: A/L 2026 results are not yet released and are targeted before the end of 2026, so the first release (F1, F2, stream filter) comes first.
- Budget: zero. Cloudflare free plan, `*.workers.dev` address.
- Stack: Rust end to end (Leptos in the browser).
- Performance targets (to be measured, not assumed): first load at most 450 KB (460,800 B) gzip including data (raised from 400 KB on 2026-12-10, see decisions); results update without a network call.
- Accessibility: WCAG 2.2 AA.

## 8. Data, auth & security

- Data stored: only in the student's browser, and only if they choose to save. A "clear my data" control.
- Auth: none.
- Privacy: no cookies for tracking, no third-party analytics scripts in v1.
- Accuracy: cut-offs are shown as historical (2025/26 intake, A/L 2025), with a link to the official PDF and a way to report an error.
- Secrets: none in v1. Any later key is a Cloudflare secret entered by the owner, never in the repo.

## 9. Integrations

- Build time only: UGC cut-off PDF and handbook; community dataset by Hirantha Sandaruwan Lakshan (CC BY 4.0, credit, licence link and note of changes required); past intakes from the Sri Lanka UGC cut-offs dataset (madukamalruk/sri-lanka-ugc-cutoffs-dataset, MIT code, values from UGC PDFs, pinned commit); provider web pages.
- Hosting: Cloudflare Workers static assets.
- Runtime: none in v1.

## 10. Success metrics

- All published cut-off cells match the official UGC PDF, with any difference listed and explained.
- All Must acceptance criteria pass as automated tests or a recorded browser check.
- Live public URL, green CI, README with screenshots.
- Five real students or recent school leavers complete the main flow without help.

## 11. Open questions

- [x] AI: decided 2026-12-08, no AI for v1. Reopened 2026-12-10 by the owner: Cloudflare Workers AI for the online study guide (F11). Terms read 2026-12-10: the Workers AI service-specific terms (updated 2026-09-28) and the Workers AI data-usage page set no age limit, do not train on customer content, and keep no data for plain inference; model terms apply (Llama 3.3 licence and acceptable use policy: no minimum user age; "Built with Llama" is shown in the guide). Gemini stays out (18+ terms).
- [x] unipath.lk: not owned, no domain purchase planned. Use `*.workers.dev`. (2026-12-05)
- [x] Repository: `unipath-lk`, public at first release. (2026-12-05)
- [x] Code licence: Apache-2.0. (2026-12-05)
- [x] `unipathlk-v1`: the owner archives it on GitHub when ready; do not change it. (2026-12-05)
