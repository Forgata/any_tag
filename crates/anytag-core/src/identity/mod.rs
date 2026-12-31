//! Identity and ratchet state domains

use crate::error::{Error, InvalidInputKind, Result};

/// Current position of anyTag key-derivation ratchet
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EpochCounter(u64);

impl EpochCounter {
    /// creates an epoch counter starting at `value`
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns raw interger value of this epoch
    pub const fn value(self) -> u64 {
        self.0
    }

    /// Advances the epoch counter by one without overflow
    pub fn next(self) -> Result<Self> {
        self.0
            .checked_add(1)
            .map(Self::new)
            .ok_or(Error::InvalidInput(InvalidInputKind::EpochOverflow))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_epoch_counter() {
        let epoch = EpochCounter::new(41);

        assert_eq!(epoch.next(), Ok(EpochCounter::new(42)));
        assert_eq!(epoch.value(), 41);
    }

    #[test]
    fn rejects_epoch_overflow() {
        let epoch = EpochCounter::new(u64::MAX);

        assert_eq!(
            epoch.next(),
            Err(Error::InvalidInput(InvalidInputKind::EpochOverflow))
        );
    }
}
