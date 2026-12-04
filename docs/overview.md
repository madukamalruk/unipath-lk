# UniPath LK — සම්පූර්ණ Overview

_2026-12-05 · Planning stage. තාම code එකක් ලියලා නෑ._
Requirements: [prd.md](prd.md) · Plan: [plan.md](plan.md) · Decisions: [decisions.md](decisions.md)

## 1. එක වාක්‍යයෙන්

A/L කරපු ළමයෙක්ට **"මගේ Z-score එකට, district එකට, සල්ලි තත්ත්වයට අනුව ඇත්තටම තියෙන පාරවල් මොනවද?"** කියන ප්‍රශ්නයට, මූලාශ්‍රයක් පෙන්නන real data වලින් උත්තර දෙන app එකක්.

## 2. පරණ app එක (Jac version) කරන්නේ මොකක්ද

පරණ repos තුන බැලුවා: `unipathlk-v1`, `unipathlk-v2`, `AI-Hackathon-2026-V1`. "Jack language" කියන්නේ **Jac** (Jaseci Labs, University of Michigan).

```mermaid
flowchart LR
  A[Student profile<br/>A/L, Z-score, budget, goal] --> B[Rule check<br/>pass / fail / unknown]
  B --> C[Route search<br/>programme graph, max 4 steps]
  C --> D[Cash-flow<br/>savings + monthly budget]
  D --> E[Ranked routes<br/>+ evidence status]
  E --> F[Stress test<br/>travel +40%, 6 month delay]
  E --> G[Gemini guide<br/>topic සහ IDs විතරක් තෝරනවා]
```

ඒ වගේම A/L ආයෙ ලියනවද කියලා තීරණය කරන්න උදව් වෙන **retake planner** එකකුත් තිබුණා.

### තියාගන්න වටින ideas

- **"නොදන්නවා" කියන එක අවංකව පෙන්වීම**: cost එකක් නොදන්නවා නම් 0 කියලා ගන්නේ නෑ.
- හැම fact එකකටම **source link එකක් සහ check කරපු date එකක්**.
- එක course එකක් නෙවෙයි, **steps කිහිපයක පාරවල්** (diploma → degree).
- Monthly **cash-flow** එක: මුළු ගාණ විතරක් නෙවෙයි, කවද්ද සල්ලි මදි වෙන්නේ.
- AI එකට facts හදන්න දෙන්නේ නෑ; AI නැතත් app එක වැඩ.

### දුර්වලකම් (අලුත් version එකේ හදන්න ඕන)

| ප්‍රශ්නය | පරණ තත්ත්වය | අලුත් plan එක |
|---|---|---|
| Data පොඩියි | programmes 37, providers 7 | UGC 2025/26 cut-offs: course+university rows 260 |
| Z-score eligibility නෑ තරම් | ප්‍රධාන ප්‍රශ්නයට උත්තර නෑ | v1 එකේ මුල්ම feature එක |
| Costs | හැම cost එකක්ම `null` | verified costs + student ට තමන්ගේ ගාණ දාන්න පුළුවන් |
| Progression links | ඇත්ත එක link එකයි | official sources වලින් routes curate කරනවා |
| Evidence | claims 309 න් verified 92 යි | verified නැති දේ publish කරන්නේ නෑ, නැත්නම් පැහැදිලිව label කරනවා |
| UI | එක page එකක් | design system එකක්, mobile-first, course pages |
| Deploy | demo මට්ටම | Cloudflare එකේ live, CI එක්ක |

## 3. `rust-anything` skill එක ගැන

මේ project එකට **converter එකක් විදිහට පාවිච්චි කරන්න බෑ**: එයා port කරන languages list එකේ Jac නෑ. ඔයත් කිව්වේ code-by-code copy නොකර මුල ඉඳන් හදන්න කියලා, ඒක හරි තීරණය.

එකම එක idea එකක් ණයට ගන්නවා: **code ලියන්න කලින් "මේ input එකට මේ output එක" කියන behaviour cases ලියලා approve කරගන්න එක.** ඒවා අපේ tests වෙනවා.

## 4. Real data තත්ත්වය

| Data | Source | තත්ත්වය |
|---|---|---|
| 2025/26 minimum Z-scores (260 rows × districts 25) | [Community dataset](https://github.com/HiranthaSandaruwan/sri-lanka-university-cutoff-marks) (CC BY 4.0) + [official UGC PDF](https://www.ugc.ac.lk/downloads/admissions/cutoff_2026/COP_2025_2026-ENGLISH_Final.pdf) | Dataset එක තියෙනවා. **Publish කරන්න කලින් PDF එකට එරෙහිව cell එකින් එක cross-check කරනවා** |
| Subject requirements | [UGC Handbook 2025/26](https://www.ugc.ac.lk/downloads/admissions/Handbook_2025_26/student_handbook_english.pdf) | Course names 125 කට manually extract කරන්න ඕන. ලොකුම data වැඩේ |
| HND / NVQ / OUSL / external / private | Providers ලගේ official pages | එකින් එක curate කරන්න ඕන |
| Fees | Providers | ගොඩක් publish කරලා නෑ. නැති ඒවා "unknown" |
| Loans (IFSLS) | MOHE | Details verify කරන්න ඕන; v1 එකේ නෑ |

Dataset එකේ numbers: universities/institutes 20, cells 6500, ඒකෙන් 1026 ක් NQC (No Qualified Candidates), aptitude test ඕන rows 20, all-island merit rows 23. Minify + gzip කළාම 27 KB විතරයි, ඒ කියන්නේ **මුළු dataset එකම browser එකට යවන්න පුළුවන්.**

මේවා **ගිය වතාවේ cut-offs**. ඊළඟ වතාවේ cut-off එක කියන prediction එකක් හෝ admission guarantee එකක් නෙවෙයි. UI එකේ මේක හැම තැනම පැහැදිලිව තියෙන්න ඕන.

### Timing එක (වැදගත්)

2026 A/L exam එක 2026 අගෝස්තු 10 – සැප්තැම්බර් 5 තිබුණා. Search එකෙන් හම්බවුණු විදිහට, නොවැම්බර් 30 වෙනකොට results date එකක් official විදිහට announce කරලා නෑ; target එක මේ අවුරුද්ද ඉවර වෙන්න කලින් ([Sri Lanka Mirror](https://srilankamirror.com/news/2026-a-l-results-to-be-released-before-year-end/), [Newswire](https://www.newswire.lk/2026/11/27/gce-a-l-results-2026-doenets-lk-department-of-examination/)). ඒ නිසා **සති කිහිපයක් ඇතුළත පොඩි checker එකක් live කරන්න පුළුවන් නම්, ළමයි ඒක හොයන වෙලාවටම තියෙනවා.** Plan එක පිළිවෙළට දැම්මේ ඒ හින්දා.

## 5. Architecture

### බලපු approaches තුන

| Approach | හොඳ | නරක | තීරණය |
|---|---|---|---|
| **A. Browser එකේ Rust (WASM) + static pages + පොඩි Worker** | Free, වේගවත්, offline කරන්න පුළුවන්, student data device එකෙන් පිට යන්නේ නෑ | Data update කරන්න redeploy ඕන; මුල් WASM download එක | ✅ ඔයා තෝරගත්තා |
| B. Leptos SSR Worker + D1 database | Data runtime එකේ වෙනස් කරන්න පුළුවන් | Workers free එකේ request එකකට CPU 10 ms; SSR වලට අවදානම් | ❌ |
| C. Axum server (container/VPS) + database | සාමාන්‍ය backend, සීමා අඩුයි | Free hosting අවිනිශ්චිතයි; server බලාගන්න ඕන | ❌ |

```mermaid
flowchart TB
  subgraph Build time
    R[data/raw<br/>official files] --> T[tools crate<br/>import + validate]
    T --> J[curated JSON]
    J --> S[sitegen<br/>static course pages]
  end
  subgraph Student browser
    UI[Leptos app] --> CORE[core crate in WASM<br/>eligibility, routes, cash-flow]
    CORE --> J
  end
  S --> CF[Cloudflare static assets]
  UI --> CF
  UI -. optional, later .-> W[Rust Worker<br/>AI explain]
```

Cloudflare Workers Free plan එකේ static asset requests free සහ unlimited; Worker requests දවසට 100,000, request එකකට CPU 10 ms ([limits](https://developers.cloudflare.com/workers/platform/limits)). අපේ app එකේ වැඩේ browser එකේ වෙන නිසා මේ සීමා ප්‍රශ්නයක් නෑ.

## 6. AI ගැන වැදගත් ප්‍රශ්නයක් (Gemini free tier)

ඔයා Gemini free tier එක පාවිච්චි කරන්න කිව්වා. [Gemini API terms](https://aistudio.google.com/docs/terms) (Effective 2026-03-23, 2026-12-05 check කළා) බලද්දී:

- API එක පාවිච්චි කරන්න **වයස 18+** වෙන්න ඕන, සහ **18 ට අඩු අය පාවිච්චි කරන්න ඉඩ තියෙන app එකක** ඒක දාන්න තහනම්.
- Free tier එකට යවන content එක Google products improve කරන්න පාවිච්චි වෙනවා, **human reviewers කියවන්නත් පුළුවන්**; personal information යවන්න එපා කියනවා.
- EEA, Switzerland, UK users ලට දෙනවා නම් paid services විතරයි.

A/L students ලා අතරේ 18 ට අඩු අය ඉන්න පුළුවන්, ඒ නිසා **public UniPath එකට Gemini free tier එක දාන එක terms කඩන්න පුළුවන් අවදානමක්.** මගේ recommendation එක:

1. v1 එක **AI නැතුව** launch කරමු (ඔයාම කිව්වා AI නැතත් වැඩ කරන්න ඕන කියලා).
2. AI slice එකට එනකොට තීරණයක් ගමු: **Cloudflare Workers AI** (free plan එකේ දවසට 10,000 neurons; වයස් සීමා terms මම තාම check කරලා නෑ), නැත්නම් LLM නැති smart search/FAQ එකක්, නැත්නම් AI සම්පූර්ණයෙන්ම අයින් කරන එක.

## 7. Features

### v1 (Must)
1. **Z-score checker**: stream + district + Z-score → කොයි course/university වලට ගිය වතාවේ cut-off එක පහු වෙනවද, කොච්චර අඩුද.
2. **Subject requirement check**: pass / fail / unknown.
3. **Course pages**: Google එකෙන් හොයාගන්න පුළුවන් static pages, source + date එක්ක.
4. **Alternative routes**: SLIATE HND, NVQ, OUSL, UCSC BIT, private degrees, multi-step පාරවල්.
5. **Cost + cash-flow**: මාසෙන් මාසෙ; කවද්ද, කොච්චර මදි වෙනවද.

### ඊළඟට (Should / Could)
- **Gap view**: "තව 0.12ක් තිබුණා නම් මේ courses open වෙනවා; දැන් තියෙන Z-score එකටම මේ වෙන පාරවල් තියෙනවා."
- **Compare + shortlist + printable action plan**, link එකකින් share කරන්න.
- **Preference order helper** (UGC application එකේ පිළිවෙළ; handbook rules verify කරලා).
- **Retake decision aid** (results prediction නැතුව).
- Offline PWA, අවුරුදු කිහිපයක cut-off trends, IFSLS loan calculator, සිංහල/தமிழ் UI.

### අලුත් suggestions
- **UGC "admission district" එක** home district එකෙන් වෙන් කරලා පැහැදිලි කරන්න; පරණ app එකේ තිබුණේ `home_district` විතරයි.
- හැම result එකකම **"මේක ඇයි?"** කියන explanation එකක් (rule එක + source), AI නැතුවම.
- **Data changelog page** එකක්: මොන data කවද්ද verify කළේ කියලා පෙන්වීම trust එක හදනවා.
- "වැරැද්දක් තියෙනවා" report කරන්න GitHub issue link එකක්.

### Competition
induwara.lk, ictcampus.lk, hirantha.me වගේ cut-off search tools තියෙනවා. අපි බලපු විදිහට costs, cash-flow සහ multi-step alternative routes තමයි අඩුපාඩුව. **අපේ වෙනස තියෙන්නේ එතන.**

## 8. Design system (Claude design)

Code කරන්න කලින් design එකක් හදලා ඔයාගෙන් approve කරගන්නවා:
- Tokens: colour (light/dark), type scale, spacing, radius, motion.
- Screens: checker form, results list, course page, route compare, cash-flow chart.
- Mobile-first (375 px), WCAG 2.2 AA contrast, අඩු data පාවිච්චිය.
- පරණ brand idea එක (dark teal, U + path + star) refresh කරනවා.
- Status එක colour එකෙන් විතරක් නෙවෙයි, **icon + text** එකෙනුත් පෙන්වනවා.

## 9. Flagship GitHub repo එකක් කරන්න

README (live link, screenshots, architecture diagram), CI (fmt, clippy, tests, build), data pipeline එක සහ attribution, LICENSE, accessibility/performance numbers (මැනලා), issues/roadmap.

## 10. දැනගන්න ඕන දේවල්

- **`unipathlk-v1` repo එක PUBLIC** (v2 සහ AI-Hackathon-2026-V1 private). Repos තුනේ history scan එකේ API key වගේ strings හම්බවුණේ නෑ.
- **unipath.lk** domain එක කවුරුහරි register කරලා වගේ පේනවා. ඒක ඔයාගේ නෙවෙයි නම් `*.workers.dev` address එකෙන් පටන් ගමු.
- මේ machine එකේ **Rust install කරලා නෑ**. Plan එකේ step 1 එකේ ඔයාගේ permission එක අරන් install කරනවා.
- Cloudflare account/login එක සහ API keys **ඔයාම** දාන්න ඕන.
