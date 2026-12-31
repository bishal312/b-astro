use crate::{angle::Longitude, graha::Graha, nakshatra::Nakshatra, nakshatra::SPAN, rashi::Rashi};

const RASHI_SPAN: u32 = 108_000; // 30deg
const PADA_SPAN: u32 = 12_000; // 3deg20'

/// Everything that one Longitude tells.
#[derive(Debug, Clone, Copy)]
pub struct Location {
    pub rashi: Rashi,
    pub rashi_lord: Graha,
    pub nakshatra: Nakshatra,
    pub nakshatra_lord: Graha,
    /// 1 to 4.
    pub pada: u32,
    /// The sign this pada maps to in the navamsha chart.
    pub navamsha: Rashi,
    pub sub_lord: Graha,
}


