#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp(u64);

impl Timestamp {
    pub fn from_seconds(secs: u64) -> Self {
        Self(secs)
    }

    pub fn as_seconds(&self) -> u64 {
        self.0
    }
}
