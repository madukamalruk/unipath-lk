//! Study guide, offline mode: ready questions answered only from our rules and
//! the curated data, so the same inputs always give the same answer. No I/O.

use crate::eligibility::format_ten_thousandths;
use crate::text::long_date;

/// Shown under every guide answer, offline and online.
pub const DISCLAIMER: &str =
    "Historical 2025/26 facts — not a prediction. Verify official sources.";

/// How many below-cut-off courses the gap answer lists.
const GAP_LIST: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    Nqc,
    SmallestGap,
    Retake,
    PrivateCost,
}

impl Question {
    pub const ALL: [Question; 4] = [
        Question::Nqc,
        Question::SmallestGap,
        Question::Retake,
        Question::PrivateCost,
    ];

    pub fn text(self) -> &'static str {
        match self {
            Question::Nqc => "What does NQC mean?",
            Question::SmallestGap => "Which courses did I miss by the smallest gap?",
            Question::Retake => "Is retaking A/L worth it for me?",
            Question::PrivateCost => "What will a private route cost?",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub lines: Vec<String>,
    pub links: Vec<Link>,
}

/// One course whose 2025/26 minimum was above the student's Z-score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BelowCourse {
    pub course: String,
    pub university: String,
    /// Gap in ten-thousandths of a Z-score.
    pub gap: u32,
}

/// One private programme's published fee, or `None` when the provider publishes none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fee {
    pub programme: String,
    pub provider: String,
    pub summary: Option<String>,
    pub source_url: String,
    pub checked_on: String,
}

/// Everything the offline guide may use. The app fills it from the curated data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// The UGC cut-off PDF.
    pub cutoff_source: Link,
    /// The UGC student handbook.
    pub handbook: Link,
    /// `None` until the student has entered a stream, district and Z-score.
    pub below: Option<Vec<BelowCourse>>,
    pub private_fees: Vec<Fee>,
}

pub fn answer(q: Question, f: &Facts) -> Answer {
    match q {
        Question::Nqc => nqc(&f.cutoff_source),
        Question::SmallestGap => smallest_gaps(f.below.as_deref(), &f.cutoff_source),
        Question::Retake => retake(&f.handbook),
        Question::PrivateCost => private_cost(&f.private_fees),
    }
}

fn nqc(source: &Link) -> Answer {
    Answer {
        lines: vec![
            "NQC means \"No Qualified Candidates\": no student from that district was selected for the course in the 2025/26 intake, so there is no minimum Z-score to compare with. It is not a pass and not a fail.".into(),
            "The UGC gives three possible reasons: the district quota was already filled by students from that district; the university's places were filled by higher Z-scores from other districts; or no student from the district met the minimum requirements.".into(),
        ],
        links: vec![source.clone()],
    }
}

fn smallest_gaps(below: Option<&[BelowCourse]>, source: &Link) -> Answer {
    let Some(below) = below else {
        return Answer {
            lines: vec![
                "Enter your stream, district and Z-score in the Z-score checker first. This answer uses them on this device only.".into(),
            ],
            links: vec![],
        };
    };
    if below.is_empty() {
        return Answer {
            lines: vec![
                "None: your Z-score is not below the 2025/26 minimum of any course open to your stream in your district.".into(),
            ],
            links: vec![source.clone()],
        };
    }
    let mut sorted: Vec<&BelowCourse> = below.iter().collect();
    // A total order, so the unstable (smaller) sort is still deterministic.
    sorted.sort_unstable_by(|a, b| {
        (a.gap, &a.course, &a.university).cmp(&(b.gap, &b.course, &b.university))
    });
    let mut lines = vec![format!(
        "Of {} courses below last intake's minimum, the closest are:",
        below.len()
    )];
    lines.extend(sorted.iter().take(GAP_LIST).map(|c| {
        format!(
            "{} at {}: below by {}",
            c.course,
            c.university,
            format_ten_thousandths(c.gap as i32)
        )
    }));
    lines.push("This year's minimums will be different; a small gap is not a promise either way. Alternative routes shows options that do not depend on the cut-off.".into());
    Answer {
        lines,
        links: vec![source.clone()],
    }
}

fn retake(handbook: &Link) -> Answer {
    Answer {
        lines: vec![
            "For free state university admission the UGC counts at most three G.C.E. (A/L) sittings. Sitting a fourth time cancels eligibility on all your results, earlier ones included (handbook section 1.7).".into(),
            "Students who already registered as internal students in a state university, or another free full-time degree or 3-year diploma, are not eligible again.".into(),
            "You also need at least 30% in the Common General Paper within those three sittings (section 1.2).".into(),
            "Whether it is worth it depends on your attempts, the months you would wait and the costs. Retake aid compares waiting with starting a route now, using your own figures.".into(),
        ],
        links: vec![handbook.clone()],
    }
}

fn private_cost(fees: &[Fee]) -> Answer {
    if fees.is_empty() {
        return Answer {
            lines: vec!["No private programmes are in our data yet.".into()],
            links: vec![],
        };
    }
    let published: Vec<&Fee> = fees.iter().filter(|f| f.summary.is_some()).collect();
    let unverified = fees.len() - published.len();
    let mut lines = vec![format!(
        "{} of {} private programmes in our data publish a fee:",
        published.len(),
        fees.len()
    )];
    lines.extend(published.iter().map(|f| {
        format!(
            "{} ({}): {} (checked {})",
            f.programme,
            f.provider,
            f.summary.as_deref().unwrap_or_default(),
            long_date(&f.checked_on)
        )
    }));
    if unverified > 0 {
        lines.push(format!(
            "{unverified}: fees unverified. The provider does not publish them; ask the provider."
        ));
    }
    lines.push("A monthly figure depends on travel, living costs and how fees are paid. Cash flow works it out month by month with your own figures.".into());
    Answer {
        lines,
        links: published
            .iter()
            .map(|f| Link {
                label: f.programme.clone(),
                url: f.source_url.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(label: &str) -> Link {
        Link {
            label: label.into(),
            url: format!("https://example.org/{label}"),
        }
    }

    fn facts() -> Facts {
        Facts {
            cutoff_source: link("ugc-pdf"),
            handbook: link("handbook"),
            below: None,
            private_fees: vec![],
        }
    }

    fn below(course: &str, gap: u32) -> BelowCourse {
        BelowCourse {
            course: course.into(),
            university: "University of Colombo".into(),
            gap,
        }
    }

    fn fee(name: &str, summary: Option<&str>) -> Fee {
        Fee {
            programme: name.into(),
            provider: "SLIIT".into(),
            summary: summary.map(str::to_string),
            source_url: format!("https://example.org/{name}"),
            checked_on: "2026-12-08".into(),
        }
    }

    #[test]
    fn g1_nqc_is_neither_pass_nor_fail_and_cites_the_ugc_pdf() {
        let a = answer(Question::Nqc, &facts());
        let text = a.lines.join(" ");
        assert!(text.contains("not a pass and not a fail"));
        assert!(text.contains("quota"));
        assert_eq!(a.links, vec![link("ugc-pdf")]);
    }

    #[test]
    fn g2_gap_needs_a_profile_and_never_guesses() {
        let a = answer(Question::SmallestGap, &facts());
        assert!(a.lines[0].contains("Enter your stream"));
        assert!(a.links.is_empty());

        let f = Facts {
            below: Some(vec![]),
            ..facts()
        };
        let a = answer(Question::SmallestGap, &f);
        assert!(a.lines[0].starts_with("None"));
    }

    #[test]
    fn g3_gap_lists_the_three_smallest_in_order() {
        let f = Facts {
            below: Some(vec![
                below("Law", 900),
                below("Medicine", 152),
                below("Arts", 4000),
                below("Dental Surgery", 152),
            ]),
            ..facts()
        };
        let a = answer(Question::SmallestGap, &f);
        assert_eq!(
            a.lines[0],
            "Of 4 courses below last intake's minimum, the closest are:"
        );
        assert_eq!(
            a.lines[1],
            "Dental Surgery at University of Colombo: below by 0.0152"
        );
        assert_eq!(
            a.lines[2],
            "Medicine at University of Colombo: below by 0.0152"
        );
        assert_eq!(a.lines[3], "Law at University of Colombo: below by 0.0900");
        assert!(!a.lines.iter().any(|l| l.contains("Arts")));
        assert_eq!(a.links, vec![link("ugc-pdf")]);
    }

    #[test]
    fn g4_retake_states_the_handbook_limits_and_cites_it() {
        let a = answer(Question::Retake, &facts());
        let text = a.lines.join(" ");
        assert!(text.contains("three"));
        assert!(text.contains("section 1.7"));
        assert!(text.contains("30%"));
        assert_eq!(a.links, vec![link("handbook")]);
    }

    #[test]
    fn g5_private_fees_are_quoted_or_unverified_never_zero() {
        let f = Facts {
            private_fees: vec![
                fee("BSc IT", Some("Rs 300,000/semester")),
                fee("BEng", None),
                fee("LLB", None),
            ],
            ..facts()
        };
        let a = answer(Question::PrivateCost, &f);
        assert_eq!(
            a.lines[0],
            "1 of 3 private programmes in our data publish a fee:"
        );
        assert_eq!(
            a.lines[1],
            "BSc IT (SLIIT): Rs 300,000/semester (checked 08 Dec 2026)"
        );
        assert!(a.lines[2].starts_with("2: fees unverified"));
        assert!(!a.lines.iter().any(|l| l.contains("Rs 0")));
        assert_eq!(a.links.len(), 1);
        assert_eq!(a.links[0].url, "https://example.org/BSc IT");

        let empty = answer(Question::PrivateCost, &facts());
        assert!(empty.lines[0].starts_with("No private programmes"));
    }

    #[test]
    fn g6_every_question_has_text_and_an_answer() {
        for q in Question::ALL {
            assert!(q.text().ends_with('?'));
            assert!(!answer(q, &facts()).lines.is_empty());
        }
        assert!(DISCLAIMER.contains("not a prediction"));
    }
}
