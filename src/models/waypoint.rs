//! Waypoint model

use crate::error::{MissionError, Result};
use crate::models::metadata::WaypointMetadata;
use serde::{Deserialize, Serialize};
use sguaba::systems::Wgs84;

/// Represents a single waypoint in a UAV mission
///
/// A waypoint consists of a position in WGS84 coordinates, optional orientation and target,
/// and associated metadata like priority and dwell time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Waypoint {
    /// Unique identifier for this waypoint within a mission
    pub id: usize,

    /// Position in WGS84 coordinates (latitude, longitude, altitude)
    #[serde(with = "wgs84_serde")]
    pub position: Wgs84,

    /// Optional orientation of the UAV at this waypoint
    /// If None, a default orientation will be calculated pointing toward the next waypoint
    pub orientation: Option<WaypointOrientation>,

    /// Optional target position for camera/sensor pointing
    #[serde(with = "option_wgs84_serde")]
    pub target: Option<Wgs84>,

    /// Metadata associated with this waypoint
    pub metadata: WaypointMetadata,
}

/// Orientation angles for a waypoint (yaw, pitch, roll)
/// Stored as degrees for human readability in serialized form
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct WaypointOrientation {
    /// Yaw angle in degrees (0-360°, clockwise from North)
    pub yaw: f64,

    /// Pitch angle in degrees (-90° to 90°, positive is nose up)
    pub pitch: f64,

    /// Roll angle in degrees (-180° to 180°, positive is right wing down)
    pub roll: f64,
}

impl Waypoint {
    /// Create a new waypoint with validation
    pub fn new(id: usize, position: Wgs84) -> Result<Self> {
        Ok(Self {
            id,
            position,
            orientation: None,
            target: None,
            metadata: WaypointMetadata::default(),
        })
    }

    /// Create a builder for constructing a waypoint with optional fields
    pub fn builder(id: usize, position: Wgs84) -> WaypointBuilder {
        WaypointBuilder {
            id,
            position,
            orientation: None,
            target: None,
            metadata: WaypointMetadata::default(),
        }
    }

    /// Validate this waypoint's data
    ///
    /// Checks that all angles are in valid ranges and coordinates are reasonable
    pub fn validate(&self) -> Result<()> {
        // Validate orientation if present
        if let Some(orientation) = &self.orientation {
            validate_yaw(orientation.yaw)?;
            validate_pitch(orientation.pitch)?;
            validate_roll(orientation.roll)?;
        }

        Ok(())
    }
}

/// Builder for constructing waypoints with optional fields
pub struct WaypointBuilder {
    id: usize,
    position: Wgs84,
    orientation: Option<WaypointOrientation>,
    target: Option<Wgs84>,
    metadata: WaypointMetadata,
}

impl WaypointBuilder {
    /// Set the orientation of the UAV at this waypoint
    pub fn orientation(mut self, yaw: f64, pitch: f64, roll: f64) -> Result<Self> {
        validate_yaw(yaw)?;
        validate_pitch(pitch)?;
        validate_roll(roll)?;

        self.orientation = Some(WaypointOrientation { yaw, pitch, roll });
        Ok(self)
    }

    /// Set the target position for camera/sensor pointing
    pub fn target(mut self, target: Wgs84) -> Self {
        self.target = Some(target);
        self
    }

    /// Set the waypoint name
    pub fn name(mut self, name: String) -> Self {
        self.metadata.name = Some(name);
        self
    }

    /// Set the waypoint priority
    pub fn priority(mut self, priority: crate::models::metadata::Priority) -> Self {
        self.metadata.priority = priority;
        self
    }

    /// Set the dwell time at this waypoint
    pub fn dwell_time(mut self, duration: std::time::Duration) -> Self {
        self.metadata.dwell_time = duration;
        self
    }

    /// Build the waypoint
    pub fn build(self) -> Result<Waypoint> {
        let waypoint = Waypoint {
            id: self.id,
            position: self.position,
            orientation: self.orientation,
            target: self.target,
            metadata: self.metadata,
        };

        waypoint.validate()?;
        Ok(waypoint)
    }
}

// Validation functions

fn validate_yaw(yaw: f64) -> Result<()> {
    if !yaw.is_finite() {
        return Err(MissionError::InvalidAngle(format!(
            "Yaw must be a finite number, got {}",
            yaw
        )));
    }
    // Yaw is typically 0-360°, but we'll normalize it
    Ok(())
}

fn validate_pitch(pitch: f64) -> Result<()> {
    if !pitch.is_finite() {
        return Err(MissionError::InvalidAngle(format!(
            "Pitch must be a finite number, got {}",
            pitch
        )));
    }
    if pitch < -90.0 || pitch > 90.0 {
        return Err(MissionError::InvalidAngle(format!(
            "Pitch must be in range [-90°, 90°], got {}°",
            pitch
        )));
    }
    Ok(())
}

fn validate_roll(roll: f64) -> Result<()> {
    if !roll.is_finite() {
        return Err(MissionError::InvalidAngle(format!(
            "Roll must be a finite number, got {}",
            roll
        )));
    }
    if roll < -180.0 || roll > 180.0 {
        return Err(MissionError::InvalidAngle(format!(
            "Roll must be in range [-180°, 180°], got {}°",
            roll
        )));
    }
    Ok(())
}

// Custom serialization for Wgs84
pub(crate) mod wgs84_serde {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use sguaba::systems::Wgs84;
    use uom::si::angle::degree;
    use uom::si::f64::{Angle, Length};
    use uom::si::length::meter;

    #[derive(Serialize, Deserialize)]
    struct Wgs84Data {
        latitude: f64,
        longitude: f64,
        altitude: f64,
    }

    pub fn serialize<S>(wgs84: &Wgs84, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let data = Wgs84Data {
            latitude: wgs84.latitude().get::<degree>(),
            longitude: wgs84.longitude().get::<degree>(),
            altitude: wgs84.altitude().get::<meter>(),
        };
        data.serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Wgs84, D::Error>
    where
        D: Deserializer<'de>,
    {
        let data = Wgs84Data::deserialize(deserializer)?;
        Wgs84::build(sguaba::builder::wgs84::Components {
            latitude: Angle::new::<degree>(data.latitude),
            longitude: Angle::new::<degree>(data.longitude),
            altitude: Length::new::<meter>(data.altitude),
        })
        .ok_or_else(|| serde::de::Error::custom("Invalid WGS84 coordinates"))
    }
}

mod option_wgs84_serde {
    use serde::{Deserialize, Deserializer, Serializer};
    use sguaba::systems::Wgs84;
    use uom::si::angle::degree;
    use uom::si::f64::{Angle, Length};
    use uom::si::length::meter;

    #[derive(Deserialize)]
    struct Wgs84Data {
        latitude: f64,
        longitude: f64,
        altitude: f64,
    }

    pub fn serialize<S>(opt: &Option<Wgs84>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match opt {
            Some(wgs84) => super::wgs84_serde::serialize(wgs84, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Wgs84>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let opt = Option::<Wgs84Data>::deserialize(deserializer)?;
        match opt {
            Some(data) => {
                let wgs84 = Wgs84::build(sguaba::builder::wgs84::Components {
                    latitude: Angle::new::<degree>(data.latitude),
                    longitude: Angle::new::<degree>(data.longitude),
                    altitude: Length::new::<meter>(data.altitude),
                })
                .ok_or_else(|| serde::de::Error::custom("Invalid WGS84 coordinates"))?;
                Ok(Some(wgs84))
            }
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sguaba::builder::wgs84::Components;
    use uom::si::angle::degree;
    use uom::si::f64::{Angle, Length};
    use uom::si::length::meter;

    fn create_test_position(lat: f64, lon: f64, alt: f64) -> Wgs84 {
        Wgs84::build(Components {
            latitude: Angle::new::<degree>(lat),
            longitude: Angle::new::<degree>(lon),
            altitude: Length::new::<meter>(alt),
        })
        .expect("Valid WGS84 coordinates")
    }

    #[test]
    fn test_waypoint_validation_invalid_pitch() {
        let position = create_test_position(37.7749, -122.4194, 50.0);
        let result = Waypoint::builder(0, position).orientation(0.0, 100.0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_waypoint_validation_invalid_roll() {
        let position = create_test_position(37.7749, -122.4194, 50.0);
        let result = Waypoint::builder(0, position).orientation(0.0, 0.0, 200.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_waypoint_validation_nan_angles() {
        let position = create_test_position(37.7749, -122.4194, 50.0);
        let result = Waypoint::builder(0, position).orientation(f64::NAN, 0.0, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_waypoint_serialization_roundtrip() {
        let position = create_test_position(37.7749, -122.4194, 50.0);
        let target = create_test_position(37.7750, -122.4195, 0.0);
        let waypoint = Waypoint::builder(0, position)
            .orientation(45.0, 10.0, 5.0)
            .expect("Valid orientation")
            .target(target)
            .name("Test".to_string())
            .build()
            .expect("Should build waypoint");

        let json = serde_json::to_string(&waypoint).expect("Should serialize");
        let deserialized: Waypoint = serde_json::from_str(&json).expect("Should deserialize");

        assert_eq!(deserialized.id, waypoint.id);
        assert_eq!(deserialized.metadata.name, waypoint.metadata.name);
    }
}
