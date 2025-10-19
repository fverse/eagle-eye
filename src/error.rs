use thiserror::Error;

/// Main error type for mission operations
#[derive(Debug, Error)]
pub enum MissionError {
    #[error("Waypoint {0} not found")]
    WaypointNotFound(usize),

    #[error("Invalid coordinate: {0}")]
    InvalidCoordinate(String),

    #[error("Invalid angle: {0}")]
    InvalidAngle(String),

    #[error("Invalid distance: {0}")]
    InvalidDistance(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Mission name '{0}' contains invalid characters")]
    InvalidMissionName(String),

    #[error("Duplicate waypoint ID: {0}")]
    DuplicateWaypointId(usize),

    #[error("Mission has no waypoints")]
    EmptyMission,
}

/// Result type alias for mission operations
pub type Result<T> = std::result::Result<T, MissionError>;
