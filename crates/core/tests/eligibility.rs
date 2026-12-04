//! Behaviour cases from docs/cases/eligibility.md (IDs in test names).

use unipath_core::eligibility::{
    CheckResult, CourseCutoffs, CourseError, Cutoff, District, Label, Outcome, SelectionBasis,
    UnknownDistrict, ZScore, ZScoreError, check, check_all, format_ten_thousandths,
};

fn z(s: &str) -> ZScore {
    ZScore::parse(s).unwrap_or_else(|e| panic!("{s:?} should parse: {e:?}"))
}

fn min(s: &str) -> Cutoff {
    Cutoff::Minimum(z(s))
}

/// A row where every district has `fill`, with some districts overridden.
fn row(fill: Cutoff, overrides: &[(District, Cutoff)]) -> [Cutoff; 25] {
    let mut cells = [fill; 25];
    for &(d, c) in overrides {
        cells[d as usize] = c;
    }
    cells
}

fn course(name: &str, merit: bool, aptitude: bool, cells: [Cutoff; 25]) -> CourseCutoffs {
    CourseCutoffs::new(name, "Test University", merit, aptitude, cells).expect("valid course")
}

/// Medicine, University of Colombo: Colombo 2.2721, Mannar NQC.
fn medicine_uoc() -> CourseCutoffs {
    course(
        "MEDICINE",
        false,
        false,
        row(
            min("2.3000"),
            &[
                (District::Colombo, min("2.2721")),
                (District::Mannar, Cutoff::Nqc),
            ],
        ),
    )
}

/// Landscape Architecture, Moratuwa: Colombo -0.1033, Puttalam NQC, aptitude test.
fn landscape() -> CourseCutoffs {
    course(
        "LANDSCAPE ARCHITECTURE",
        false,
        true,
        row(
            min("0.3000"),
            &[
                (District::Colombo, min("-0.1033")),
                (District::Puttalam, Cutoff::Nqc),
            ],
        ),
    )
}

/// Architecture, Moratuwa: Colombo 0.9680, Mannar NQC, aptitude test.
fn architecture() -> CourseCutoffs {
    course(
        "ARCHITECTURE",
        false,
        true,
        row(
            min("0.8100"),
            &[
                (District::Colombo, min("0.9680")),
                (District::Mannar, Cutoff::Nqc),
            ],
        ),
    )
}

fn arts_uoc() -> CourseCutoffs {
    course("ARTS", true, false, row(min("1.6989"), &[]))
}

fn mass_media() -> CourseCutoffs {
    course(
        "ARTS (SP) / MASS MEDIA",
        true,
        true,
        row(min("1.1653"), &[]),
    )
}

fn outcome(c: &CourseCutoffs, d: District, s: &str) -> Outcome {
    check(c, d, z(s)).outcome
}

const fn meets(margin: u32) -> Outcome {
    Outcome::MeetsLastCutoff { margin }
}

const fn below(gap: u32) -> Outcome {
    Outcome::BelowLastCutoff { gap }
}

// ---------- A. Z-score input ----------

#[test]
fn a1_parses_four_decimals() {
    assert_eq!(z("2.2721").ten_thousandths(), 22721);
}

#[test]
fn a2_trims_surrounding_spaces() {
    assert_eq!(z(" 2.2721 ").ten_thousandths(), 22721);
}

#[test]
fn a3_limits_are_inclusive() {
    assert_eq!(z("5").ten_thousandths(), 50_000);
    assert_eq!(z("5.0000").ten_thousandths(), 50_000);
    assert_eq!(z("-5").ten_thousandths(), -50_000);
    assert_eq!(z("5"), ZScore::MAX);
    assert_eq!(z("-5"), ZScore::MIN);
}

#[test]
fn a4_out_of_range() {
    for s in ["5.0001", "-5.0001", "12", "99999999999999999999"] {
        assert_eq!(ZScore::parse(s), Err(ZScoreError::OutOfRange), "{s}");
    }
    assert_eq!(
        ZScore::from_ten_thousandths(50_001),
        Err(ZScoreError::OutOfRange)
    );
    assert_eq!(
        ZScore::from_ten_thousandths(-50_000).map(ZScore::ten_thousandths),
        Ok(-50_000)
    );
}

#[test]
fn a5_more_than_four_decimals() {
    assert_eq!(ZScore::parse("2.27215"), Err(ZScoreError::TooManyDecimals));
}

#[test]
fn a6_short_decimals_and_missing_whole_part() {
    assert_eq!(z("1.5").ten_thousandths(), 15_000);
    assert_eq!(z("-.5").ten_thousandths(), -5_000);
    assert_eq!(z("0.50").ten_thousandths(), 5_000);
}

#[test]
fn a7_not_a_number() {
    for s in [
        "", " ", "abc", "NaN", "inf", "1e2", "2,27", "--1", "1.2.3", "+1", "1.", ".", "-", "1 2",
    ] {
        assert_eq!(ZScore::parse(s), Err(ZScoreError::NotANumber), "{s:?}");
    }
}

#[test]
fn a8_no_negative_zero() {
    assert_eq!(z("-0").ten_thousandths(), 0);
    assert_eq!(z("-0.0000").ten_thousandths(), 0);
    assert_eq!(z("-0.0000").to_string(), "0.0000");
}

#[test]
fn a9_formatting() {
    assert_eq!(format_ten_thousandths(22721), "2.2721");
    assert_eq!(format_ten_thousandths(21), "0.0021");
    assert_eq!(format_ten_thousandths(-1033), "-0.1033");
    assert_eq!(format_ten_thousandths(0), "0.0000");
    assert_eq!(format_ten_thousandths(-50_000), "-5.0000");
    assert_eq!(z("1.5").to_string(), "1.5000");
}

// ---------- B. District ----------

#[test]
fn b1_all_25_ugc_districts_round_trip() {
    assert_eq!(District::ALL.len(), 25);
    for d in District::ALL {
        assert_eq!(d.name().parse::<District>(), Ok(d));
    }
    assert_eq!(
        "Nuwara Eliya".parse::<District>(),
        Ok(District::NuwaraEliya)
    );
    assert_eq!(District::ALL[0], District::Colombo);
    assert_eq!(District::ALL[24], District::Ratnapura);
}

#[test]
fn b2_unknown_district() {
    for s in ["Colombo 7", "", "colombo"] {
        assert_eq!(
            s.parse::<District>(),
            Err(UnknownDistrict(s.to_string())),
            "{s:?}"
        );
    }
}

// ---------- C. One course, one district ----------

#[test]
fn c1_tie_counts_as_meeting() {
    assert_eq!(
        outcome(&medicine_uoc(), District::Colombo, "2.2721"),
        meets(0)
    );
}

#[test]
fn c2_just_above() {
    assert_eq!(
        outcome(&medicine_uoc(), District::Colombo, "2.2722"),
        meets(1)
    );
}

#[test]
fn c3_below_with_exact_gap() {
    assert_eq!(
        outcome(&medicine_uoc(), District::Colombo, "2.2700"),
        below(21)
    );
}

#[test]
fn c4_well_above() {
    assert_eq!(
        outcome(&medicine_uoc(), District::Colombo, "3.0000"),
        meets(7279)
    );
}

#[test]
fn c5_nqc_never_meets() {
    let r = check(&medicine_uoc(), District::Mannar, z("5"));
    assert_eq!(r.outcome, Outcome::NoCutoffPublished);
    assert_eq!(r.label(), Label::NoCutoffPublished);
}

#[test]
fn c6_nqc_is_not_below() {
    assert_eq!(
        outcome(&medicine_uoc(), District::Mannar, "-5"),
        Outcome::NoCutoffPublished
    );
}

#[test]
fn c7_negative_cutoff_tie() {
    assert_eq!(
        outcome(&landscape(), District::Colombo, "-0.1033"),
        meets(0)
    );
}

#[test]
fn c8_negative_cutoff_below() {
    assert_eq!(
        outcome(&landscape(), District::Colombo, "-0.2000"),
        below(967)
    );
}

#[test]
fn c9_nqc_on_aptitude_course() {
    assert_eq!(
        outcome(&landscape(), District::Puttalam, "0.5"),
        Outcome::NoCutoffPublished
    );
}

#[test]
fn c10_c11_c12_zero_is_a_number_and_nqc_is_not_zero() {
    let c = course(
        "ZERO TEST",
        false,
        false,
        row(min("0"), &[(District::Mannar, Cutoff::Nqc)]),
    );
    assert_eq!(outcome(&c, District::Colombo, "0.0000"), meets(0));
    assert_eq!(outcome(&c, District::Colombo, "-0.0001"), below(1));
    assert_eq!(
        outcome(&c, District::Mannar, "0.0000"),
        Outcome::NoCutoffPublished
    );
}

#[test]
fn c_district_minimum_label() {
    let r = check(&medicine_uoc(), District::Colombo, z("2.2721"));
    assert_eq!(r.label(), Label::MeetsLastCutoff);
    assert_eq!(
        check(&medicine_uoc(), District::Colombo, z("2.27")).label(),
        Label::BelowLastCutoff
    );
}

// ---------- D. All-island merit ----------

#[test]
fn d1_all_island_merit_from_any_district() {
    let r = check(&arts_uoc(), District::Mannar, z("1.6989"));
    assert_eq!(r.outcome, meets(0));
    assert_eq!(r.basis, SelectionBasis::AllIslandMerit);
}

#[test]
fn d2_all_island_merit_below() {
    let r = check(&arts_uoc(), District::Colombo, z("1.6988"));
    assert_eq!(r.outcome, below(1));
    assert_eq!(r.basis, SelectionBasis::AllIslandMerit);
}

#[test]
fn d3_district_quota_basis() {
    let r = check(&medicine_uoc(), District::Colombo, z("2.2721"));
    assert_eq!(r.basis, SelectionBasis::DistrictMinimum);
}

#[test]
fn d4_inconsistent_all_island_row_rejected() {
    let cells = row(min("1.6989"), &[(District::Kandy, min("1.5000"))]);
    assert_eq!(
        CourseCutoffs::new("ARTS", "Test University", true, false, cells),
        Err(CourseError::InconsistentAllIslandCutoff)
    );
    let with_nqc = row(min("1.6989"), &[(District::Kandy, Cutoff::Nqc)]);
    assert_eq!(
        CourseCutoffs::new("ARTS", "Test University", true, false, with_nqc),
        Err(CourseError::InconsistentAllIslandCutoff)
    );
    // The same differences are fine without the all-island flag.
    assert!(CourseCutoffs::new("ARTS", "Test University", false, false, cells).is_ok());
}

// ---------- E. Aptitude test ----------

#[test]
fn e1_meets_but_conditional_on_aptitude() {
    let r = check(&architecture(), District::Colombo, z("1.0000"));
    assert_eq!(r.outcome, meets(320));
    assert!(r.aptitude_test_required);
    assert_eq!(r.label(), Label::ConditionalOnAptitudeTest);
}

#[test]
fn e2_below_keeps_aptitude_flag() {
    let r = check(&architecture(), District::Colombo, z("0.9000"));
    assert_eq!(r.outcome, below(680));
    assert!(r.aptitude_test_required);
    assert_eq!(r.label(), Label::BelowLastCutoff);
}

#[test]
fn e3_nqc_keeps_aptitude_flag() {
    let r = check(&architecture(), District::Mannar, z("2"));
    assert_eq!(r.outcome, Outcome::NoCutoffPublished);
    assert!(r.aptitude_test_required);
    assert_eq!(r.label(), Label::NoCutoffPublished);
}

#[test]
fn e4_both_flags() {
    let r = check(&mass_media(), District::Jaffna, z("1.2000"));
    assert_eq!(r.outcome, meets(347));
    assert_eq!(r.basis, SelectionBasis::AllIslandMerit);
    assert_eq!(r.label(), Label::ConditionalOnAptitudeTest);
}

#[test]
fn e5_no_aptitude_flag_without_test() {
    assert!(!check(&medicine_uoc(), District::Colombo, z("3")).aptitude_test_required);
}

#[test]
fn e_aptitude_course_never_plain_meets() {
    for c in [architecture(), landscape(), mass_media()] {
        for d in District::ALL {
            for s in ["-5", "0", "1", "5"] {
                assert_ne!(check(&c, d, z(s)).label(), Label::MeetsLastCutoff);
            }
        }
    }
}

// ---------- F. Whole list ----------

#[test]
fn f1_one_result_per_course_in_order() {
    let courses = vec![
        medicine_uoc(),
        landscape(),
        arts_uoc(),
        architecture(),
        mass_media(),
    ];
    let results = check_all(&courses, District::Colombo, z("1.0000"));
    assert_eq!(results.len(), courses.len());
    let expected: Vec<CheckResult> = courses
        .iter()
        .map(|c| check(c, District::Colombo, z("1.0000")))
        .collect();
    assert_eq!(results, expected);
}

#[test]
fn f2_deterministic() {
    let courses = vec![medicine_uoc(), arts_uoc()];
    assert_eq!(
        check_all(&courses, District::Kandy, z("1.7")),
        check_all(&courses, District::Kandy, z("1.7"))
    );
}

#[test]
fn f3_subject_rules_not_checked_yet() {
    for r in check_all(&[medicine_uoc(), arts_uoc()], District::Galle, z("2")) {
        assert!(!r.subject_rules_checked);
    }
}

#[test]
fn course_accessors() {
    let c = medicine_uoc();
    assert_eq!(c.course(), "MEDICINE");
    assert_eq!(c.university(), "Test University");
    assert!(!c.all_island_merit());
    assert!(!c.aptitude_test());
    assert_eq!(c.cutoff(District::Mannar), Cutoff::Nqc);
    assert_eq!(c.cutoff(District::Colombo), min("2.2721"));
}
