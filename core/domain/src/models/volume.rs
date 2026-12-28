/// A percentage of the loudest a track can be played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Volume(u8);

impl Volume {
    pub const MAX: Self = Self(100);

    /// Anything louder than the maximum is the maximum.
    pub fn new(percent: u8) -> Self {
        Self(percent.min(Self::MAX.0))
    }

    pub fn percent(self) -> u8 {
        self.0
    }
}

impl Default for Volume {
    fn default() -> Self {
        Self::MAX
    }
}
