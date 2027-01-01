//! Identity and ratchet state domains

use core::fmt;

use crate::error::{Error, InvalidInputKind, Result, StateTransitionKind};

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
            .ok_or(Error::StateTransition(
                StateTransitionKind::CounterExhausted,
            ))
    }
}

/// byte length of a compressed NIST P-224 public point
pub const PUBLIC_ANCHOR_LEN: usize = 29;

/// Byte length of a secrete root chain seed (`SK_0`)
pub const CHAIN_SEED_LEN: usize = 32;

/// Fixed-size container for a compressed NIST P-224 public identity anchor (`P`).
///
/// Enforces the 29-byte structural size only; elliptic-curve point validity is
/// checked in the cryptographic layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PublicAnchor([u8; PUBLIC_ANCHOR_LEN]);
impl PublicAnchor {
    /// wraps a 29-byte compressed NIST P-224 representation
    pub const fn from_bytes(bytes: [u8; PUBLIC_ANCHOR_LEN]) -> Self {
        Self(bytes)
    }

    /// Borrows the underlying 29-byte compressed NIST P-224 representation
    pub const fn as_bytes(&self) -> &[u8; PUBLIC_ANCHOR_LEN] {
        &self.0
    }
}

impl TryFrom<&[u8]> for PublicAnchor {
    type Error = Error;

    fn try_from(bytes: &[u8]) -> Result<Self> {
        let array: [u8; PUBLIC_ANCHOR_LEN] = bytes.try_into().map_err(|_| {
            Error::InvalidInput(InvalidInputKind::ByteLength {
                expected: PUBLIC_ANCHOR_LEN,
                actual: bytes.len(),
            })
        })?;
        Ok(Self(array))
    }
}

/// Secret 32-byte root chain seed (`SK_0`) used to derive epoch secrets.
///
/// Deliberately omits `Copy` and `Clone`, redacts `Debug` output, and restricts
/// raw byte access to crate-internal modules.
pub struct ChainSeed([u8; CHAIN_SEED_LEN]);
impl ChainSeed {
    /// wraps a 32-byte root chain seed
    pub const fn from_bytes(bytes: [u8; CHAIN_SEED_LEN]) -> Self {
        Self(bytes)
    }

    /// Borrows the underlying 32-byte root chain seed
    #[expect(dead_code, reason = "consumed by crate::crypto in a later milestone")]
    pub(crate) const fn as_bytes(&self) -> &[u8; CHAIN_SEED_LEN] {
        &self.0
    }
}

impl TryFrom<&[u8]> for ChainSeed {
    type Error = Error;

    fn try_from(bytes: &[u8]) -> Result<Self> {
        let array: [u8; CHAIN_SEED_LEN] = bytes.try_into().map_err(|_| {
            Error::InvalidInput(InvalidInputKind::ByteLength {
                expected: CHAIN_SEED_LEN,
                actual: bytes.len(),
            })
        })?;
        Ok(Self(array))
    }
}

impl fmt::Debug for ChainSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChainSeed").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::fmt::Write;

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
            Err(Error::StateTransition(
                StateTransitionKind::CounterExhausted
            ))
        );
    }

    struct StackBuf {
        buf: [u8; 64],
        len: usize,
    }

    impl StackBuf {
        const fn new() -> Self {
            Self {
                buf: [0; 64],
                len: 0,
            }
        }

        fn as_str(&self) -> &str {
            core::str::from_utf8(&self.buf[..self.len]).unwrap()
        }
    }

    impl fmt::Write for StackBuf {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let bytes = s.as_bytes();
            let end = self.len + bytes.len();
            if end > self.buf.len() {
                return Err(fmt::Error);
            }
            self.buf[self.len..end].copy_from_slice(bytes);
            self.len = end;
            Ok(())
        }
    }

    #[test]
    fn public_anchor_checks_slice_length() {
        let valid = [0x02u8; PUBLIC_ANCHOR_LEN];
        let anchor = PublicAnchor::try_from(valid.as_slice()).unwrap();
        assert_eq!(anchor.as_bytes(), &valid);

        let short = [0x02u8; 28];
        assert_eq!(
            PublicAnchor::try_from(short.as_slice()),
            Err(Error::InvalidInput(InvalidInputKind::ByteLength {
                expected: PUBLIC_ANCHOR_LEN,
                actual: 28,
            }))
        );
    }

    #[test]
    fn chain_seed_checks_length_and_redacts_debug() {
        let short = [0xAAu8; 16];
        assert!(matches!(
            ChainSeed::try_from(short.as_slice()),
            Err(Error::InvalidInput(InvalidInputKind::ByteLength {
                expected: CHAIN_SEED_LEN,
                actual: 16,
            }))
        ));

        let seed = ChainSeed::from_bytes([0xABu8; CHAIN_SEED_LEN]);
        let mut out = StackBuf::new();
        core::write!(&mut out, "{:?}", seed).unwrap();
        assert_eq!(out.as_str(), "ChainSeed { .. }");
    }
}
