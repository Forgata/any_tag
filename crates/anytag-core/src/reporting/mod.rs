//! Geographic location reporting domain types.

use crate::error::{Error, InvalidInputKind, Result};

/// Minimum valid latitude in 10^-7 degree units (-90.0°).
pub const MIN_LAT_E7: i32 = -900_000_000;
/// Maximum valid latitude in 10^-7 degree units (+90.0°).
pub const MAX_LAT_E7: i32 = 900_000_000;
/// Minimum valid longitude in 10^-7 degree units (-180.0°).
pub const MIN_LON_E7: i32 = -1_800_000_000;
/// Maximum valid longitude in 10^-7 degree units (+180.0°).
pub const MAX_LON_E7: i32 = 1_800_000_000;

/// Validated geographic position stored in fixed-point 10^-7 degrees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coordinate {
    /// Latitude in 10^-7 degrees.
    pub lat_e7: i32,
    /// Longitude in 10^-7 degrees.
    pub lon_e7: i32,
}

impl Coordinate {
    /// Creates a validated coordinate from signed 10^-7 degree values.
    pub const fn new(lat_e7: i32, lon_e7: i32) -> Result<Self> {
        if lat_e7 < MIN_LAT_E7 || lat_e7 > MAX_LAT_E7 {
            return Err(Error::InvalidInput(InvalidInputKind::CoordinateRange));
        }
        if lon_e7 < MIN_LON_E7 || lon_e7 > MAX_LON_E7 {
            return Err(Error::InvalidInput(InvalidInputKind::CoordinateRange));
        }
        Ok(Self { lat_e7, lon_e7 })
    }

    /// Returns the latitude scaled by 10^7.
    pub const fn lat_e7(&self) -> i32 {
        self.lat_e7
    }

    /// Returns the longitude scaled by 10^7.
    pub const fn lon_e7(&self) -> i32 {
        self.lon_e7
    }
}
