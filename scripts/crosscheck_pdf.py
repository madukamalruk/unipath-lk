"""Cross-check the curated cut-off table against the official UGC PDF, cell by cell.

Usage (from the repository root):
    python -I scripts/crosscheck_pdf.py data/raw/ugc-cutoffs-2025-2026-english.pdf \
        data/curated/cutoffs-2025-2026.json data/reports/crosscheck-cutoffs-2025-2026.md

Needs PyMuPDF only. Exits 1 if any cell, flag or course label differs.

PDF layout: each page is a table with one rotated column per course
("NAME" line + "(University)" line, with "*" for all-island merit and "#"
for an aptitude/practical test) and one row per district.
"""

import json
import re
import sys
from collections import Counter

import pymupdf

# Differences that were checked by hand and are not data errors on our side.
# Key: (course, university, kind). Each needs a reason that goes in the report.
EXPLAINED = {
    ("SOCIAL WORK", "University of Sri Jayewardenepura", "label"): (
        "The PDF prints '(University of Jayewardenepura)' without 'Sri' on page 4; "
        "the dataset name is the university's real name."
    ),
}

VALUE = re.compile(r"^(-?\d*\.\d{4}|NQC)$")
DATA_TOP = 300.0  # district rows start below this y on every page
LABEL_LEFT = 100.0  # district names sit left of this x


def norm(text: str) -> str:
    return re.sub(r"[^A-Z0-9]", "", text.upper())


def read_pdf(path):
    doc = pymupdf.open(path)
    columns = []  # in page order, left to right
    districts_seen = None
    for page in doc:
        words = page.get_text("words")
        # District rows: words left of the table, joined by line.
        rows = {}
        for x0, y0, x1, y1, w, *_ in words:
            if x0 < LABEL_LEFT and y0 > DATA_TOP and not VALUE.match(w):
                key = round((y0 + y1) / 2)
                rows.setdefault(key, []).append((x0, w))
        district_rows = sorted(
            (y, " ".join(w for _, w in sorted(ws))) for y, ws in rows.items()
        )
        district_rows = [(y, name) for y, name in district_rows if name.isupper()][:25]
        names = [name for _, name in district_rows]
        if districts_seen is None:
            districts_seen = names
        elif names != districts_seen:
            raise SystemExit(f"page {page.number + 1}: district rows differ: {names}")

        # Course labels: rotated lines above the data rows.
        labels = []
        for block in page.get_text("dict")["blocks"]:
            for line in block.get("lines", []):
                if line["dir"][1] > -0.5:  # keep vertical (bottom-to-top) lines only
                    continue
                x0, y0, x1, y1 = line["bbox"]
                # Labels end at y≈302.8 and the first district row starts at ≈305.6.
                if y1 > DATA_TOP + 4 or x0 < LABEL_LEFT:
                    continue
                text = "".join(span["text"] for span in line["spans"]).strip()
                if text:
                    labels.append(((x0 + x1) / 2, text))
        labels.sort()
        # Group label lines into course columns: lines closer than 20pt share a column.
        groups = []
        for xc, text in labels:
            if groups and xc - groups[-1]["x_last"] < 20:
                groups[-1]["lines"].append(text)
                groups[-1]["x_last"] = xc
            else:
                groups.append({"x_first": xc, "x_last": xc, "lines": [text]})

        # Values: assign to nearest district row and nearest course column.
        cells = {}
        for x0, y0, x1, y1, w, *_ in words:
            if x0 < LABEL_LEFT or y0 < DATA_TOP or not VALUE.match(w):
                continue
            yc, xc = (y0 + y1) / 2, (x0 + x1) / 2
            if yc > district_rows[-1][0] + 8:
                continue  # page footnotes ("NQC - No Qualified Candidates ...")
            row = min(range(len(district_rows)), key=lambda i: abs(district_rows[i][0] - yc))
            if abs(district_rows[row][0] - yc) > 5:
                raise SystemExit(f"page {page.number + 1}: value {w} at y={yc:.1f} matches no row")
            col = min(
                range(len(groups)),
                key=lambda i: abs((groups[i]["x_first"] + groups[i]["x_last"]) / 2 - xc),
            )
            if (row, col) in cells:
                raise SystemExit(f"page {page.number + 1}: two values in one cell ({row}, {col})")
            cells[(row, col)] = w

        for ci, g in enumerate(groups):
            label = " ".join(g["lines"])
            values = [cells.get((ri, ci)) for ri in range(len(district_rows))]
            if all(v is None for v in values):
                continue  # not a course column (e.g. page furniture)
            columns.append(
                {
                    "page": page.number + 1,
                    "label": label,
                    "all_island_merit": "*" in label,
                    "aptitude_test": "#" in label,
                    "values": values,
                }
            )
    return districts_seen, columns


def to_cell(v):
    """PDF token -> integer ten-thousandths, or None for NQC."""
    if v == "NQC":
        return None
    sign = -1 if v.startswith("-") else 1
    whole, frac = v.lstrip("-").split(".")
    return sign * (int(whole or "0") * 10000 + int(frac))


def main():
    pdf_path, curated_path, report_path = sys.argv[1:4]
    pdf_districts, columns = read_pdf(pdf_path)
    curated = json.load(open(curated_path, encoding="utf-8"))
    rows = curated["courses"]
    districts = curated["districts"]

    problems = []
    if [norm(d) for d in pdf_districts] != [norm(d) for d in districts]:
        problems.append(f"District order differs: PDF {pdf_districts} vs curated {districts}")
    if len(columns) != len(rows):
        problems.append(f"Course count differs: PDF {len(columns)} vs curated {len(rows)}")

    explained = []
    cells = nqc = 0
    for i, (col, row) in enumerate(zip(columns, rows)):
        where = f"#{i + 1} {row['course']} ({row['university']}), PDF page {col['page']}"
        label = norm(col["label"])
        if not (label.startswith(norm(row["course"])) and norm(row["university"]) in label):
            reason = EXPLAINED.get((row["course"], row["university"], "label"))
            note = f"{where}: label mismatch, PDF says {col['label']!r}"
            if reason:
                explained.append(f"{note}. {reason}")
            else:
                problems.append(note)
        for flag in ("all_island_merit", "aptitude_test"):
            if col[flag] != row[flag]:
                problems.append(f"{where}: {flag} PDF={col[flag]} curated={row[flag]}")
        for d, pdf_v, cur_v in zip(districts, col["values"], row["minimum_z"]):
            cells += 1
            if pdf_v is None:
                problems.append(f"{where}, {d}: no value found in PDF")
                continue
            if pdf_v == "NQC":
                nqc += 1
            if to_cell(pdf_v) != cur_v:
                problems.append(f"{where}, {d}: PDF {pdf_v} vs curated {cur_v}")

    flags = Counter((c["all_island_merit"], c["aptitude_test"]) for c in columns)
    lines = [
        "# Cross-check: curated cut-offs vs official UGC PDF",
        "",
        f"- PDF: `{pdf_path}`",
        f"- Curated: `{curated_path}`",
        f"- Course columns in PDF: {len(columns)}; curated rows: {len(rows)}",
        f"- Cells compared: {cells}; NQC cells in PDF: {nqc}",
        f"- PDF flags: all-island merit {sum(n for (a, _), n in flags.items() if a)}, "
        f"aptitude test {sum(n for (_, t), n in flags.items() if t)}",
        f"- Unexplained differences: {len(problems)}; explained: {len(explained)}",
        "",
    ]
    if problems:
        lines += ["## Unexplained differences", ""] + [f"- {p}" for p in problems] + [""]
    else:
        lines += ["Every cell and flag matches; every label matches or is explained below.", ""]
    if explained:
        lines += ["## Explained differences", ""] + [f"- {p}" for p in explained]
    open(report_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    print("\n".join(lines[:9]))
    for p in problems[:30]:
        print("  ", p)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
