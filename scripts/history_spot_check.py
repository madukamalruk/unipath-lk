"""Spot-check past-intake cut-offs against the official UGC PDFs.

For each past intake, 20 cells are drawn (fixed seed) from the courses we
ship, and each is read back from the PDF by position: the column whose header
names the course and university, the row whose label names the district.
This does not reuse the dataset's extractor. Needs PyMuPDF and the PDFs from
the `source_url`s in data/sources.json (not committed), whose SHA-256 must
match.

Usage: python -I scripts/history_spot_check.py <pdf_dir> docs/history-spot-check.md
"""

import hashlib
import json
import random
import re
import sys
from pathlib import Path

import pymupdf

ROOT = Path(__file__).resolve().parent.parent
PER_INTAKE = 20


def norm(s):
    return re.sub(r"[^A-Z0-9]", "", s.upper())


def words(page):
    m = page.rotation_matrix
    out = []
    for w in page.get_text("words"):
        r = pymupdf.Rect(w[:4]) * m
        out.append((r.x0, r.y0, r.x1, r.y1, w[4]))
    return out


def district_row(ws, district):
    first = district.split()[0].upper()
    hits = [w for w in ws if w[4].upper() == first and w[0] < 120]
    if len(hits) != 1:
        return None
    return (hits[0][1] + hits[0][3]) / 2, hits[0][2]


def column_header(ws, x0, x1, top):
    head = [w for w in ws if w[3] <= top and x0 - 3 <= (w[0] + w[2]) / 2 <= x1 + 3]
    head.sort(key=lambda w: (round(w[0]), -w[3]))
    return norm(" ".join(w[4] for w in head))


VALUE = re.compile(r"^(NQC|-?\d\.\d{4})$")


def read_cell(page, course_raw, university_raw, district, column):
    """Return (pdf word, how it was located, problem)."""
    ws = words(page)
    label = district_row(ws, district)
    if label is None:
        return None, "", "district label not found once"
    y, label_end = label
    row = [w for w in ws if w[1] - 2 <= y <= w[3] + 2 and w[0] > label_end]
    top = min(w[1] for w in row) - 1
    want_c, want_u = norm(course_raw.replace("*", "").replace("#", "")), norm(university_raw)
    found = []
    for w in row:
        head = column_header(ws, w[0], w[2], top)
        if want_c in head and want_u in head:
            found.append(w[4])
    if len(found) == 1:
        return found[0], "header", ""
    # Header text is abbreviated or shared (same course name in several
    # columns): fall back to the column's position among the row's values.
    values = sorted((w for w in row if VALUE.match(w[4])), key=lambda w: w[0])
    if column[1] != len(values):
        return None, "", f"{len(values)} values in row, {column[1]} courses on page"
    return values[column[0]][4], "column order", ""


def main(pdf_dir, out_path):
    sources = {s["id"]: s for s in json.loads((ROOT / "data/sources.json").read_text("utf-8"))["sources"]}
    history = json.loads((ROOT / "data/curated/history/cutoffs-history.json").read_text("utf-8"))
    districts = history["districts"]
    lines = [
        "# Past-intake spot check",
        "",
        "20 cells per past intake, drawn with a fixed seed from the courses UniPath LK shows, each read back",
        "from the official UGC PDF by position: the row of the district label, and the column whose header",
        "names the course and university. Where headers are abbreviated or repeat (several ENGINEERING",
        "columns), the column is found by its position among the values in that row instead (\"column order\").",
        "This does not use the dataset's extractor. Script: `scripts/history_spot_check.py`. PDFs: the",
        "`source_url` of each intake in `data/sources.json`, SHA-256 verified before reading.",
        "This checks a sample; it is not a cell-by-cell check of every intake.",
        "",
    ]
    total = ok = 0
    for intake in history["intakes"]:
        ugc = sources[intake["id"]]
        stem = intake["id"].removeprefix("ugc-cutoffs-")
        pdf = Path(pdf_dir) / ugc["source_url"].rsplit("/", 1)[1]
        data = pdf.read_bytes()
        if hashlib.sha256(data).hexdigest() != ugc["sha256"]:
            sys.exit(f"{pdf}: sha256 differs from data/sources.json")
        doc = pymupdf.open(stream=data, filetype="pdf")
        year = json.loads((ROOT / f"data/raw/ugc-history/cutoffs-{stem}.json").read_text("utf-8"))
        idx = [i["id"] for i in history["intakes"]].index(intake["id"])
        shown = {s for s, rows in history["courses"].items() if rows[idx] is not None}
        cols = [c for c in year["courses"] if slug(c["course_name"], c["university"]) in shown]
        rng = random.Random(f"unipath-{stem}")
        cells = [(rng.choice(cols), rng.choice(districts)) for _ in range(PER_INTAKE)]
        lines += [
            f"## {intake['label']}: {intake['exam']}",
            "",
            f"PDF: {ugc['source_url']} (SHA-256 `{ugc['sha256'][:16]}…`)",
            "",
            "| Course | University | District | Dataset | PDF | Page | Column found by | Result |",
            "| --- | --- | --- | --- | --- | --- | --- | --- |",
        ]
        for c, d in cells:
            v = c["cutoffs"][d]
            want = "NQC" if v is None else f"{v:.4f}"
            same_page = [k for k in year["courses"] if k["source_page"] == c["source_page"]]
            column = (same_page.index(c), len(same_page))
            got, how, why = read_cell(
                doc[c["source_page"] - 1], c["course_name_raw"], c["university_raw"], d, column
            )
            good = got == want
            total += 1
            ok += good
            lines.append(
                f"| {c['course_name']} | {c['university']} | {d} | {want} | {got or '—'} | {c['source_page']} | {how or '—'} | "
                f"{'match' if good else 'DIFFERS ' + why} |"
            )
        lines.append("")
    lines.insert(10, f"Result: {ok} of {total} cells match.\n")
    Path(out_path).write_text("\n".join(lines), encoding="utf-8", newline="\n")
    print(f"{ok} of {total} cells match; wrote {out_path}")
    return 0 if ok == total else 1


def slug(course, university):
    parts = re.split(r"[^A-Za-z0-9]+", f"{course} {university}")
    return "-".join(p.lower() for p in parts if p)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
