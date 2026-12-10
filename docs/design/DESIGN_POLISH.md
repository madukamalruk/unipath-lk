# Design polish: restored brand, header, hero, AI guide, footer

Status: proposal, 2026-12-10. Mockups: the "UniPath LK · Editorial Passbook polish" design canvas (desktop 1280 and phone 375, light and dark, Panel 07, components, logo).
Changed files: `crates/app/style/tokens.css`, `crates/app/style/app.css`, `scripts/contrast_check.py`, `crates/app/icon.svg`, `crates/app/assets/mark.svg`, new PNG icons, `crates/app/manifest.webmanifest`, `crates/app/index.html`.
Not changed yet: the Leptos views (`main.rs`). The markup they need is in section 6. Until they are migrated, the old markup still renders: the CSS keeps fallbacks marked `pre-migration markup`.

## 1. Decision needed first: brand commitment

`PRODUCT.md` says *"No logo or colours carried over from the hackathon prototype."* This polish brings back the v1 mark and the v1 teal `#0f766e`. If you approve, change that line to:

> Name: UniPath LK. Mark: the v1 "U-path" tile, redrawn as a 552-byte SVG (`crates/app/assets/mark.svg`). Brand teal `#0f766e` (`--color-brand`) for wordmark, section numbers and KPI rules. No v1 code or layout is reused.

The mark was redrawn by hand from `unipathlk-v1/assets/brand-logo.png` (a 1254 px PNG). No v1 code or CSS was copied. `CLAUDE.md` "Never copy code or structure from the old Jac repositories" still holds.

## 2. Visual direction

| Area | Before | After |
|---|---|---|
| Header | Emerald band, mark, nav, theme pill | Paper header (`--color-header`), restored mark + wordmark "UniPath **LK**" (LK in brand teal), status pill, tagline pill, nav, theme toggle. Sticky at 48rem and up. |
| Ground | Flat paper | v1 dot-grid (`--texture-dots`, 1.25rem pitch, 13% alpha light / 7% dark). |
| Hero | Emerald band, lime CTA | Paper grid (`--texture-grid`) with the copy, and an emerald **passbook cover** card on the right holding the route art. One historical label above the H1, three-level CTA row, three trust facts. |
| Tabs | 6 tabs | 7 tabs: the 6 panels plus **AI Study Guide**, which carries an online/offline icon (with hidden text). Panel numbers 01–07 sit in section heads, not in tabs, so 7 tabs fit at 1280 with no scrolling. |
| Panels | Title only | Section head: number box (`.section-num`) + breadcrumb + serif title, then a KPI strip, then content. |
| Footer | Grey paragraphs | Emerald band, three columns: brand + mission, workspace + resources, data and licences + "Report an error". Legal line below. |
| Phone | — | Header scrolls away. Tab rail is sticky. A fixed bottom bar shows the profile summary + "Jump" + the main next action. Nav and theme toggle sit behind a menu button. |

Button hierarchy: **primary** filled emerald (`.button`), **secondary** outlined with icon (`.button--secondary`), **ghost** text (`.button--ghost`), **quiet** neutral (`.button--quiet`, existing), **on-shell** outline for the footer (`.button--on-shell`). Press feedback: `scale(var(--press-scale))` with `--duration-press`. Filter chips: `.chip` with `aria-pressed`. The pressed state also shows a tick icon, so it is not shown by colour alone.

## 3. Token changes (`tokens.css`)

New colour tokens. Dark values are listed twice (system and manual blocks) and are identical, as the contrast script requires.

| Token | Light | Dark | Use |
|---|---|---|---|
| `--color-brand` | `#0f766e` | `#79d4c7` | Wordmark "LK", section numbers, KPI top rule, breadcrumb, trust icons |
| `--color-brand-soft` | `#e3f1ec` | `#1f3d37` | Tagline pill |
| `--color-brand-on-shell` | `#8fd9cc` | `#8fd9cc` | "LK", headings and icons on emerald bands |
| `--color-mark-ring` | `#0d544c` | `#4f7d72` | 1 px ring that keeps the dark mark tile visible on dark surfaces |
| `--color-header` | `#ffffff` | `#16211b` | Header and bottom bar |
| `--color-online` / `-bg` | `#0b5c55` / `#dcf1ec` | `#9fe6d8` / `#1d3d37` | "Online · Agentic ready" |
| `--color-offline` / `-bg` | `#3d4a63` / `#e6e9f1` | `#c9d3ea` / `#2a3142` | "Offline · Deterministic ready" (calm slate, not a warning colour) |

Texture and overlay (decorative, never behind body text on cards): `--texture-dots`, `--texture-dots-size`, `--texture-grid`, `--texture-grid-size`, `--texture-shell`, `--scrim`.

Type and layout: `--text-display` raised to `clamp(2.375rem, 5.2vw, 4.25rem)`; new `--text-kpi`, `--text-wordmark`, `--tracking-wordmark`; `--brand-size` 2rem → 2.25rem; new `--header-height`, `--sticky-offset-wide`, `--layer-header`, `--layer-bottom-bar`, `--layer-scrim`, `--layer-drawer`, `--drawer-width`, `--drawer-max-height`, `--bottom-bar-height`, `--kpi-min`, `--footer-col-min`, `--dot-size`, `--section-num-size`. Motion: `--duration-drawer-slide`, `--drawer-enter-x` (both 0 under reduced motion).

### Contrast (scripts/contrast_check.py)

46 pairs × 2 themes, 0 failures (was 33). New pairs, lowest first:

| Pair | Light | Dark |
|---|---|---|
| `brand` on `brand-soft` (tagline) | 4.71 | 6.77 |
| `brand` on `ground` | 5.03 | 10.17 |
| `brand` on `surface` / `header` | 5.47 | 9.08 / 9.51 |
| `online` on `online-bg` | 6.66 | 8.33 |
| `brand-on-shell` on `shell` | 7.27 | 7.27 |
| `offline` on `offline-bg` | 7.33 | 8.65 |
| `action` on `ground` / `surface` (secondary button text and edge) | 9.01 / 9.80 | 13.30 / 11.87 |
| `border-control` on `header` (non-text) | 4.03 | 5.43 |
| `focus` on `header` (non-text) | 7.30 | 12.30 |

## 4. Component CSS (`app.css`)

All values are tokens. `token_lint.py` reports 0 raw values. The only media query is still `(min-width: 48rem)`.

- **Header** `.shell`, `.shell__brand`, `.wordmark`, `.tagline-pill`, `.status-pill(--online|--offline)`, `.status-pill__long`, `.menu-toggle`, `.shell__menu`, `.nav`, `.theme-toggle`.
  No crowding without a second breakpoint: `.shell__brand` is a fixed-height wrapping row with `overflow: clip`. When there is not enough room, the tagline drops onto a clipped second line first, then the status pill, so the header never wraps and never scrolls sideways. At 1280 everything shows. Between about 768 and 860 px only the mark and wordmark show on the left. On phones, nav and theme sit behind the 44 px menu button (`aria-expanded`). The header is sticky at 48rem and up, and the tab rail sticks under it (`top: var(--header-height)`).
- **Hero** `.hero` (paper grid), `.hero__eyebrow`, `.hero__copy h1 em` (brand-teal italic), `.hero__trust`, `.hero__visual` (emerald passbook cover, keeps the route-art colours), `.hero__visual-head`.
- **Buttons** `.button--secondary`, `--ghost`, `--lg`, `--on-shell`, `.icon--nudge`; **chips** `.chip-row`, `.chip`.
- **Sections** `.section-head`, `.section-head__meta`, `.section-num`, `.breadcrumb`.
- **KPI strip** `.kpi-strip`, `.kpi(--meets|--below|--conditional|--nqc)`, `.kpi__label|__value|__note`, `.kpi-strip__caption`.
- **Cards** `.card__actions` (bottom action bar, `.spacer` pushes the source link left), `.value-unknown` (italic muted for "Fees unverified" and "Unknown").
- **Panel 07** `.guide-scrim`, `.guide` (bottom sheet on phone, 26rem side sheet at 48rem and up), `.guide__head|__title-row|__title|__mode-note|__body|__foot|__composer|__disclaimer`, `.guide-msg(--user|--guide)`, `.guide-quick`.
- **Phone bottom bar** `.bottom-bar`, `.bottom-bar__summary`. The page gets extra bottom padding only when the bar exists (`body:has(.bottom-bar)`).
- **Footer** `.footer` (emerald band + shell dots), `.footer__inner` (auto-fit three columns, ≥ 15rem each), `.footer__col`, `.footer__legal`. Links are ≥ 44 px tall.
- **Print** hides the bottom bar and guide, and prints the footer without the band.

## 5. Brand assets (size budget)

| File | Bytes | Notes |
|---|---|---|
| `crates/app/assets/mark.svg` | 552 | Header mark (replaces the old book mark). Clip path + 5 paths, no gradients. |
| `crates/app/icon.svg` | 552 | Same mark, SVG favicon |
| `crates/app/favicon-32.png` | 622 | Fallback favicon, 64-colour palette |
| `assets/apple-touch-icon.png` | 2,008 | 180 px, square (iOS rounds it) |
| `assets/icon-192.png`, `icon-512.png` | 2,637 / 6,764 | Manifest |
| `assets/icon-maskable-512.png` | 4,536 | Mark inside the 80% safe zone |

All self-hosted, same origin. No web fonts: the wordmark uses `--font-sans` (system), titles `--font-serif` (Georgia), figures `--font-figures` (system monospace, tabular).

Mark, for reference (`viewBox 0 0 64 64`): rounded tile `#0d544c` with two facets (`#17665c`, `#0a463f`), an off-white "U" stroke (8 px, round caps), a pale-sage path sweeping out of the U (`#c9dfc2`) and a four-point star (`#d3e6cb`). These colours live inside the SVG asset, not in CSS, so `token_lint` does not apply to them.

## 6. Markup for the Leptos views

Class names match `app.css`. Strings are final copy.

### Shell (header)

```rust
view! {
  <header class="shell">
    <div class="shell__inner">
      <div class="shell__brand">
        <a class="wordmark" href="/">
          <img src="/assets/mark.svg" width="36" height="36" alt="" />
          <span>"UniPath "<em>"LK"</em></span>
        </a>
        <span class=move || format!("status-pill status-pill--{}", if online.get() { "online" } else { "offline" }) role="status">
          <Icon name=move || if online.get() { "icon-online" } else { "icon-offline" } />
          {move || if online.get() { "Online" } else { "Offline" }}
          <span class="status-pill__long">{move || if online.get() { " · Agentic ready" } else { " · Deterministic ready" }}</span>
        </span>
        <span class="tagline-pill">"Post-A/L planner · Sri Lanka"</span>
      </div>
      <button class="menu-toggle" type="button" aria-controls="site-menu"
              aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|m| *m = !*m)>
        <Icon name="icon-menu" /><span class="visually-hidden">"Menu"</span>
      </button>
      <div class="shell__menu" id="site-menu">
        <nav class="nav" aria-label="Main"> /* Planner, Course pages, Photography, Changelog as today */ </nav>
        <button class="theme-toggle" type="button" on:click=next> /* as today */ </button>
      </div>
    </div>
  </header>
}
```

`online` is a signal fed by `navigator.onLine` plus `online`/`offline` events (the guide endpoint check comes later). The theme toggle keeps its current cycle and label (System → Light → Dark), so it stays accessible.

### Hero

```rust
<section class="hero" aria-labelledby="hero-title">
  <div class="hero__inner">
    <div class="hero__copy">
      <div class="hero__eyebrow">
        <span class="badge badge--sample"><Icon name="icon-info" />"Historical 2025/26 facts — not a prediction"</span>
      </div>
      <h1 id="hero-title">"Plan your next step "<em>"after A/L."</em></h1>
      <p class="hero__lede">"Compare your Z-score with last intake's minimum for 260 university choices, see private, HND and vocational routes, and map the monthly cost — with a source on every number."</p>
      <div class="hero__actions">
        <button class="button button--lg" ...><Icon name="icon-zscore" />"Check Z-score"</button>
        <button class="button button--secondary button--lg" ...><Icon name="icon-private" />"Explore Private & HND Routes"</button>
        <button class="button button--ghost button--lg" ...><Icon name="icon-spark" />"Ask AI Guide"</button>
      </div>
      <ul class="hero__trust">
        <li><Icon name="icon-verified" />"Every figure links to its source"</li>
        <li><Icon name="icon-shield" />"Nothing you enter leaves this device"</li>
        <li><Icon name="icon-info" />"Historical, never a prediction"</li>
      </ul>
    </div>
    <div class="hero__visual">
      <div class="hero__visual-head"><span>"Your passbook of routes"</span></div>
      <artwork::PathwaysArt />
      /* existing figure.hero__photo stays */
    </div>
  </div>
</section>
```

`.badge--sample` (added in `app.css`) uses the existing `--color-sample` tokens, which are already in the contrast check.

### Section head + KPI strip (every panel)

```rust
<div class="section-head">
  <div class="section-head__meta">
    <span class="section-num">"01"</span>
    <ol class="breadcrumb"><li>"Workspace"</li><li aria-current="page">"Z-score checker"</li></ol>
  </div>
  <h2 class="section-title">"Your options against last intake"</h2>
</div>
<div class="kpi-strip">
  <div class="kpi kpi--meets"><span class="kpi__label"><Icon name="icon-check" />"Meets"</span><span class="kpi__value">{meets}</span><span class="kpi__note">"≥ last intake's minimum"</span></div>
  /* kpi--below, kpi--conditional, kpi--nqc */
</div>
<p class="kpi-strip__caption"><span class="badge badge--sample">"Historical 2025/26 facts — not a prediction"</span></p>
```

KPI per panel: **Checker** meets, below, aptitude, NQC. **Routes** routes open, multi-step, sample-data, unverified fees. **Cash flow** months covered, first shortfall month, total known cost, steps with unknown cost. **Plan** saved, compared, steps ticked. **Retake** courses within reach after a retake, unknowns. **Preferences** choices listed, warnings. Any count that comes from an unknown stays **"Unknown"** (`.value-unknown`), never 0.

### Panel 07: AI Study Guide

The tab is `Tab::Guide` ("AI Study Guide", `icon-spark`). The panel opens as a drawer and does not replace the workspace.

```rust
<button class="guide-scrim" type="button" aria-label="Close study guide" on:click=close></button>
<aside class="guide" role="dialog" aria-modal="true" aria-labelledby="guide-title">
  <div class="guide__head">
    <div class="guide__title-row">
      <div class="section-head__meta"><span class="section-num">"07"</span><h2 id="guide-title" class="guide__title">"AI Study Guide"</h2></div>
      <button class="menu-toggle guide__close" type="button" aria-label="Close study guide" on:click=close><Icon name="icon-close" /></button>
    </div>
    /* same status-pill as the header, with .status-pill__long always shown here */
    <p class="guide__mode-note">/* online: "Answers use the live guide. Only the question you type is sent — never your Z-score, district or subjects." offline: "No connection. Answers come from rules and the data saved on this device, so they are the same every time." */</p>
  </div>
  <div class="guide__body"> /* online: .guide-msg thread with .stamp sources; offline: ul.guide-quick of ready questions + the answer card */ </div>
  <div class="guide__foot">
    /* online: .chip-row suggestions + form.guide__composer (label + .input + send button) */
    /* offline: disabled button "Typing a question needs a connection" */
    <p class="guide__disclaimer">"The guide can be wrong. Cut-offs are historical 2025/26 facts — not a prediction. Check the linked source."</p>
  </div>
</aside>
```

Focus: on open, focus goes to the close button and is trapped inside. Esc closes and focus returns to the tab or the hero button. Under reduced motion the drawer appears without sliding.

Scope guard: `CLAUDE.md` says no AI Worker before plan step 10. The **offline (deterministic)** guide can ship now: answers are built from `core` rules and the curated data, with no network. The **online** state is a design only until step 10. Until then, the status pill shows "Offline · Deterministic ready".

### Phone bottom bar (below 48rem)

```rust
<div class="bottom-bar no-print">
  <div class="bottom-bar__summary"><span>{counts_line}</span><strong>{profile_pill}</strong></div>
  <button class="button button--secondary" type="button" ...><Icon name="icon-chevron" />"Jump"</button>
  <button class="button" type="button" ...>{next_action_for_active_tab}</button>
</div>
```

"Jump" opens a small list of the panel's sections (results groups, routes, months). Show the bar only after a profile exists.

### Footer

```rust
<footer class="footer">
  <div class="footer__inner">
    <div class="footer__col">
      <a class="wordmark" href="/"><img src="/assets/mark.svg" width="40" height="40" alt="" /><span>"UniPath "<em>"LK"</em></span></a>
      <p>"A calm, sourced planner for Sri Lankan students after A/L: every university course against last intake's minimum, other routes, and what each costs month by month."</p>
      <p>"Your profile never leaves this device."</p>
    </div>
    <div class="footer__col">
      <h2>"Workspace"</h2><ul> /* 7 panel links, each with its icon */ </ul>
      <h2>"Resources"</h2><ul> /* Course pages, Data changelog, Photography credits */ </ul>
    </div>
    <div class="footer__col">
      <h2>"Data & licences"</h2>
      /* existing attribution paragraphs: UGC PDF, Handbook, CC BY 4.0 dataset (Hirantha Sandaruwan Lakshan), MIT history dataset */
      <a class="button button--on-shell no-print" href=report_url rel="noopener"><Icon name="icon-flag" />"Report an error"</a>
      <p>"Opens GitHub. Do not include your results."</p>
    </div>
  </div>
  <div class="footer__legal">
    <span>"UniPath LK shows historical cut-offs. It does not predict or guarantee selection."</span>
    <span>"Code Apache-2.0 · Data CC BY 4.0 and MIT, credited above"</span>
  </div>
</footer>
```

### Icons added to the sprite (`index.html`)

`icon-online`, `icon-offline`, `icon-shield`, `icon-send`, `icon-flag`: 24 px stroke icons in the same style as the existing ones.

## 7. Constraint checklist

| Constraint | Status |
|---|---|
| Tokens only outside `tokens.css` | `token_lint.py`: 0 raw values in `app.css`, `pages.css`, `index.html` |
| Contrast, light and dark | `contrast_check.py`: 46 pairs, 0 failures |
| 375 px, no horizontal overflow, ≥ 44 px targets | Header: brand group clips, menu disclosure. Tabs scroll inside the rail (as today). Chips, nav links, footer links, toggles and buttons have `min-height: var(--tap-min)`. Check in the browser after the markup migration. |
| 1280 px, no crowding | Header fits in one row with all pills. 7 tabs fit without scrolling. |
| No web fonts, no CDNs | System stacks. All icons and images are same-origin SVG/PNG. |
| No `unsafe-inline` | Textures are CSS custom properties in stylesheets, with no inline styles. Drawer behaviour stays in Leptos/WASM. |
| Historical label | "Historical 2025/26 facts — not a prediction" in the hero eyebrow, every KPI caption, the guide disclaimer and the mockup tables. |
| Unknowns | "NQC", "Fees unverified" and "Unknown" render as words (`.value-unknown`, `badge--nqc`), never 0. |
| Mockup figures | KPI counts and the profile in the canvas are labelled **Sample data**. The course rows are layout samples, not verified figures. |

## 8. Next steps

1. Approve or reject the brand line in section 1.
2. Migrate `Shell`, `Hero`, `Footer` and the section heads (section 6). Then delete the two `pre-migration markup` rules in `app.css`.
3. Build the offline guide (deterministic) as Panel 07. Leave the online state for plan step 10.
4. Browser check at 375 and 1280, light and dark, then update `docs/design/contrast.md` with the new report.
