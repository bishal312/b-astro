use b_astro_core::{locate, Graha, Longitude, Rashi};

fn at(d: u32, m: u32, s: u32) -> b_astro_core::Location {
    locate(Longitude::from_dms(d, m, s))
}

#[test]
fn zodiac_starts_at_ashwini() {
    let l = at(0, 0, 0);
    assert_eq!(l.rashi, Rashi::Mesha);
    assert_eq!(l.nakshatra.name(), "Ashwini");
    assert_eq!((l.pada, l.sub_lord), (1, Graha::Ketu));
}

#[test]
fn nakshatra_boundary_is_exact() {
    assert_eq!(at(13, 19, 59).nakshatra.name(), "Ashwini");
    assert_eq!(at(13, 29, 0).nakshatra.name(), "Bharani");
}

#[test]
fn sub_boundary_is_exact() {
    // Ketu's sub in Ashwini is 0deg46'40".
    assert_eq!(at(0, 46, 39).sub_lord, Graha::Ketu);
    assert_eq!(at(13, 20, 0).sub_lord, Graha::Shukra);
}

#[test]
fn last_arcsecond_and_wrap() {
    let l = at(359, 59, 59);
    assert_eq!(l.rashi, Rashi::Meena);
    assert_eq!((l.nakshatra.number(), l.pada), (27, 4));
    assert_eq!(l.navamsha, Rashi::Meena);
    assert_eq!(at(360, 0, 0).rashi, Rashi::Mesha);
}

#[test]
fn dasha_years_total_120() {
    let total: u32 = Graha::DASHA_ORDER.iter().map(|g| g.dasha_years()).sum();
    assert_eq!(total, 120);
}
