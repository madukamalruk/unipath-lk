//! Display text helpers shared by the app and the static page generator.

/// Abbreviations the UGC prints in capitals that should stay that way.
const KEEP_UPPER: [&str; 14] = [
    "TM", "EM", "IT", "ICT", "SAB", "SP", "TV", "BST", "BIS", "MIT", "SEUSL", "TESL", "TMLE", "ET",
];
const SMALL_WORDS: [&str; 5] = ["and", "of", "as", "a", "the"];

/// The UGC lists course names in capitals; this makes them easier to scan.
/// Names that already contain lower-case letters are left as they are.
pub fn course_title(raw: &str) -> String {
    let mut out = Vec::new();
    let mut previous = "";
    for (i, word) in raw.split(' ').enumerate() {
        let letters: String = word.chars().filter(|c| c.is_alphabetic()).collect();
        let shown =
            if word.chars().any(char::is_lowercase) || KEEP_UPPER.contains(&letters.as_str()) {
                word.to_string()
            } else if previous == "-" && letters.len() == 1 {
                // The "- A" / "- B" variants of a split course.
                word.to_string()
            } else if i > 0 && SMALL_WORDS.contains(&word.to_lowercase().as_str()) {
                word.to_lowercase()
            } else {
                capitalise_parts(word)
            };
        out.push(shown);
        previous = word;
    }
    out.join(" ")
}

/// Upper-cases the first letter after every non-letter: "BIO.SC" -> "Bio.Sc".
fn capitalise_parts(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut start = true;
    for c in word.chars() {
        if c.is_alphabetic() {
            if start {
                out.extend(c.to_uppercase());
            } else {
                out.extend(c.to_lowercase());
            }
            start = false;
        } else {
            out.push(c);
            start = true;
        }
    }
    out
}

/// The "Past intakes" section of a course's static page. Past cut-offs live
/// only there, so the app bundle carries one intake.
pub fn course_history_path(course: &str, university: &str) -> String {
    format!("/courses/{}/#history", course_slug(course, university))
}

/// URL path segment for one course–university row, for example
/// "engineering-university-of-moratuwa". ASCII letters and digits only, words
/// joined by single hyphens, so it never needs escaping.
pub fn course_slug(course: &str, university: &str) -> String {
    let mut out = String::new();
    for word in format!("{course} {university}")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if !out.is_empty() {
            out.push('-');
        }
        out.push_str(&word.to_ascii_lowercase());
    }
    out
}

/// "2026-12-05" -> "05 Dec 2026". Anything else is returned unchanged.
pub fn long_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = iso.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return iso.to_string();
    };
    match m.parse::<usize>() {
        Ok(m @ 1..=12) if y.len() == 4 && d.len() == 2 => format!("{d} {} {y}", MONTHS[m - 1]),
        _ => iso.to_string(),
    }
}

/// Where data errors are reported: the project's public issue tracker.
pub const ISSUES_URL: &str = "https://github.com/madukamalruk/unipath-lk/issues/new";

/// Bytes outside `A-Z a-z 0-9 - . _ ~` become `%XX`.
pub fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A new-issue link with the page filled in. It never carries what the
/// student typed: the body asks them to leave personal details out.
pub fn report_url(about: &str) -> String {
    let title = format!("Data error: {about}");
    let body = format!(
        "Page: {about}\n\nWhat is wrong:\n\nWhere the right figure or rule is published (link):\n\nPlease do not include your Z-score, results or other personal details."
    );
    format!(
        "{ISSUES_URL}?title={}&body={}",
        percent_encode(&title),
        percent_encode(&body)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_link_is_a_prefilled_issue_without_personal_data() {
        let url = report_url("Medicine, University of Colombo");
        assert!(url.starts_with("https://github.com/madukamalruk/unipath-lk/issues/new?title=Data%20error%3A%20Medicine%2C%20University%20of%20Colombo&body="));
        assert!(!url.contains(' ') && !url.contains('\n') && !url.contains('#'));
        assert!(url.contains("Please%20do%20not%20include%20your%20Z-score"));
    }

    #[test]
    fn t1_course_names_read_as_title_case() {
        let cases = [
            ("ENGINEERING (TM)", "Engineering (TM)"),
            ("INFORMATION TECHNOLOGY (IT)", "Information Technology (IT)"),
            (
                "ARTS (SAB) - B [Commerce Stream]",
                "Arts (SAB) - B [Commerce Stream]",
            ),
            ("APPLIED SCIENCES (BIO.SC)", "Applied Sciences (Bio.Sc)"),
            ("ARTS-INFORMATION TECHNOLOGY", "Arts-Information Technology"),
            (
                "TEACHING ENGLISH AS A SECOND LANGUAGE (TESL)",
                "Teaching English as a Second Language (TESL)",
            ),
            (
                "MANAGEMENT AND INFORMATION TECHNOLOGY (MIT) (BIO SCIENCE STREAM)",
                "Management and Information Technology (MIT) (Bio Science Stream)",
            ),
            ("PHYSICAL SCIENCE -ICT", "Physical Science -ICT"),
            ("ART & DESIGN", "Art & Design"),
            (
                "Electronic and Intelligent Systems Engineering",
                "Electronic and Intelligent Systems Engineering",
            ),
        ];
        for (raw, want) in cases {
            assert_eq!(course_title(raw), want, "{raw}");
        }
    }

    #[test]
    fn t3_course_slugs_are_stable_ascii_paths() {
        assert_eq!(
            course_slug("ENGINEERING", "University of Moratuwa"),
            "engineering-university-of-moratuwa"
        );
        assert_eq!(
            course_slug(
                "ARTS (SAB) - B [Commerce Stream]",
                "Sabaragamuwa University of Sri Lanka"
            ),
            "arts-sab-b-commerce-stream-sabaragamuwa-university-of-sri-lanka"
        );
        assert_eq!(
            course_slug("FOOD SCIENCE & NUTRITION", "Wayamba  University"),
            "food-science-nutrition-wayamba-university"
        );
        assert_eq!(
            course_slug("APPLIED SCIENCES (BIO.SC)", "U"),
            "applied-sciences-bio-sc-u"
        );
    }

    #[test]
    fn t4_past_intakes_link_to_the_course_page_section() {
        assert_eq!(
            course_history_path("ENGINEERING", "University of Moratuwa"),
            "/courses/engineering-university-of-moratuwa/#history"
        );
    }

    #[test]
    fn t2_dates_read_as_day_month_year() {
        assert_eq!(long_date("2026-12-05"), "05 Dec 2026");
        assert_eq!(long_date("2026-07-31"), "31 Jul 2026");
        assert_eq!(long_date("bad"), "bad");
    }
}
