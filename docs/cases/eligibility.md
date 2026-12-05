# Behaviour cases — cut-off eligibility (plan step 2, PRD F1/F2)

_Status: **approved 2026-12-05** (G8 added during step 2) · 2026-12-05_

Cut-off figures below are from the community dataset (UGC 2025/2026, A/L 2025 after re-scrutiny). They are confirmed against the official UGC PDF during step 2. Core tests build their own small fixtures in code, so they do not read data files.

## Design rules these cases fix

- Z-scores are stored as whole ten-thousandths (`i32`, so `2.2721` is `22721`). No floating-point comparisons, so every gap is exact.
- A cut-off cell is either a number or `Nqc` (no qualified candidates). `Nqc` is never converted to a number.
- Results say "meets last year's minimum", never "eligible" or "admitted". A cut-off is historical, not a guarantee.
- A course that needs an aptitude test can never come back as a plain "meets".

## A. Z-score input (`ZScore::parse`)

| ID | Input | Expected |
|----|-------|----------|
| A1 | `"2.2721"` | `Ok`, 22721 |
| A2 | `" 2.2721 "` | `Ok`, 22721 (surrounding spaces trimmed) |
| A3 | `"5"`, `"5.0000"`, `"-5"` | `Ok` (limits are inclusive) |
| A4 | `"5.0001"`, `"-5.0001"`, `"12"` | `Err(OutOfRange)` |
| A5 | `"2.27215"` | `Err(TooManyDecimals)`: the UGC publishes 4 decimal places |
| A6 | `"1.5"`, `"-.5"`, `"0.50"` | `Ok`: 15000, −5000, 5000 |
| A7 | `""`, `"abc"`, `"NaN"`, `"inf"`, `"1e2"`, `"2,27"`, `"--1"`, `"1.2.3"` | `Err(NotANumber)` |
| A8 | `"-0"`, `"-0.0000"` | `Ok`, 0 (no negative zero) |
| A9 | Formatting `22721`, `21`, `-1033`, `0` | `"2.2721"`, `"0.0021"`, `"-0.1033"`, `"0.0000"` |

## B. District (`District`)

| ID | Input | Expected |
|----|-------|----------|
| B1 | Each of the 25 UGC district names (`Colombo` … `Ratnapura`, including `Nuwara Eliya`) | `Ok`; exactly 25 values |
| B2 | `"Colombo 7"`, `""`, `"colombo"` | `Err(UnknownDistrict)`. The UI uses a fixed list, so no fuzzy matching in core |

## C. One course, one district (`check(course, district, z)`)

Medicine, University of Colombo: Colombo cut-off 2.2721, Mannar NQC.

| ID | District, Z | Expected |
|----|-------------|----------|
| C1 | Colombo, 2.2721 | `MeetsLastCutoff { margin: 0 }`: a tie counts as meeting |
| C2 | Colombo, 2.2722 | `MeetsLastCutoff { margin: 1 }` (0.0001) |
| C3 | Colombo, 2.2700 | `BelowLastCutoff { gap: 21 }` (0.0021, exact) |
| C4 | Colombo, 3.0000 | `MeetsLastCutoff { margin: 7279 }` |
| C5 | Mannar, 5.0000 | `NoCutoffPublished` (NQC): never "meets", never compared as 0 |
| C6 | Mannar, −5.0000 | `NoCutoffPublished`, not "below" |

Negative cut-off. Landscape Architecture, University of Moratuwa: Colombo −0.1033, Puttalam NQC. This course also needs an aptitude test (see E).

| ID | District, Z | Expected |
|----|-------------|----------|
| C7 | Colombo, −0.1033 | meets, margin 0 |
| C8 | Colombo, −0.2000 | below, gap 967 (0.0967) |
| C9 | Puttalam, 0.5000 | `NoCutoffPublished` |

Zero is a real number, not NQC (synthetic fixture: the real data has no cell equal to 0).

| ID | Cell, Z | Expected |
|----|---------|----------|
| C10 | cut-off 0.0000, Z 0.0000 | meets, margin 0 |
| C11 | cut-off 0.0000, Z −0.0001 | below, gap 1 |
| C12 | NQC, Z 0.0000 | `NoCutoffPublished` |

## D. All-island merit (100% all-island merit, no district quota)

| ID | Case | Expected |
|----|------|----------|
| D1 | Arts, University of Colombo (1.6989 in every district), from Mannar, Z 1.6989 | meets, margin 0, `basis: AllIslandMerit` |
| D2 | Same course, from Colombo, Z 1.6988 | below, gap 1, `basis: AllIslandMerit` |
| D3 | A district-quota course (Medicine, UoC) | `basis: DistrictMinimum` |
| D4 | Building a course flagged all-island merit whose district values differ | `Err(InconsistentAllIslandCutoff)`: rejected when data loads, never shown |

UI text for `AllIslandMerit`: "Selected on all-island merit: your district does not change this cut-off."

## E. Aptitude test

| ID | Case | Expected |
|----|------|----------|
| E1 | Architecture, University of Moratuwa, Colombo 0.9680, Z 1.0000 | `MeetsLastCutoff { margin: 320 }` with `aptitude_test_required: true`; overall label `ConditionalOnAptitudeTest` |
| E2 | Same, Z 0.9000 | below, gap 680, aptitude flag still `true` |
| E3 | Same course, Mannar (NQC) | `NoCutoffPublished`, aptitude flag `true` |
| E4 | Mass Media, Sri Palee Campus (both flags, 1.1653 everywhere), Z 1.2000 | meets, margin 347, `AllIslandMerit` plus `ConditionalOnAptitudeTest` |
| E5 | Any result where the course has no aptitude test | `aptitude_test_required: false` |

UI text: "You also need to pass the course's aptitude or practical test. The Z-score minimum only counts candidates who passed it."

## F. Whole list (`check_all(profile)`)

| ID | Case | Expected |
|----|------|----------|
| F1 | Profile against the full 2025/26 table (260 rows) | exactly 260 results, one per course and university, in data order; meets + below + no-cutoff = 260 |
| F2 | Same input twice | identical output (no clock, no randomness) |
| F3 | Subject rules | moved out of `check` in step 5: `requirements::evaluate` (core tests q1–q9) and case G10 |

## G. Data validation (`unipath-tools validate`)

| ID | Case | Expected |
|----|------|----------|
| G1 | Curated cut-off file | 260 rows × 25 districts = 6,500 cells; 1,026 NQC; the same counts as the official PDF |
| G2 | Duplicate course + university | fail |
| G3 | A value outside −5..5, more than 4 decimals, or an unknown district name | fail |
| G4 | All-island-merit row with differing values | fail (same rule as D4) |
| G5 | `data/sources.json` entry missing `url`, `checked_on`, `sha256` or `licence` | fail |
| G6 | A file in `data/raw/` whose SHA-256 differs from `sources.json` | fail |
| G7 | Cross-check against the PDF | every cell equal; any difference listed by course, university and district, and the step is not done until the list is empty or each difference is explained |
| G8 | Dataset differs from the PDF | fixed in `data/corrections/` (course, university, field, `from`, `to`, PDF evidence), never in `data/raw/`; a correction whose `from` no longer matches, that changes nothing, lacks evidence or names an unknown course fails the import and nothing is applied; `validate` fails if the curated file is not exactly raw + corrections |
| G9 | `data/curated/course-streams.json` (which A/L streams may apply, from handbook sections 2.1 and 2.2) | every course name in the cut-offs has one entry with at least one known stream id and a handbook page, and no entry names a course outside the cut-offs; `source_url` set, `checked_on` is YYYY-MM-DD, each `source_ids` entry is in `sources.json` with the same URL; 125 courses today. Spot checks: Engineering → Physical Science; ICT → Engineering Technology, Biosystems Technology; Management Studies (TV) - B → all six; Physiotherapy → Biological and Physical Science |
| G10 | `data/curated/requirements/requirements-2025-2026.json` (A/L subject rules, handbook section 2.2) | one record per stream-map course, no record for a course outside it; every record has a section and at least one printed page; a rule is either combinations of three slots (grade + subject or list, or "any") or `unencoded` with a summary, never both; unknown subjects, lists, templates and grades fail. 125 courses: 99 encoded, 26 unknown. Hand-checked sample: Medicine 2C+1S in Bio/Chem/Phys (p. 50); Pharmacy fails with Chemistry at S (p. 58); Engineering needs Physics and Combined Maths; Commerce: the three core subjects or two plus a listed third (p. 43); ET and ICT (pp. 77, 81); Arts unknown; Peace & Conflict any three; TESL needs English |
| G11 | Static course pages (`unipath-tools pages DIR`) | one page per cut-off row at `/courses/<course-university slug>/` (260) plus `/courses/` (index); unique paths, two rows with one path fail; each page has all 25 districts, NQC shown as "No cut-off published" with the three UGC reasons, streams, the subject rule with handbook page link, source link, PDF date and checked date, CC BY credit; no app script, readable with JavaScript off; text escaped; `sitemap.xml` lists home, index and 260 pages with `lastmod`; Engineering, Moratuwa: Kurunegala 2.0573, Mannar NQC |
| G12 | `data/curated/programmes/programmes-2026.json` (programmes outside the UGC intake and stated progressions) | every programme and progression has `source_id`, an https `source_url` equal to its `sources.json` entry, and `checked_on` as YYYY-MM-DD, or validation fails; a programme has exactly one of an A/L `entry` (streams, up to three subject slots, three grades from S up) or `entry_unencoded`; unknown streams, grades, subjects, areas, provider kinds, duplicate ids and links, self-links and links to unknown programmes fail. Today: 34 programmes, all 5 provider kinds, 7 progressions. Hand-checked: arts student → SLIATE HNDIT met (guideline p. 9), HNDIT → UoM BIT shown as a stated next step, UoVT software unknown (NVQ entry), SLIATE civil engineering not met (Physical Science only, p. 15) but met for CM/Phys/Chem, OUSL ACS → BSc route present and direct OUSL BSc not met. Step 7b: O/L Mathematics/English grades only from F rejected and from S up accepted, study modes and districts must be known values, districts need `districts_page`, every area needs a programme. Today: 20 programmes with an O/L condition, 30 with modes, 15 with districts. Hand-checked: HNDIT taught in 16 districts incl. Hambantota (p. 4), civil HND in Colombo, Galle and Jaffna; arts student HNDIT unknown without O/L, not met with O/L Mathematics W, met with S; Mannar with "only my district": HNDIT met, Commerce HNDA not met, met with "my province" |
