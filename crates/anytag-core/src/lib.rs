//! anytag-core is a lib crate that provides core functionality for the anytag project. It includes utilities that other parts of anytag project can use.
//!
//! it covers epoch and identity states, cryptography abstractions, binary representations and reporting structures
//! while all exposing shared error contracts, types and other public APIs
//!

#![no_std]

mod crypto;
mod encoding;
mod error;
mod identity;
mod protocol;
mod reporting;
mod traits;

// pub mods
pub use error::{
    CryptoOperationKind, EncodingKind, Error, InvalidInputKind, InvalidKeyMaterialKind, Result,
    StateTransitionKind, UnsupportedKind,
};
pub use identity::{ChainSeed, EpochCounter, PublicAnchor};
pub use protocol::ProtocolId;
pub use reporting::{Coordinate, LocationFix};
