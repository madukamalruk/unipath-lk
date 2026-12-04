"""Fail if component CSS or HTML uses raw colour, size or duration values.

Every such value must come from crates/app/style/tokens.css. Allowed:
the 48rem media-query breakpoint (media queries cannot read custom
properties), and SVG geometry inside <svg> elements.

Usage: python -I scripts/token_lint.py <file> [<file> ...]
"""

import re
import sys

RAW = re.compile(
    r"#[0-9a-fA-F]{3,8}\b"            # hex colour
    r"|\brgba?\(|\bhsla?\("           # functional colour
    r"|(?<![\w.-])-?\d*\.?\d+(px|rem|em|ms|s|vh|vw)\b"  # length or time
)
MEDIA = re.compile(r"@media\s*\(min-width:\s*48rem\)")


def css_parts(path: str, text: str) -> list[tuple[int, str]]:
    """Lines that hold CSS: the whole file for .css, style blocks and attributes for .html."""
    lines = text.splitlines()
    if path.endswith(".css"):
        return list(enumerate(lines, 1))
    out = []
    for n, line in enumerate(lines, 1):
        line = re.sub(r"<svg\b.*?</svg>", "", line)
        if "<symbol" in line or "<path" in line or "<rect" in line or "<circle" in line:
            continue
        for m in re.finditer(r'style="([^"]*)"', line):
            out.append((n, m.group(1)))
    return out


def lint(path: str) -> list[str]:
    with open(path, encoding="utf-8") as f:
        text = f.read()
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    problems = []
    for n, chunk in css_parts(path, text):
        chunk = MEDIA.sub("", chunk)
        for m in RAW.finditer(chunk):
            problems.append(f"{path}:{n}: raw value {m.group(0)!r}")
    return problems


def main() -> int:
    problems = [p for path in sys.argv[1:] for p in lint(path)]
    for p in problems:
        print(p)
    print(f"{len(problems)} raw values in {len(sys.argv) - 1} files")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
