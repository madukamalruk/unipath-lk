---
version: 1
slug: "docs-design-mockups-checker-html"
primary_target: "docs/design/mockups/checker.html"
related_targets: ["docs/design/mockups/course.html","docs/design/mockups/routes.html","docs/design/mockups/cashflow.html","crates/app/style/tokens.css"]
---

## Scope
Design system (tokens.css) and Operate-mode mockups for the UniPath LK web app: checker + grouped results, course page, alternative routes + compare, cost & cash flow. Phone first (375 px) and desktop. Light and dark.

## Direction contract
THESIS: The app keeps an honest passbook of a student's options: every fact is an entry with its source and date stamped on it. Refuses the ed-tech card grid with coloured pills and the grey government table.
OWN-WORLD: Bottle-green cover band as the shell, pale cool security-tint ground, leaves of near-white surface, ink never pure black, 1px hairline rules instead of boxes and shadows, tabular printed figures, and one violet rubber-stamp ink reserved for source/date stamps. Banking kept subtle: no currency glyph decoration, no bank chrome.
STORY: The student enters stream, district and Z-score, reads which courses met last intake's minimum and by how much, understands NQC and aptitude conditions in plain words, sees the source stamp, then follows other routes and a month-by-month cash-flow ledger.
FIRST VIEWPORT: Phone: green band with wordmark and nav; checker form (stream, district, Z-score, one primary button); below it the results summary line and the violet source stamp, then the first ledger group. Desktop: form pinned left, ledger results right.
FORM: Passbook, position 3 of own grounded list (1 Result sheet, 2 Railway line board, 3 Passbook, 4 Exercise book, 5 UGC handbook, 6 Bus route board, 7 Dumbara weave). seed:b92fb4919ae2953f. Raises: one next decision per row on phones (wayfinding); few type sizes, rank by weight and case (timetable); ink never pure black, hairlines carry structure (design annual). Signature move: the violet date stamp on facts and the running-balance ledger in cash flow.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
