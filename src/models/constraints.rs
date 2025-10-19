//! Mission constraints

use serde::{Deserialize, Serialize};
use uom::si::f64::Length;
use uom::si::length::meter;

/// Constraints that define the operational limits of a mission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionConstraints {
    /// Maximum altitude above the WGS84 ellipsoid (meters)
    #[serde(with = "length_serde")]
    pub max_altitude: Length,

    /// Maximum total mission range/distance (meters)
    #[serde(with = "length_serde")]
    pub max_range: Length,

    /// Maximum distance for a single segment between waypoints (meters)
    #[serde(with = "length_serde")]
    pub max_segment_distance: Length,

    /// Minimum clearance above terrain (meters)
    #[serde(with = "length_serde")]
    pub min_terrain_clearance: Length,
}

impl Default for MissionConstraints {
    fn default() -> Self {
        Self {
            // FAA Part 107 limit for recreational/commercial UAVs
            max_altitude: Length::new::<meter>(120.0),

            // 5km default maximum range
            max_range: Length::new::<meter>(5000.0),

            // 1km default maximum segment distance
            max_segment_distance: Length::new::<meter>(1000.0),

            // 30m default minimum terrain clearance
            min_terrain_clearance: Length::new::<meter>(30.0),
        }
    }
}

// Custom serialization for Length (store as meters)
mod length_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use uom::si::f64::Length;
    use uom::si::length::meter;

    pub fn serialize<S>(length: &Length, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        length.get::<meter>().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Length, D::Error>
    where
        D: Deserializer<'de>,
    {
        let meters = f64::deserialize(deserializer)?;
        Ok(Length::new::<meter>(meters))
    }
}
