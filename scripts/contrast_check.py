"""WCAG 2.2 contrast check for crates/app/style/tokens.css, light and dark.

Usage (from the repository root):
    python -I scripts/contrast_check.py crates/app/style/tokens.css docs/design/contrast.md

Standard library only. Exits 1 if any pair is below its AA minimum:
4.5:1 for text (SC 1.4.3), 3:1 for control boundaries, focus rings and
icons that carry meaning (SC 1.4.11). Status text and icons share one token,
so the text row covers the icon too.
"""

import re
import sys

# (foreground, background, minimum, what it is used for)
PAIRS = [
    ("ink", "ground", 4.5, "Body text on page ground"),
    ("ink", "surface", 4.5, "Body text on leaves (rows, form)"),
    ("ink", "surface-sunken", 4.5, "Text in sunken areas (table head)"),
    ("ink-muted", "ground", 4.5, "Secondary text on ground"),
    ("ink-muted", "surface", 4.5, "Secondary text (university names)"),
    ("ink-faint", "surface", 4.5, "Meta text, hints"),
    ("ink-faint", "ground", 4.5, "Meta text on ground (footer)"),
    ("on-shell", "shell", 4.5, "Wordmark and nav on cover band"),
    ("on-shell-muted", "shell", 4.5, "Secondary nav on cover band"),
    ("on-action", "action", 4.5, "Primary button label"),
    ("on-action", "action-hover", 4.5, "Primary button label, hover"),
    ("link", "surface", 4.5, "Links on leaves"),
    ("link", "ground", 4.5, "Links on ground"),
    ("stamp", "surface", 4.5, "Source stamp text on leaves"),
    ("stamp", "stamp-bg", 4.5, "Source stamp text on stamp tint"),
    ("meets", "meets-bg", 4.5, "Badge: Meets last intake's minimum"),
    ("meets", "surface", 4.5, "Margin figure (+0.0052)"),
    ("below", "below-bg", 4.5, "Badge: Below by X.XXXX"),
    ("below", "surface", 4.5, "Gap figure (-0.0152)"),
    ("conditional", "conditional-bg", 4.5, "Badge: Conditional on aptitude test"),
    ("conditional", "surface", 4.5, "Aptitude note on leaves"),
    ("nqc", "nqc-bg", 4.5, "Badge: No cut-off published (NQC)"),
    ("nqc", "surface", 4.5, "NQC figure on leaves"),
    ("sample", "sample-bg", 4.5, "Badge: Sample data"),
    ("credit", "surface", 4.5, "Ledger credit figure"),
    ("debit", "surface", 4.5, "Ledger debit figure"),
    ("balance-negative", "balance-negative-bg", 4.5, "Ledger shortfall balance"),
    ("border-control", "surface", 3.0, "Input outline on leaves"),
    ("border-control", "ground", 3.0, "Input outline on ground"),
    ("action", "surface", 3.0, "Primary button edge on leaves"),
    ("focus", "surface", 3.0, "Focus ring on leaves"),
    ("focus", "ground", 3.0, "Focus ring on ground"),
    ("on-shell", "shell", 3.0, "Focus ring on cover band (uses on-shell)"),
    # Brand polish (DESIGN_POLISH.md): restored mark, header, buttons, AI guide
    ("ink", "header", 4.5, "Wordmark and nav on sticky header"),
    ("ink-muted", "header", 4.5, "Inactive nav links on header"),
    ("brand", "header", 4.5, "Wordmark \"LK\" on header"),
    ("brand", "surface", 4.5, "Section numbers and KPI labels on leaves"),
    ("brand", "ground", 4.5, "Breadcrumbs and eyebrows on ground"),
    ("brand", "brand-soft", 4.5, "Tagline pill text"),
    ("brand-on-shell", "shell", 4.5, "Wordmark \"LK\" and numbers in footer band"),
    ("action", "surface", 4.5, "Secondary (outlined) button label on leaves"),
    ("action", "ground", 4.5, "Secondary button label on ground"),
    ("online", "online-bg", 4.5, "Status pill: Online (agentic ready)"),
    ("offline", "offline-bg", 4.5, "Status pill: Offline (deterministic ready)"),
    ("border-control", "header", 3.0, "Theme toggle and menu outline on header"),
    ("focus", "header", 3.0, "Focus ring on header"),
]


def blocks(css):
    light = re.search(r":root\s*\{(.*?)\n\}", css, re.S).group(1)
    dark = re.search(r':root\[data-theme="dark"\]\s*\{(.*?)\n\}', css, re.S).group(1)
    system_dark = re.search(
        r':root:not\(\[data-theme="light"\]\)\s*\{(.*?)\n  \}', css, re.S
    ).group(1)
    return light, dark, system_dark


def colours(block):
    return dict(re.findall(r"--color-([a-z-]+):\s*(#[0-9a-fA-F]{6})", block))


def luminance(hex_colour):
    channels = [int(hex_colour[i : i + 2], 16) / 255 for i in (1, 3, 5)]
    lin = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2]


def ratio(a, b):
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def main():
    css_path, report_path = sys.argv[1:3]
    css = open(css_path, encoding="utf-8").read()
    light_block, dark_block, system_dark_block = blocks(css)
    light = colours(light_block)
    dark = colours(dark_block)
    if colours(system_dark_block) != dark:
        raise SystemExit("dark values differ between the system and manual blocks")
    dark = {**light, **dark}

    failures = 0
    rows = []
    for fg, bg, minimum, use in PAIRS:
        cells = []
        for theme in (light, dark):
            r = ratio(theme[fg], theme[bg])
            ok = r >= minimum
            failures += not ok
            cells.append(f"{r:.2f}:1 {'pass' if ok else '**FAIL**'}")
        kind = "text" if minimum == 4.5 else "non-text"
        rows.append(
            f"| {use} | `{fg}` on `{bg}` | {kind} {minimum}:1 | {cells[0]} | {cells[1]} |"
        )

    lines = [
        "# Contrast report: tokens.css (WCAG 2.2 AA)",
        "",
        f"Generated by `scripts/contrast_check.py` from `{css_path}`. "
        "Text needs 4.5:1 (SC 1.4.3); control outlines, focus rings and meaningful "
        "icons need 3:1 (SC 1.4.11). Status icons use the same token as their text.",
        "",
        f"Pairs: {len(PAIRS)} x 2 themes. Failures: {failures}.",
        "",
        "| Use | Tokens | Minimum | Light | Dark |",
        "|-----|--------|---------|-------|------|",
        *rows,
        "",
        "`--color-rule` (hairlines) is decorative: rows are also separated by "
        "spacing and every control has a `--color-border-control` outline.",
        "",
    ]
    open(report_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print("\n".join(lines))
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
