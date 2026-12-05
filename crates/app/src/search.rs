//! Course search: every course–university row, matched on its displayed
//! name and university, linking to its static page.

use unipath_core::eligibility::CourseCutoffs;
use unipath_core::text::{course_slug, course_title};

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub title: String,
    pub university: String,
    /// Path of the static course page, e.g. `/courses/x/`.
    pub href: String,
    haystack: String,
}

/// One entry per row, sorted by course title then university.
pub fn entries(courses: &[CourseCutoffs]) -> Vec<Entry> {
    let mut out: Vec<Entry> = courses
        .iter()
        .map(|c| {
            let title = course_title(c.course());
            Entry {
                haystack: format!("{} {} {}", title, c.course(), c.university()).to_lowercase(),
                href: format!("/courses/{}/", course_slug(c.course(), c.university())),
                university: c.university().to_string(),
                title,
            }
        })
        .collect();
    out.sort_by(|a, b| (&a.title, &a.university).cmp(&(&b.title, &b.university)));
    out
}

/// Entries containing every word of `query` (case ignored), at most `limit`,
/// plus how many matched in all. A blank query matches nothing.
pub fn find<'a>(entries: &'a [Entry], query: &str, limit: usize) -> (Vec<&'a Entry>, usize) {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return (Vec::new(), 0);
    }
    let all: Vec<&Entry> = entries
        .iter()
        .filter(|e| words.iter().all(|w| e.haystack.contains(w.as_str())))
        .collect();
    let total = all.len();
    (all.into_iter().take(limit).collect(), total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use unipath_core::eligibility::Cutoff;

    fn course(name: &str, uni: &str) -> CourseCutoffs {
        CourseCutoffs::new(name, uni, false, false, [Cutoff::Nqc; 25]).unwrap()
    }

    fn sample() -> Vec<Entry> {
        entries(&[
            course(
                "INFORMATION COMMUNICATION TECHNOLOGY",
                "University of Kelaniya",
            ),
            course("ENGINEERING", "University of Peradeniya"),
            course("ENGINEERING", "University of Moratuwa"),
            course("ARTS", "University of Colombo"),
        ])
    }

    #[test]
    fn s1_entries_sorted_with_page_links() {
        let e = sample();
        let names: Vec<(&str, &str)> = e
            .iter()
            .map(|e| (e.title.as_str(), e.university.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                ("Arts", "University of Colombo"),
                ("Engineering", "University of Moratuwa"),
                ("Engineering", "University of Peradeniya"),
                (
                    "Information Communication Technology",
                    "University of Kelaniya"
                ),
            ]
        );
        assert_eq!(e[1].href, "/courses/engineering-university-of-moratuwa/");
    }

    #[test]
    fn s2_every_word_must_match_case_ignored() {
        let e = sample();
        let (hits, n) = find(&e, "  engineering  MORATUWA ", 10);
        assert_eq!(n, 1);
        assert_eq!(hits[0].university, "University of Moratuwa");
        let (hits, n) = find(&e, "engin", 10);
        assert_eq!((hits.len(), n), (2, 2));
        assert_eq!(find(&e, "engineering kelaniya", 10).1, 0);
        assert_eq!(find(&e, "", 10).1, 0);
        assert_eq!(find(&e, "   ", 10).1, 0);
    }

    #[test]
    fn s3_limit_keeps_the_total() {
        let e = sample();
        let (hits, n) = find(&e, "university", 2);
        assert_eq!(hits.len(), 2);
        assert_eq!(n, 4);
    }
}
