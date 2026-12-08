//! Past intakes: what one historical cut-off cell means. Never a prediction.

use crate::eligibility::{District, format_ten_thousandths};

/// One district's minimum Z-score for one course in one past intake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryCell {
    /// The published minimum, in ten-thousandths.
    Minimum(i32),
    /// Listed that year, but the UGC printed NQC: no qualified candidate was selected
    /// from the district. Not a score, not zero.
    Nqc,
    /// The course was not in that year's publication under this name and university.
    NotListed,
}

impl HistoryCell {
    /// What a table cell shows: exactly four decimals, or the word.
    pub fn text(self) -> String {
        match self {
            HistoryCell::Minimum(v) => format_ten_thousandths(v),
            HistoryCell::Nqc => "NQC".to_string(),
            HistoryCell::NotListed => "Not listed".to_string(),
        }
    }
}

/// A row does not hold exactly one cell per district; the data is malformed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadRow {
    pub len: usize,
}

/// Reads `district` from one course's row for one intake (`None` when not listed).
pub fn history_cell(
    row: Option<&[Option<i32>]>,
    district: District,
) -> Result<HistoryCell, BadRow> {
    let Some(row) = row else {
        return Ok(HistoryCell::NotListed);
    };
    if row.len() != District::ALL.len() {
        return Err(BadRow { len: row.len() });
    }
    let index = District::ALL
        .iter()
        .position(|d| *d == district)
        .unwrap_or_default();
    Ok(match row[index] {
        Some(v) => HistoryCell::Minimum(v),
        None => HistoryCell::Nqc,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use District::*;

    #[test]
    fn h1_cells_keep_nqc_and_not_listed_apart_from_numbers() {
        let mut row = vec![Some(23517); 25];
        row[11] = None; // Mannar
        row[24] = Some(-2810);
        assert_eq!(
            history_cell(Some(&row), Colombo),
            Ok(HistoryCell::Minimum(23517))
        );
        assert_eq!(history_cell(Some(&row), Mannar), Ok(HistoryCell::Nqc));
        assert_eq!(
            history_cell(Some(&row), Ratnapura),
            Ok(HistoryCell::Minimum(-2810))
        );
        assert_eq!(history_cell(None, Colombo), Ok(HistoryCell::NotListed));
    }

    #[test]
    fn h2_malformed_rows_are_errors_not_values() {
        let short = vec![Some(1); 24];
        assert_eq!(history_cell(Some(&short), Colombo), Err(BadRow { len: 24 }));
    }

    #[test]
    fn h3_text_is_four_decimals_or_a_word() {
        assert_eq!(HistoryCell::Minimum(23517).text(), "2.3517");
        assert_eq!(HistoryCell::Minimum(-2810).text(), "-0.2810");
        assert_eq!(HistoryCell::Nqc.text(), "NQC");
        assert_eq!(HistoryCell::NotListed.text(), "Not listed");
    }
}
