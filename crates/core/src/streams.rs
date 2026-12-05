//! The six G.C.E. (A/L) subject streams the UGC handbook uses.

/// A/L subject stream, in the order of handbook section 2.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stream {
    Arts,
    Commerce,
    BiologicalScience,
    PhysicalScience,
    EngineeringTechnology,
    BiosystemsTechnology,
}

impl Stream {
    pub const ALL: [Stream; 6] = [
        Stream::Arts,
        Stream::Commerce,
        Stream::BiologicalScience,
        Stream::PhysicalScience,
        Stream::EngineeringTechnology,
        Stream::BiosystemsTechnology,
    ];

    /// Stable id used in data files and URLs.
    pub fn id(self) -> &'static str {
        match self {
            Stream::Arts => "arts",
            Stream::Commerce => "commerce",
            Stream::BiologicalScience => "biological_science",
            Stream::PhysicalScience => "physical_science",
            Stream::EngineeringTechnology => "engineering_technology",
            Stream::BiosystemsTechnology => "biosystems_technology",
        }
    }

    /// Name as the handbook prints it.
    pub fn name(self) -> &'static str {
        match self {
            Stream::Arts => "Arts",
            Stream::Commerce => "Commerce",
            Stream::BiologicalScience => "Biological Science",
            Stream::PhysicalScience => "Physical Science",
            Stream::EngineeringTechnology => "Engineering Technology",
            Stream::BiosystemsTechnology => "Biosystems Technology",
        }
    }

    pub fn from_id(id: &str) -> Option<Stream> {
        Stream::ALL.into_iter().find(|s| s.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s1_ids_round_trip_in_handbook_order() {
        let ids: Vec<&str> = Stream::ALL.iter().map(|s| s.id()).collect();
        assert_eq!(
            ids,
            [
                "arts",
                "commerce",
                "biological_science",
                "physical_science",
                "engineering_technology",
                "biosystems_technology"
            ]
        );
        for s in Stream::ALL {
            assert_eq!(Stream::from_id(s.id()), Some(s));
        }
        assert_eq!(Stream::PhysicalScience.name(), "Physical Science");
        assert_eq!(Stream::from_id("Physical Science"), None);
    }
}
