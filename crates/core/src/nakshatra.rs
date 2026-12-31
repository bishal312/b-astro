use crate::graha::Graha;

/// 13°20' in arcseconds.
pub(crate) const SPAN: u32 = 48_000;

const NAMES: [&str; 27] = [
    "Ashwini",
    "Bharani",
    "Krittika",
    "Rohini",
    "Mrigashira",
    "Ardra",
    "Punarvasu",
    "Pushya",
    "Ashelesha",
    "Magha",
    "Purva Phalguni",
    "Uttar Phalguni",
    "Hasta",
    "Chitra",
    "Swati",
    "Vishakha",
    "Anuradha",
    "Jyestha",
    "Mula",
    "Purva Ashadha",
    "Uttara Ashadha",
    "Shravana",
    "Dhanishta",
    "Shatabhisha",
    "Purva Bhadrapada",
    "Uttara Bhadrapada",
    "Revati",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Nakshatra(pub(crate) usize);

impl Nakshatra {
    /// 1 to 27.
    pub fn number(self) -> usize {
        self.0 + 1
    }

    pub fn name(self) -> &'static str {
        NAMES[self.0]
    }

    /// Lords repeat every nine nakshatras, in dasha order.
    pub fn lord(self) -> Graha {
        Graha::DASHA_ORDER[self.0 % 9]
    }

    pub(crate) fn sub_lord(self, offset: u32) -> Option<Graha> {
        // 48,000" / 120 years = 400" per dasha year.
        let mut end = 0;
        for i in 0..9 {
            let graha = Graha::DASHA_ORDER[(self.0 + i) % 9];
            end += graha.dasha_years() * 400;
            if offset < end {
                return Some(graha);
            }
        }
        // unreachable!("offset is always smaller than one nakshatra")
        None
    }
}
