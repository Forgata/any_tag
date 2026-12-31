//! anytag-core is a lib crate that provides core functionality for the anytag project. It includes utilities that other parts of anytag project can use.
//!
//! it covers epoch and identity states, cryptography abstractions, binary representations and reporting structures
//! while all exposing shared error contracts, types and other public APIs
//!

#![no_std]

mod crypto;
mod encoding;
mod identity;
mod reporting;

// pub mods
pub mod error;
pub mod traits;
