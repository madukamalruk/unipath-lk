//! Pure rules for UniPath LK. No I/O, no clock, no UI types.

pub mod cashflow;
pub mod change;
pub mod eligibility;
pub mod guide;
pub mod history;
pub mod places;
pub mod preferences;
pub mod requirements;
pub mod retake;
pub mod routes;
pub mod streams;
pub mod text;

/// Product name shown in the UI and in generated pages.
pub const PRODUCT_NAME: &str = "UniPath LK";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_product_name() {
        assert_eq!(PRODUCT_NAME, "UniPath LK");
    }
}
