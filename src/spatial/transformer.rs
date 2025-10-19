//! Coordinate transformation utilities
//!
//! Provides conversions between WGS84, ECEF, NED, and FRD coordinate systems.

use crate::error::{MissionError, Result};
use crate::spatial::coordinate_systems::{DroneFrd, HomeNed};
use sguaba::{
    engineering::Orientation,
    math::RigidBodyTransform,
    systems::{Ecef, Wgs84},
    Bearing, Coordinate,
};

/// Coordinate transformer for WGS84/ECEF/NED conversions.
///
/// Centered at a home point (typically takeoff location) and caches transformation
/// matrices for efficient repeated conversions. Uses sguaba's type-safe coordinate
/// systems to prevent mixing frames at compile time.
pub struct CoordinateTransformer {
    /// The home point (typically takeoff location) that serves as the origin for NED coordinates
    home_point: Wgs84,

    /// Cached transformation from ECEF to the home NED frame
    ///
    /// This transform is computed once during construction and reused for all conversions.
    /// The transform depends on the home point's location on the globe.
    ecef_to_home_ned: RigidBodyTransform<Ecef, HomeNed>,
}

impl CoordinateTransformer {
    /// Creates a new transformer centered at the given home point.
    pub fn new(home_point: Wgs84) -> Self {
        // SAFETY: We're correctly claiming that `home_point` is the location of HomeNed's origin.
        // This is safe because we control the HomeNed coordinate system and define it to be
        // centered at this home point.
        let ecef_to_home_ned = unsafe { RigidBodyTransform::ecef_to_ned_at(&home_point) };

        Self {
            home_point,
            ecef_to_home_ned,
        }
    }

    /// Returns the home point used as the origin for NED coordinates.
    pub fn home_point(&self) -> &Wgs84 {
        &self.home_point
    }

    /// Converts a WGS84 position to NED coordinates relative to the home point.
    pub fn wgs84_to_ned(&self, position: &Wgs84) -> Coordinate<HomeNed> {
        // Convert WGS84 to ECEF first
        let ecef = Coordinate::<Ecef>::from_wgs84(position);

        // Then transform from ECEF to NED using our cached transform
        self.ecef_to_home_ned.transform(ecef)
    }

    /// Converts NED coordinates back to WGS84 (inverse of `wgs84_to_ned`).
    pub fn ned_to_wgs84(&self, position: Coordinate<HomeNed>) -> Wgs84 {
        // Transform from NED to ECEF using the inverse of our cached transform
        let ecef = self.ecef_to_home_ned.inverse_transform(position);

        // Convert ECEF to WGS84
        ecef.to_wgs84()
    }

    /// Calculates the bearing from one position to another in the NED frame.
    ///
    /// Returns `None` if the positions are identical (bearing undefined).
    pub fn calculate_bearing_ned(&self, from: &Wgs84, to: &Wgs84) -> Option<Bearing<HomeNed>> {
        // Convert both positions to NED
        let from_ned = self.wgs84_to_ned(from);
        let to_ned = self.wgs84_to_ned(to);

        // Calculate the vector from 'from' to 'to'
        let direction = to_ned - from_ned;

        // Get the bearing from the origin to this direction vector
        // This returns None if the positions are the same (zero vector)
        direction.bearing_at_origin()
    }

    /// Calculates the bearing from UAV to target in the UAV's FRD frame.
    ///
    /// Useful for camera pointing - returns azimuth/elevation relative to UAV's
    /// forward direction. Returns error if UAV and target are at same position.
    ///
    /// # Safety
    ///
    /// Uses `unsafe` to create NED-to-FRD transform, which is safe because we correctly
    /// claim the UAV's orientation defines the UavFrd axes.
    pub fn calculate_frd_bearing(
        &self,
        uav_position: &Wgs84,
        uav_orientation: &Orientation<HomeNed>,
        target: &Wgs84,
    ) -> Result<Bearing<DroneFrd>> {
        // Convert positions to NED
        let uav_ned = self.wgs84_to_ned(uav_position);
        let target_ned = self.wgs84_to_ned(target);

        // Calculate the vector from UAV to target in NED
        let direction_ned = target_ned - uav_ned;

        // Create a transform from NED to FRD based on the UAV's orientation
        // SAFETY: We're claiming that the given NED orientation defines the axes of UavFrd.
        // This is safe because we control the UavFrd coordinate system and define it to be
        // aligned with the UAV's current orientation.
        let ned_to_frd = unsafe { uav_orientation.map_as_zero_in::<DroneFrd>() };

        // Transform the direction vector from NED to FRD
        let direction_frd = ned_to_frd.transform(direction_ned);

        // Get the bearing in the FRD frame
        direction_frd.bearing_at_origin().ok_or_else(|| {
            MissionError::InvalidCoordinate("UAV and target are at the same position".to_string())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::coordinate_systems::HomeNed;
    use sguaba::engineering::Orientation;
    use uom::si::angle::degree;
    use uom::si::f64::{Angle, Length};
    use uom::si::length::meter;

    fn create_wgs84(lat: f64, lon: f64, alt: f64) -> Wgs84 {
        Wgs84::builder()
            .latitude(Angle::new::<degree>(lat))
            .expect("valid latitude")
            .longitude(Angle::new::<degree>(lon))
            .altitude(Length::new::<meter>(alt))
            .build()
    }

    #[test]
    fn test_ned_to_wgs84_roundtrip() {
        let home = create_wgs84(37.7749, -122.4194, 10.0);
        let transformer = CoordinateTransformer::new(home);

        let original = create_wgs84(37.7750, -122.4195, 50.0);
        let ned = transformer.wgs84_to_ned(&original);
        let roundtrip = transformer.ned_to_wgs84(ned);

        // Should be very close to original (within floating point precision)
        assert!(
            (roundtrip.latitude().get::<degree>() - original.latitude().get::<degree>()).abs()
                < 1e-10
        );
        assert!(
            (roundtrip.longitude().get::<degree>() - original.longitude().get::<degree>()).abs()
                < 1e-10
        );
        assert!(
            (roundtrip.altitude().get::<meter>() - original.altitude().get::<meter>()).abs() < 1e-6
        );
    }

    #[test]
    fn test_calculate_bearing_ned_same_position() {
        let home = create_wgs84(0.0, 0.0, 0.0);
        let transformer = CoordinateTransformer::new(home);

        let pos = create_wgs84(37.7749, -122.4194, 10.0);

        // Bearing from a position to itself should be None
        let bearing = transformer.calculate_bearing_ned(&pos, &pos);
        assert!(bearing.is_none());
    }

    #[test]
    fn test_calculate_frd_bearing_same_position() {
        let home = create_wgs84(37.7749, -122.4194, 10.0);
        let transformer = CoordinateTransformer::new(home);

        let pos = create_wgs84(37.7749, -122.4194, 50.0);

        let orientation = Orientation::<HomeNed>::tait_bryan_builder()
            .yaw(Angle::new::<degree>(0.0))
            .pitch(Angle::new::<degree>(0.0))
            .roll(Angle::new::<degree>(0.0))
            .build();

        // Should return error when UAV and target are at same position
        let result = transformer.calculate_frd_bearing(&pos, &orientation, &pos);
        assert!(result.is_err());
    }
}
