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

/// Domain representation of a captured location report.
///
/// Big-endian 18-byte wire serialization lives in `encoding`, not here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocationFix {
    /// The geographic position of the device.
    pub coordinate: Coordinate,
    /// The time of the location fix, in seconds since the Unix epoch.
    pub timestamp: u64,
    /// The accuracy of the location fix, in centimeters.
    pub accuracy: u16,
}

impl LocationFix {
    /// Creates a location fix from an already-validated coordinate.
    pub const fn new(coordinate: Coordinate, timestamp: u64, accuracy: u16) -> Self {
        Self {
            coordinate,
            timestamp,
            accuracy,
        }
    }

    /// Returns validated geographic coordinate of the location fix.
    pub const fn coordinate(&self) -> Coordinate {
        self.coordinate
    }

    /// Returns the time of the location fix, in seconds since the Unix epoch.
    pub const fn timestamp(&self) -> u64 {
        self.timestamp
    }

    /// Returns the accuracy of the location fix
    pub const fn accuracy(&self) -> u16 {
        self.accuracy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_and_boundary_coordinates() {
        let sample = Coordinate::new(-157_861_000, 350_058_000).unwrap();
        assert_eq!(sample.lat_e7(), -157_861_000);
        assert_eq!(sample.lon_e7(), 350_058_000);

        assert!(Coordinate::new(MIN_LAT_E7, MIN_LON_E7).is_ok());
        assert!(Coordinate::new(MAX_LAT_E7, MAX_LON_E7).is_ok());
    }

    #[test]
    fn rejects_out_of_range_coordinates() {
        let expected = Err(Error::InvalidInput(InvalidInputKind::CoordinateRange));

        assert_eq!(Coordinate::new(MIN_LAT_E7 - 1, 0), expected);
        assert_eq!(Coordinate::new(MAX_LAT_E7 + 1, 0), expected);
        assert_eq!(Coordinate::new(0, MIN_LON_E7 - 1), expected);
        assert_eq!(Coordinate::new(0, MAX_LON_E7 + 1), expected);
    }

    #[test]
    fn location_fix_preserves_fields() {
        let coord = Coordinate::new(-157_861_000, 350_058_000).unwrap();
        let fix = LocationFix::new(coord, 1_767_195_000, 12);

        assert_eq!(fix.coordinate(), coord);
        assert_eq!(fix.accuracy(), 12);
        assert_eq!(fix.timestamp(), 1_767_195_000);
    }
}
