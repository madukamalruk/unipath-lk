//! Six-panel workspace navigation state and keyboard-friendly tab mapping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Checker,
    Routes,
    Budget,
    Plan,
    Retake,
    Preferences,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Checker,
        Tab::Routes,
        Tab::Budget,
        Tab::Plan,
        Tab::Retake,
        Tab::Preferences,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Tab::Checker => "checker",
            Tab::Routes => "routes",
            Tab::Budget => "budget",
            Tab::Plan => "plan",
            Tab::Retake => "retake",
            Tab::Preferences => "preferences",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Tab::Checker => "Z-score checker",
            Tab::Routes => "Alternative routes",
            Tab::Budget => "Cash flow",
            Tab::Plan => "Shortlist & plan",
            Tab::Retake => "Retake aid",
            Tab::Preferences => "Preference order",
        }
    }

    /// Short name for tight spaces such as the phone bottom bar.
    pub fn short(self) -> &'static str {
        match self {
            Tab::Checker => "Checker",
            Tab::Routes => "Routes",
            Tab::Budget => "Cash flow",
            Tab::Plan => "Plan",
            Tab::Retake => "Retake",
            Tab::Preferences => "Preferences",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Tab::Checker => "icon-zscore",
            Tab::Routes => "icon-pathway",
            Tab::Budget => "icon-wallet",
            Tab::Plan => "icon-compare",
            Tab::Retake => "icon-retake",
            Tab::Preferences => "icon-preference",
        }
    }

    pub fn from_hash(hash: &str) -> Option<Self> {
        let trimmed = hash.trim().trim_start_matches('#');
        match trimmed {
            "checker" => Some(Tab::Checker),
            "routes" => Some(Tab::Routes),
            "budget" => Some(Tab::Budget),
            "plan" => Some(Tab::Plan),
            "retake" => Some(Tab::Retake),
            "preferences" => Some(Tab::Preferences),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_from_hash_matches_section_ids_and_ignores_share_fragments() {
        assert_eq!(Tab::from_hash("#checker"), Some(Tab::Checker));
        assert_eq!(Tab::from_hash("#routes"), Some(Tab::Routes));
        assert_eq!(Tab::from_hash("budget"), Some(Tab::Budget));
        assert_eq!(Tab::from_hash("#plan"), Some(Tab::Plan));
        assert_eq!(Tab::from_hash("#retake"), Some(Tab::Retake));
        assert_eq!(Tab::from_hash("#preferences"), Some(Tab::Preferences));
        // Share fragments carry key=value pairs and must not hijack the tab.
        assert_eq!(Tab::from_hash("#s=physical&d=Colombo&z=1.6500"), None);
        assert_eq!(Tab::from_hash(""), None);
    }
}
