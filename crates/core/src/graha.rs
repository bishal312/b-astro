/// The nine grahas, listed in Vimshottari dasha order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Graha {
    Ketu,
    Shukra,
    Surya,
    Chandra,
    Mangala,
    Rahu,
    Guru,
    Shani,
    Budha,
}

impl Graha {
    pub const DASHA_ORDER: [Graha; 9] = [
        Graha::Ketu,
        Graha::Shukra,
        Graha::Surya,
        Graha::Chandra,
        Graha::Mangala,
        Graha::Rahu,
        Graha::Guru,
        Graha::Shani,
        Graha::Budha,
    ];

    /// Length of this graha's Vimshottari dasha. All nine total 120 years
    pub fn dasha_years(self) -> u32 {
        match self {
            Graha::Ketu => 7,
            Graha::Shukra => 20,
            Graha::Surya => 6,
            Graha::Chandra => 10,
            Graha::Mangala => 7,
            Graha::Rahu => 18,
            Graha::Guru => 16,
            Graha::Shani => 19,
            Graha::Budha => 17,
        }
    }
}
