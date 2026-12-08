//! Preference order helper rules based on UGC Student Handbook 2025/2026
//! Section 3.1 & Section 3.2 (strict top-down Uni-Code evaluation, up to 125
//! choices, no duplicate Uni-Codes, aptitude test and prerequisite checks).

use crate::eligibility::Outcome;
use crate::requirements::SubjectOutcome;

/// UGC Handbook 2025/26 Section 3.1(6) & (15): candidates may submit up to 125 Uni-Codes.
pub const MAX_UGC_PREFERENCES: usize = 125;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddError {
    Duplicate,
    LimitReached,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferenceCandidate {
    /// Internal key `Course · University`.
    pub key: String,
    pub uni_code: Option<String>,
    pub aptitude_test: bool,
    pub all_island_merit: bool,
    pub outcome: Option<Outcome>,
    pub subject: SubjectOutcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemWarning {
    SubjectRuleFailed,
    SubjectRuleUnknown,
    AptitudeTestRequired,
    AllIslandMerit,
    BelowLastCutoff { gap: u32 },
    NoCutoffPublished,
    DuplicateUniCode { code: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedEvaluation {
    /// 1-based UGC preference rank.
    pub rank: usize,
    pub key: String,
    pub uni_code: Option<String>,
    pub warnings: Vec<ItemWarning>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListWarning {
    OverLimit { count: usize, max: usize },
    AllChoicesBelowOrFail,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderSummary {
    pub items: Vec<RankedEvaluation>,
    pub list_warnings: Vec<ListWarning>,
}

/// Inserts a key at the end if not already present and under `MAX_UGC_PREFERENCES`.
pub fn add_key(list: &mut Vec<String>, key: String) -> Result<usize, AddError> {
    if list.iter().any(|k| k == &key) {
        return Err(AddError::Duplicate);
    }
    if list.len() >= MAX_UGC_PREFERENCES {
        return Err(AddError::LimitReached);
    }
    list.push(key);
    Ok(list.len() - 1)
}

/// Moves an item one slot up toward rank #1, returning the new index if moved.
pub fn move_up<T>(list: &mut [T], index: usize) -> Option<usize> {
    if index == 0 || index >= list.len() {
        return None;
    }
    list.swap(index - 1, index);
    Some(index - 1)
}

/// Moves an item one slot down away from rank #1, returning the new index if moved.
pub fn move_down<T>(list: &mut [T], index: usize) -> Option<usize> {
    if index + 1 >= list.len() {
        return None;
    }
    list.swap(index, index + 1);
    Some(index + 1)
}

/// Evaluates an ordered draft of preference candidates, attaching UGC rule warnings
/// without altering order or dropping any user choices.
pub fn evaluate_order(ordered: &[PreferenceCandidate]) -> OrderSummary {
    use std::collections::HashMap;

    let mut code_counts: HashMap<&str, usize> = HashMap::new();
    for item in ordered {
        if let Some(code) = &item.uni_code {
            *code_counts.entry(code.as_str()).or_insert(0) += 1;
        }
    }

    let mut items = Vec::with_capacity(ordered.len());
    let mut has_meeting_choice = false;

    for (idx, c) in ordered.iter().enumerate() {
        let mut warnings = Vec::new();
        match c.subject {
            SubjectOutcome::DoesNotMeet => warnings.push(ItemWarning::SubjectRuleFailed),
            SubjectOutcome::Unknown(_) => warnings.push(ItemWarning::SubjectRuleUnknown),
            SubjectOutcome::Meets => {}
        }
        if c.aptitude_test {
            warnings.push(ItemWarning::AptitudeTestRequired);
        }
        if c.all_island_merit {
            warnings.push(ItemWarning::AllIslandMerit);
        }
        match c.outcome {
            Some(Outcome::MeetsLastCutoff { .. }) => {
                if c.subject != SubjectOutcome::DoesNotMeet {
                    has_meeting_choice = true;
                }
            }
            Some(Outcome::BelowLastCutoff { gap }) => {
                warnings.push(ItemWarning::BelowLastCutoff { gap });
            }
            Some(Outcome::NoCutoffPublished) => {
                warnings.push(ItemWarning::NoCutoffPublished);
            }
            None => {}
        }
        if let Some(code) = &c.uni_code
            && code_counts.get(code.as_str()).copied().unwrap_or(0) > 1
        {
            warnings.push(ItemWarning::DuplicateUniCode { code: code.clone() });
        }

        items.push(RankedEvaluation {
            rank: idx + 1,
            key: c.key.clone(),
            uni_code: c.uni_code.clone(),
            warnings,
        });
    }

    let mut list_warnings = Vec::new();
    if ordered.len() > MAX_UGC_PREFERENCES {
        list_warnings.push(ListWarning::OverLimit {
            count: ordered.len(),
            max: MAX_UGC_PREFERENCES,
        });
    }
    if !ordered.is_empty() && ordered.iter().any(|c| c.outcome.is_some()) && !has_meeting_choice {
        list_warnings.push(ListWarning::AllChoicesBelowOrFail);
    }

    OrderSummary {
        items,
        list_warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::requirements::UnknownReason;

    fn sample_candidate(key: &str, uni_code: Option<&str>) -> PreferenceCandidate {
        PreferenceCandidate {
            key: key.to_string(),
            uni_code: uni_code.map(str::to_string),
            aptitude_test: false,
            all_island_merit: false,
            outcome: Some(Outcome::MeetsLastCutoff { margin: 1200 }),
            subject: SubjectOutcome::Meets,
        }
    }

    #[test]
    fn p1_move_up_and_move_down_clamp_at_bounds() {
        let mut items = vec!["A", "B", "C"];
        assert_eq!(move_up(&mut items, 0), None);
        assert_eq!(items, vec!["A", "B", "C"]);

        assert_eq!(move_up(&mut items, 2), Some(1));
        assert_eq!(items, vec!["A", "C", "B"]);

        assert_eq!(move_down(&mut items, 2), None);
        assert_eq!(items, vec!["A", "C", "B"]);

        assert_eq!(move_down(&mut items, 1), Some(2));
        assert_eq!(items, vec!["A", "B", "C"]);
    }

    #[test]
    fn p2_add_key_rejects_duplicate_and_over_limit() {
        let mut list = vec!["Course A · Uni 1".to_string()];
        assert_eq!(
            add_key(&mut list, "Course A · Uni 1".to_string()),
            Err(AddError::Duplicate)
        );
        assert_eq!(list.len(), 1);

        let mut full: Vec<String> = (0..MAX_UGC_PREFERENCES).map(|i| format!("K{i}")).collect();
        assert_eq!(
            add_key(&mut full, "K125".to_string()),
            Err(AddError::LimitReached)
        );
        assert_eq!(full.len(), MAX_UGC_PREFERENCES);
    }

    #[test]
    fn p3_warnings_flag_aptitude_all_island_below_nqc_and_subjects_without_removing() {
        let mut c1 = sample_candidate("DESIGN · Moratuwa", Some("023G"));
        c1.aptitude_test = true;
        c1.all_island_merit = true;
        c1.outcome = Some(Outcome::BelowLastCutoff { gap: 450 });
        c1.subject = SubjectOutcome::Unknown(UnknownReason::SubjectsNotGiven);

        let mut c2 = sample_candidate("MEDICINE · Colombo", Some("001A"));
        c2.outcome = Some(Outcome::NoCutoffPublished);
        c2.subject = SubjectOutcome::DoesNotMeet;

        let summary = evaluate_order(&[c1, c2]);
        assert_eq!(summary.items.len(), 2);
        assert_eq!(summary.items[0].rank, 1);
        assert_eq!(
            summary.items[0].warnings,
            vec![
                ItemWarning::SubjectRuleUnknown,
                ItemWarning::AptitudeTestRequired,
                ItemWarning::AllIslandMerit,
                ItemWarning::BelowLastCutoff { gap: 450 },
            ]
        );
        assert_eq!(summary.items[1].rank, 2);
        assert_eq!(
            summary.items[1].warnings,
            vec![
                ItemWarning::SubjectRuleFailed,
                ItemWarning::NoCutoffPublished,
            ]
        );
        assert!(
            summary
                .list_warnings
                .contains(&ListWarning::AllChoicesBelowOrFail)
        );
    }

    #[test]
    fn p4_duplicate_uni_code_across_stream_variants_is_flagged() {
        let c1 = sample_candidate("ARTS (SAB) - A · Sabaragamuwa", Some("021L"));
        let c2 = sample_candidate("ARTS (SAB) - B · Sabaragamuwa", Some("021L"));
        let summary = evaluate_order(&[c1, c2]);
        assert!(
            summary.items[0]
                .warnings
                .contains(&ItemWarning::DuplicateUniCode {
                    code: "021L".to_string(),
                })
        );
        assert!(
            summary.items[1]
                .warnings
                .contains(&ItemWarning::DuplicateUniCode {
                    code: "021L".to_string(),
                })
        );
    }

    #[test]
    fn p5_over_125_limit_triggers_list_warning() {
        let items: Vec<_> = (0..126)
            .map(|i| sample_candidate(&format!("Course {i} · Uni"), None))
            .collect();
        let summary = evaluate_order(&items);
        assert!(summary.list_warnings.contains(&ListWarning::OverLimit {
            count: 126,
            max: MAX_UGC_PREFERENCES,
        }));
        assert!(
            !summary
                .list_warnings
                .contains(&ListWarning::AllChoicesBelowOrFail)
        );
    }
}
