//! Provinces of Sri Lanka and the districts in each (Ninth Schedule of the
//! Constitution, 13th Amendment). Used to compare where a student lives with
//! where a programme is taught.

use crate::eligibility::District;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Province {
    Western,
    Central,
    Southern,
    Northern,
    Eastern,
    NorthWestern,
    NorthCentral,
    Uva,
    Sabaragamuwa,
}

impl Province {
    pub fn name(self) -> &'static str {
        match self {
            Province::Western => "Western",
            Province::Central => "Central",
            Province::Southern => "Southern",
            Province::Northern => "Northern",
            Province::Eastern => "Eastern",
            Province::NorthWestern => "North Western",
            Province::NorthCentral => "North Central",
            Province::Uva => "Uva",
            Province::Sabaragamuwa => "Sabaragamuwa",
        }
    }
}

pub fn province(d: District) -> Province {
    use District::*;
    match d {
        Colombo | Gampaha | Kalutara => Province::Western,
        Kandy | Matale | NuwaraEliya => Province::Central,
        Galle | Matara | Hambantota => Province::Southern,
        Jaffna | Kilinochchi | Mannar | Mullaitivu | Vavuniya => Province::Northern,
        Trincomalee | Batticaloa | Ampara => Province::Eastern,
        Kurunegala | Puttalam => Province::NorthWestern,
        Anuradhapura | Polonnaruwa => Province::NorthCentral,
        Badulla | Monaragala => Province::Uva,
        Ratnapura | Kegalle => Province::Sabaragamuwa,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_every_district_in_its_province() {
        use District::*;
        let count = |p: Province| District::ALL.iter().filter(|d| province(**d) == p).count();
        assert_eq!(count(Province::Western), 3);
        assert_eq!(count(Province::Central), 3);
        assert_eq!(count(Province::Southern), 3);
        assert_eq!(count(Province::Northern), 5);
        assert_eq!(count(Province::Eastern), 3);
        assert_eq!(count(Province::NorthWestern), 2);
        assert_eq!(count(Province::NorthCentral), 2);
        assert_eq!(count(Province::Uva), 2);
        assert_eq!(count(Province::Sabaragamuwa), 2);
        assert_eq!(province(Colombo), Province::Western);
        assert_eq!(province(NuwaraEliya), Province::Central);
        assert_eq!(province(Hambantota), Province::Southern);
        assert_eq!(province(Mullaitivu), Province::Northern);
        assert_eq!(province(Ampara), Province::Eastern);
        assert_eq!(province(Puttalam), Province::NorthWestern);
        assert_eq!(province(Polonnaruwa), Province::NorthCentral);
        assert_eq!(province(Monaragala), Province::Uva);
        assert_eq!(province(Kegalle), Province::Sabaragamuwa);
    }
}
