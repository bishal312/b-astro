use crate::graha::{self, Graha};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rashi {
    Mesha,
    Vrishabha,
    Mithuna,
    Karka,
    Simha,
    Kanya,
    Tula,
    Vrischika,
    Dhanu,
    Makara,
    Kumbha,
    Meena,
}

impl Rashi {
    pub const ALL: [Rashi; 12] = [
        Rashi::Mesha,
        Rashi::Vrishabha,
        Rashi::Mithuna,
        Rashi::Karka,
        Rashi::Simha,
        Rashi::Kanya,
        Rashi::Tula,
        Rashi::Vrischika,
        Rashi::Dhanu,
        Rashi::Makara,
        Rashi::Kumbha,
        Rashi::Meena,
    ];
    
    pub fn lord(self) -> Graha {
        use Rashi::*;
        match self {
            Mesha | Vrischika => Graha::Mangala,
            Vrishabha | Tula => Graha::Shukra,
            Mithuna | Kanya => Graha::Budha,
            Karka => Graha::Chandra,
            Simha => Graha::Surya,
            Dhanu | Meena => Graha::Guru,
            Makara | Kumbha => Graha::Shani,
        }
    }
}