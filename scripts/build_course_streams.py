"""Build data/curated/course-streams.json from the UGC handbook 2025/2026.

The lists below are transcribed from the handbook (English, 2025/2026) and use
the course names exactly as they appear in data/curated/cutoffs-2025-2026.json.
Page numbers are the handbook's printed page numbers.

- HOME: section 2.1, "Titles of each course of study under different subject
  streams" (pages 20-30). Group (8), "courses of study for which students from
  different subject streams are eligible", has no home stream.
- ALSO: the "could also seek admission to the following courses of study" list
  at the end of each stream in section 2.2.
- SPLIT: courses the cut-off PDF splits by stream; the stream is in the name
  and in the course's own section 2.2 entry.

A course's streams = its home stream + every stream whose ALSO list names it,
unless SPLIT gives them. This tells which courses a stream may apply to; it
does not check the A/L subjects themselves (shown as a notice in the app).

Usage: python -I scripts/build_course_streams.py   (writes the curated file)
"""

import json
import sys

HANDBOOK_URL = "https://www.ugc.ac.lk/downloads/admissions/Handbook_2025_26/student_handbook_english.pdf"
CHECKED_ON = "2026-12-05"
CUTOFFS = "data/curated/cutoffs-2025-2026.json"
OUT = "data/curated/course-streams.json"

STREAMS = [
    ("arts", "Arts"),
    ("commerce", "Commerce"),
    ("biological_science", "Biological Science"),
    ("physical_science", "Physical Science"),
    ("engineering_technology", "Engineering Technology"),
    ("biosystems_technology", "Biosystems Technology"),
]
ALL = [s for s, _ in STREAMS]

# Section 2.1 (pages 20-27) and 2.2.7 (page 81).
HOME = {
    "arts": (20, [
        "ARTS", "ARTS (SP) / MASS MEDIA", "ARTS (SP) / PERFORMING ARTS",
        "COMMUNICATION STUDIES", "PEACE & CONFLICT RESOLUTION", "ISLAMIC STUDIES",
        "ARABIC LANGUAGE", "TEACHING ENGLISH AS A SECOND LANGUAGE (TESL)", "SOCIAL WORK",
        "ARTS-INFORMATION TECHNOLOGY", "MUSIC", "DANCE", "DRAMA & THEATRE", "VISUAL ARTS",
        "VISUAL & TECHNOLOGICAL ARTS", "ART & DESIGN",
    ]),
    "commerce": (22, [
        "MANAGEMENT", "MANAGEMENT AND PUBLIC POLICY", "REAL ESTATE MANAGEMENT & VALUATION",
        "COMMERCE", "BUSINESS INFORMATION SYSTEMS (HONOURS) (BIS)",
        "ACCOUNTING INFORMATION SYSTEMS", "BANKING & INSURANCE",
    ]),
    "biological_science": (22, [
        "MEDICINE", "DENTAL SURGERY", "VETERINARY SCIENCE", "AGRICULTURAL TECHNOLOGY & MANAGEMENT",
        "AGRICULTURE", "AGRICULTURAL RESOURCE MANAGEMENT AND TECHNOLOGY", "AGRI BUSINESS MANAGEMENT",
        "GREEN TECHNOLOGY", "FOOD SCIENCE & NUTRITION", "FOOD SCIENCE & TECHNOLOGY",
        "AYURVEDA MEDICINE & SURGERY", "UNANI MEDICINE & SURGERY", "SIDDHA MEDICINE & SURGERY",
        "BIOLOGICAL SCIENCE", "APPLIED SCIENCES (BIO.SC)", "HEALTH PROMOTION", "NURSING", "PHARMACY",
        "MEDICAL LABORATORY SCIENCES", "RADIOGRAPHY", "PHYSIOTHERAPY",
        "BIOCHEMISTRY & MOLECULAR BIOLOGY", "FISHERIES & MARINE SCIENCES",
        "ENVIRONMENTAL CONSERVATION & MANAGEMENT", "ANIMAL SCIENCE & FISHERIES",
        "FOOD PRODUCTION & TECHNOLOGY MANAGEMENT", "ANIMAL PRODUCTION AND FOOD TECHNOLOGY",
        "EXPORT AGRICULTURE", "AQUATIC RESOURCES TECHNOLOGY", "OCCUPATIONAL THERAPY", "OPTOMETRY",
        "APPLIED CHEMISTRY", "AQUATIC BIORESOURCES", "URBAN BIORESOURCES",
        "MEDICAL IMAGING TECHNOLOGY", "SPEECH AND HEARING SCIENCES",
    ]),
    "physical_science": (25, [
        "ENGINEERING", "ENGINEERING (EM)", "ENGINEERING (TM)",
        "TRANSPORT MANAGEMENT & LOGISTICS ENGINEERING (TMLE)", "PHYSICAL SCIENCE",
        "COMPUTER SCIENCE", "APPLIED SCIENCES (PHY.SC)", "INDUSTRIAL STATISTICS & MATHEMATICAL FINANCE",
        "STATISTICS & OPERATIONS RESEARCH", "PHYSICAL SCIENCE -ICT", "ARTIFICIAL INTELLIGENCE",
        "ELECTRONICS AND COMPUTER SCIENCE", "DATA SCIENCE",
        "Electronic and Intelligent Systems Engineering",
    ]),
    "engineering_technology": (26, ["ENGINEERING TECHNOLOGY (ET)"]),
    "biosystems_technology": (27, ["BIOSYSTEMS TECHNOLOGY (BST)"]),
}

# Section 2.2.7 (page 81): ICT needs ICT, SFT and ET or BST.
ICT_TECH = ("INFORMATION COMMUNICATION TECHNOLOGY", 81, ["engineering_technology", "biosystems_technology"])

# "Could also seek admission" lists (sections 2.2.1-2.2.6).
ALSO = {
    "arts": (41, [
        "LAW", "ARCHITECTURE", "DESIGN", "FASHION DESIGN & PRODUCT DEVELOPMENT", "QUANTITY SURVEYING",
        "INFORMATION TECHNOLOGY (IT)", "URBAN INFORMATICS AND PLANNING",
        "INFORMATION AND COMMUNICATION TECHNOLOGY (ICT)", "MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL)",
        "INDUSTRIAL INFORMATION TECHNOLOGY", "PHYSICAL EDUCATION", "SPORTS SCIENCE & MANAGEMENT",
        "SPORTS SCIENCE", "INFORMATION TECHNOLOGY & MANAGEMENT", "TOURISM & HOSPITALITY MANAGEMENT",
        "INFORMATION SYSTEMS", "LANDSCAPE ARCHITECTURE", "TRANSLATION STUDIES", "FILM & TELEVISION STUDIES",
        "PROJECT MANAGEMENT", "FINANCIAL ENGINEERING", "GEOGRAPHICAL INFORMATION SCIENCE",
        "FINANCIAL MATHEMATICS AND INDUSTRIAL STATISTICS", "HUMAN RESOURCE DEVELOPMENT",
        "FINANCIAL ECONOMICS", "ENGLISH LANGUAGE & APPLIED LINGUISTICS",
        "CREATIVE MUSIC TECHNOLOGY & PRODUCTION", "PRIMARY EDUCATION", "GEOGRAPHICAL INFORMATION SYSTEMS",
    ]),
    "commerce": (48, [
        "LAW", "QUANTITY SURVEYING", "INFORMATION TECHNOLOGY (IT)", "ARCHITECTURE", "DESIGN",
        "FASHION DESIGN & PRODUCT DEVELOPMENT", "URBAN INFORMATICS AND PLANNING",
        "PEACE & CONFLICT RESOLUTION", "INFORMATION AND COMMUNICATION TECHNOLOGY (ICT)",
        "FACILITIES MANAGEMENT", "ENTREPRENEURSHIP AND MANAGEMENT", "INDUSTRIAL INFORMATION TECHNOLOGY",
        "MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL)", "PHYSICAL EDUCATION",
        "SPORTS SCIENCE & MANAGEMENT", "SPORTS SCIENCE", "HOSPITALITY, TOURISM AND EVENTS MANAGEMENT",
        "INFORMATION TECHNOLOGY & MANAGEMENT", "TOURISM & HOSPITALITY MANAGEMENT", "INFORMATION SYSTEMS",
        "LANDSCAPE ARCHITECTURE", "FILM & TELEVISION STUDIES", "PROJECT MANAGEMENT", "BUSINESS SCIENCE",
        "FINANCIAL ENGINEERING", "FINANCIAL MATHEMATICS AND INDUSTRIAL STATISTICS",
        "HUMAN RESOURCE DEVELOPMENT", "FINANCIAL ECONOMICS", "ENGLISH LANGUAGE & APPLIED LINGUISTICS",
        "CREATIVE MUSIC TECHNOLOGY & PRODUCTION", "PRIMARY EDUCATION",
    ]),
    "biological_science": (66, [
        "LAW", "ARCHITECTURE", "DESIGN", "FASHION DESIGN & PRODUCT DEVELOPMENT",
        "INFORMATION TECHNOLOGY (IT)", "URBAN INFORMATICS AND PLANNING", "PEACE & CONFLICT RESOLUTION",
        "INFORMATION AND COMMUNICATION TECHNOLOGY (ICT)", "SCIENCE AND TECHNOLOGY",
        "COMPUTER SCIENCE & TECHNOLOGY", "ENTREPRENEURSHIP AND MANAGEMENT",
        "INDUSTRIAL INFORMATION TECHNOLOGY", "MINERAL RESOURCES AND TECHNOLOGY",
        "MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL)", "PHYSICAL EDUCATION",
        "SPORTS SCIENCE & MANAGEMENT", "SPORTS SCIENCE", "HOSPITALITY, TOURISM AND EVENTS MANAGEMENT",
        "INFORMATION TECHNOLOGY & MANAGEMENT", "TOURISM & HOSPITALITY MANAGEMENT", "INFORMATION SYSTEMS",
        "LANDSCAPE ARCHITECTURE", "FILM & TELEVISION STUDIES", "PROJECT MANAGEMENT",
        "MARINE AND FRESHWATER SCIENCES", "GEOGRAPHICAL INFORMATION SCIENCE",
        "HUMAN RESOURCE DEVELOPMENT", "ENGLISH LANGUAGE & APPLIED LINGUISTICS",
        "CREATIVE MUSIC TECHNOLOGY & PRODUCTION", "PLANTATION MANAGEMENT AND TECHNOLOGY",
        "PRIMARY EDUCATION", "POLYMER SCIENCE AND INDUSTRIAL MANAGEMENT",
        "GEOGRAPHICAL INFORMATION SYSTEMS",
    ]),
    "physical_science": (76, [
        "QUANTITY SURVEYING", "ARCHITECTURE", "DESIGN", "FASHION DESIGN & PRODUCT DEVELOPMENT", "LAW",
        "SURVEYING SCIENCE", "INFORMATION TECHNOLOGY (IT)", "URBAN INFORMATICS AND PLANNING",
        "PEACE & CONFLICT RESOLUTION", "INFORMATION AND COMMUNICATION TECHNOLOGY (ICT)",
        "FACILITIES MANAGEMENT", "SCIENCE AND TECHNOLOGY", "COMPUTER SCIENCE & TECHNOLOGY",
        "ENTREPRENEURSHIP AND MANAGEMENT", "PHYSIOTHERAPY", "INDUSTRIAL INFORMATION TECHNOLOGY",
        "MINERAL RESOURCES AND TECHNOLOGY", "PHYSICAL EDUCATION", "SPORTS SCIENCE & MANAGEMENT",
        "SPORTS SCIENCE", "MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL)",
        "HOSPITALITY, TOURISM AND EVENTS MANAGEMENT", "INFORMATION TECHNOLOGY & MANAGEMENT",
        "TOURISM & HOSPITALITY MANAGEMENT", "INFORMATION SYSTEMS", "LANDSCAPE ARCHITECTURE",
        "SOFTWARE ENGINEERING", "FILM & TELEVISION STUDIES", "MARINE AND FRESHWATER SCIENCES",
        "BUSINESS SCIENCE", "GEOGRAPHICAL INFORMATION SCIENCE",
        "FINANCIAL MATHEMATICS AND INDUSTRIAL STATISTICS", "HUMAN RESOURCE DEVELOPMENT",
        "APPLIED CHEMISTRY", "ENGLISH LANGUAGE & APPLIED LINGUISTICS",
        "CREATIVE MUSIC TECHNOLOGY & PRODUCTION", "PLANTATION MANAGEMENT AND TECHNOLOGY",
        "PRIMARY EDUCATION", "POLYMER SCIENCE AND INDUSTRIAL MANAGEMENT",
        "GEOGRAPHICAL INFORMATION SYSTEMS",
    ]),
    "engineering_technology": (78, [
        "INFORMATION TECHNOLOGY (IT)", "PEACE & CONFLICT RESOLUTION",
        "INFORMATION AND COMMUNICATION TECHNOLOGY (ICT)", "SPORTS SCIENCE & MANAGEMENT", "SPORTS SCIENCE",
        "PHYSICAL EDUCATION", "FASHION DESIGN & PRODUCT DEVELOPMENT", "DESIGN",
        "INDUSTRIAL INFORMATION TECHNOLOGY", "MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL)",
        "FILM & TELEVISION STUDIES", "PROJECT MANAGEMENT", "TEACHING ENGLISH AS A SECOND LANGUAGE (TESL)",
        "HUMAN RESOURCE DEVELOPMENT", "ENGLISH LANGUAGE & APPLIED LINGUISTICS",
        "CREATIVE MUSIC TECHNOLOGY & PRODUCTION", "PRIMARY EDUCATION", "INFORMATION SYSTEMS",
    ]),
    "biosystems_technology": (80, [
        "INFORMATION TECHNOLOGY (IT)", "PEACE & CONFLICT RESOLUTION",
        "INFORMATION AND COMMUNICATION TECHNOLOGY (ICT)", "SPORTS SCIENCE & MANAGEMENT", "SPORTS SCIENCE",
        "PHYSICAL EDUCATION", "FASHION DESIGN & PRODUCT DEVELOPMENT", "DESIGN",
        "INDUSTRIAL INFORMATION TECHNOLOGY", "MANAGEMENT AND INFORMATION TECHNOLOGY (SEUSL)",
        "FILM & TELEVISION STUDIES", "PROJECT MANAGEMENT", "TEACHING ENGLISH AS A SECOND LANGUAGE (TESL)",
        "HUMAN RESOURCE DEVELOPMENT", "ENGLISH LANGUAGE & APPLIED LINGUISTICS",
        "CREATIVE MUSIC TECHNOLOGY & PRODUCTION", "PRIMARY EDUCATION", "INFORMATION SYSTEMS",
    ]),
}

# Courses split by stream in the cut-off PDF. Management Studies (TV) and
# Management and Information Technology (MIT) are also named in ALSO lists;
# the split entries replace those.
SPLIT = {
    "ARTS (SAB) - A [Arts Stream]": (20, ["arts"]),
    "ARTS (SAB) - B [Commerce Stream]": (48, ["commerce"]),
    "MANAGEMENT STUDIES (TV) - A [Commerce Stream]": (44, ["commerce"]),
    # 2.2.2.5: "any three subjects at the G.C.E. (Advanced Level) Examination".
    "MANAGEMENT STUDIES (TV) - B [Any subject combination]": (44, ALL),
    # 2.2.8.2: Biological Science or Physical Science subjects.
    "MANAGEMENT AND INFORMATION TECHNOLOGY (MIT) (BIO SCIENCE STREAM)": (83, ["biological_science"]),
    "MANAGEMENT AND INFORMATION TECHNOLOGY (MIT) (OTHER STREAM)": (83, ["physical_science"]),
    # 2.2.8.30: category A (Biological or Physical Science), category B (Commerce).
    "FOOD BUSINESS MANAGEMENT [Biological / Physical Science Stream]": (103, ["biological_science", "physical_science"]),
    "FOOD BUSINESS MANAGEMENT [Commerce Stream]": (103, ["commerce"]),
}


def build(course_names: list[str]) -> dict:
    streams: dict[str, set[str]] = {}
    pages: dict[str, set[int]] = {}

    def add(course: str, stream_ids: list[str], page: int) -> None:
        streams.setdefault(course, set()).update(stream_ids)
        pages.setdefault(course, set()).add(page)

    for stream, (page, courses) in HOME.items():
        for c in courses:
            add(c, [stream], page)
    add(ICT_TECH[0], ICT_TECH[2], ICT_TECH[1])
    for stream, (page, courses) in ALSO.items():
        for c in courses:
            add(c, [stream], page)
    for c, (page, ids) in SPLIT.items():
        streams[c] = set(ids)
        pages[c] = {page}

    known = set(course_names)
    unknown = sorted(set(streams) - known)
    missing = sorted(known - set(streams))
    if unknown or missing:
        sys.exit(f"names not in cut-offs: {unknown}\ncut-off courses without streams: {missing}")

    order = {s: i for i, s in enumerate(ALL)}
    return {
        "academic_year": "2025/2026",
        "source_url": HANDBOOK_URL,
        "checked_on": CHECKED_ON,
        "source_ids": ["ugc-handbook-2025-2026"],
        "note": "Which A/L streams may apply to each course (handbook sections 2.1 and 2.2). A/L subject requirements are not checked.",
        "streams": [{"id": s, "name": n} for s, n in STREAMS],
        "courses": [
            {
                "course": c,
                "streams": sorted(streams[c], key=order.__getitem__),
                "handbook_pages": sorted(pages[c]),
            }
            for c in sorted(streams)
        ],
    }


def main() -> None:
    with open(CUTOFFS, encoding="utf-8") as f:
        names = sorted({c["course"] for c in json.load(f)["courses"]})
    data = build(names)
    lines = [json.dumps({k: v for k, v in data.items() if k != "courses"}, ensure_ascii=False, indent=2)[:-2] + ","]
    lines.append('  "courses": [')
    rows = [
        "    " + json.dumps(c, ensure_ascii=False, separators=(",", ":"))
        for c in data["courses"]
    ]
    lines.append(",\n".join(rows))
    lines.append("  ]\n}\n")
    with open(OUT, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines))
    print(f"wrote {OUT}: {len(data['courses'])} courses")


if __name__ == "__main__":
    main()
