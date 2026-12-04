//! Last intake's minimum Z-scores: does a student's Z-score meet them?
//!
//! Behaviour cases: `docs/cases/eligibility.md`. Z-scores are whole
//! ten-thousandths so every comparison and gap is exact.

use std::fmt;
use std::str::FromStr;

/// A Z-score in ten-thousandths (`2.2721` is `22721`), within -5..=5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ZScore(i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZScoreError {
    NotANumber,
    TooManyDecimals,
    OutOfRange,
}

impl ZScore {
    pub const MIN: ZScore = ZScore(-50_000);
    pub const MAX: ZScore = ZScore(50_000);

    /// Parses plain decimal text: optional `-`, digits, optional `.` and up to
    /// four digits. Exponents, `+`, commas, `NaN` and `inf` are rejected.
    pub fn parse(input: &str) -> Result<Self, ZScoreError> {
        let s = input.trim();
        let (negative, rest) = match s.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, s),
        };
        let (whole, frac) = match rest.split_once('.') {
            Some((whole, frac)) => (whole, frac),
            None => (rest, ""),
        };
        let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
        let has_point = rest.contains('.');
        if !digits(whole) || !digits(frac) || (whole.is_empty() && frac.is_empty()) {
            return Err(ZScoreError::NotANumber);
        }
        if has_point && frac.is_empty() {
            return Err(ZScoreError::NotANumber);
        }
        if frac.len() > 4 {
            return Err(ZScoreError::TooManyDecimals);
        }
        // Anything with two or more significant whole digits is at least 10.
        let whole = whole.trim_start_matches('0');
        if whole.len() > 1 {
            return Err(ZScoreError::OutOfRange);
        }
        let whole_value = whole
            .bytes()
            .fold(0i32, |acc, b| acc * 10 + i32::from(b - b'0'));
        let frac_value = frac
            .bytes()
            .chain(std::iter::repeat(b'0'))
            .take(4)
            .fold(0i32, |acc, b| acc * 10 + i32::from(b - b'0'));
        let magnitude = whole_value * 10_000 + frac_value;
        Self::from_ten_thousandths(if negative { -magnitude } else { magnitude })
    }

    pub fn from_ten_thousandths(value: i32) -> Result<Self, ZScoreError> {
        if (Self::MIN.0..=Self::MAX.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ZScoreError::OutOfRange)
        }
    }

    pub fn ten_thousandths(self) -> i32 {
        self.0
    }
}

/// Formats ten-thousandths with exactly four decimals: `-1033` is `"-0.1033"`.
pub fn format_ten_thousandths(value: i32) -> String {
    let sign = if value < 0 { "-" } else { "" };
    let magnitude = value.unsigned_abs();
    format!("{sign}{}.{:04}", magnitude / 10_000, magnitude % 10_000)
}

impl fmt::Display for ZScore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&format_ten_thousandths(self.0))
    }
}

macro_rules! districts {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        /// The 25 administrative districts, in the UGC's table order.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum District { $($variant),+ }

        impl District {
            pub const ALL: [District; 25] = [$(District::$variant),+];

            /// Name as the UGC prints it in title case, e.g. `"Nuwara Eliya"`.
            pub fn name(self) -> &'static str {
                match self { $(District::$variant => $name),+ }
            }
        }
    };
}

districts! {
    Colombo => "Colombo",
    Gampaha => "Gampaha",
    Kalutara => "Kalutara",
    Matale => "Matale",
    Kandy => "Kandy",
    NuwaraEliya => "Nuwara Eliya",
    Galle => "Galle",
    Matara => "Matara",
    Hambantota => "Hambantota",
    Jaffna => "Jaffna",
    Kilinochchi => "Kilinochchi",
    Mannar => "Mannar",
    Mullaitivu => "Mullaitivu",
    Vavuniya => "Vavuniya",
    Trincomalee => "Trincomalee",
    Batticaloa => "Batticaloa",
    Ampara => "Ampara",
    Puttalam => "Puttalam",
    Kurunegala => "Kurunegala",
    Anuradhapura => "Anuradhapura",
    Polonnaruwa => "Polonnaruwa",
    Badulla => "Badulla",
    Monaragala => "Monaragala",
    Kegalle => "Kegalle",
    Ratnapura => "Ratnapura",
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDistrict(pub String);

impl FromStr for District {
    type Err = UnknownDistrict;

    /// Exact UGC name only; the UI offers a fixed list.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        District::ALL
            .into_iter()
            .find(|d| d.name() == s)
            .ok_or_else(|| UnknownDistrict(s.to_string()))
    }
}

/// One cell of the cut-off table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cutoff {
    Minimum(ZScore),
    /// No Qualified Candidates: no one was selected from this district.
    Nqc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionBasis {
    DistrictMinimum,
    AllIslandMerit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CourseError {
    InconsistentAllIslandCutoff,
}

/// One course at one university, with last intake's minimum per district.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseCutoffs {
    course: String,
    university: String,
    all_island_merit: bool,
    aptitude_test: bool,
    cutoffs: [Cutoff; 25],
}

impl CourseCutoffs {
    /// `cutoffs` follows [`District::ALL`] order.
    /// An all-island-merit course has one cut-off for everyone, so every
    /// district must carry the same number (and none may be NQC).
    pub fn new(
        course: impl Into<String>,
        university: impl Into<String>,
        all_island_merit: bool,
        aptitude_test: bool,
        cutoffs: [Cutoff; 25],
    ) -> Result<Self, CourseError> {
        if all_island_merit
            && (matches!(cutoffs[0], Cutoff::Nqc) || cutoffs.iter().any(|c| *c != cutoffs[0]))
        {
            return Err(CourseError::InconsistentAllIslandCutoff);
        }
        Ok(Self {
            course: course.into(),
            university: university.into(),
            all_island_merit,
            aptitude_test,
            cutoffs,
        })
    }

    pub fn course(&self) -> &str {
        &self.course
    }

    pub fn university(&self) -> &str {
        &self.university
    }

    pub fn all_island_merit(&self) -> bool {
        self.all_island_merit
    }

    pub fn aptitude_test(&self) -> bool {
        self.aptitude_test
    }

    pub fn cutoff(&self, district: District) -> Cutoff {
        self.cutoffs[district as usize]
    }
}

/// Margin and gap are in ten-thousandths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    MeetsLastCutoff { margin: u32 },
    BelowLastCutoff { gap: u32 },
    NoCutoffPublished,
}

/// The single status the UI shows (with icon and text).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    MeetsLastCutoff,
    ConditionalOnAptitudeTest,
    BelowLastCutoff,
    NoCutoffPublished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckResult {
    pub outcome: Outcome,
    pub basis: SelectionBasis,
    pub aptitude_test_required: bool,
    /// Subject rules arrive in plan step 5; until then always `false`.
    pub subject_rules_checked: bool,
}

impl CheckResult {
    /// A course with an aptitude test never shows a plain "meets".
    pub fn label(&self) -> Label {
        match self.outcome {
            Outcome::MeetsLastCutoff { .. } if self.aptitude_test_required => {
                Label::ConditionalOnAptitudeTest
            }
            Outcome::MeetsLastCutoff { .. } => Label::MeetsLastCutoff,
            Outcome::BelowLastCutoff { .. } => Label::BelowLastCutoff,
            Outcome::NoCutoffPublished => Label::NoCutoffPublished,
        }
    }
}

/// Compares `z` with last intake's minimum for `district`.
pub fn check(course: &CourseCutoffs, district: District, z: ZScore) -> CheckResult {
    let outcome = match course.cutoff(district) {
        Cutoff::Nqc => Outcome::NoCutoffPublished,
        Cutoff::Minimum(minimum) => {
            // Both lie within -50_000..=50_000, so the difference fits easily.
            let diff = z.0 - minimum.0;
            if diff >= 0 {
                Outcome::MeetsLastCutoff {
                    margin: diff.unsigned_abs(),
                }
            } else {
                Outcome::BelowLastCutoff {
                    gap: diff.unsigned_abs(),
                }
            }
        }
    };
    CheckResult {
        outcome,
        basis: if course.all_island_merit {
            SelectionBasis::AllIslandMerit
        } else {
            SelectionBasis::DistrictMinimum
        },
        aptitude_test_required: course.aptitude_test,
        subject_rules_checked: false,
    }
}

/// [`check`] for every course, in input order.
pub fn check_all(courses: &[CourseCutoffs], district: District, z: ZScore) -> Vec<CheckResult> {
    courses.iter().map(|c| check(c, district, z)).collect()
}
