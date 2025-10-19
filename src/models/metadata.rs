//! Metadata types for waypoints and missions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Priority level for waypoints
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Default for Priority {
    fn default() -> Self {
        Priority::Medium
    }
}

/// Camera settings for a waypoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraSettings {
    pub iso: Option<u32>,
    pub shutter_speed: Option<String>,
    pub aperture: Option<f64>,
}

/// Metadata associated with a waypoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaypointMetadata {
    pub name: Option<String>,
    pub priority: Priority,
    #[serde(with = "duration_serde")]
    pub dwell_time: Duration,
    pub camera_settings: Option<CameraSettings>,
}

impl Default for WaypointMetadata {
    fn default() -> Self {
        Self {
            name: None,
            priority: Priority::default(),
            dwell_time: Duration::from_secs(0),
            camera_settings: None,
        }
    }
}

/// Metadata associated with a mission
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionMetadata {
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub author: Option<String>,
    pub version: String,
}

// Custom serialization for Duration
mod duration_serde {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f64(duration.as_secs_f64())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let secs = f64::deserialize(deserializer)?;
        Ok(Duration::from_secs_f64(secs))
    }
}
