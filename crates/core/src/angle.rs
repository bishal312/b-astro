/// Arcseconds in the full zodiac: 360 * 60 *60.
const CIRCLE: u32 = 1_296_000;

/// A sidereal longitude, stored as whole arcseconds so boundaries stay exact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Longitude(u32);

impl Longitude {
    /// Builds from degrees, minutes, seconds. Values past 360deg wrap around.
    pub fn from_dms(deg: u32, min: u32, sec: u32) -> Self {
        let total = u64::from(deg) * 3600 + u64::from(min) * 60 + u64::from(sec);
        Self((total % u64::from(CIRCLE)) as u32)
    }

    pub fn arcseconds(self) -> u32 {
        self.0
    }
}
