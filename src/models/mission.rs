//! Mission model

use crate::error::{MissionError, Result};
use crate::models::{MissionConstraints, MissionMetadata, Waypoint};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sguaba::systems::Wgs84;

/// Represents a complete UAV mission with all waypoints and configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    /// Mission name
    pub name: String,

    /// List of waypoints in mission order
    pub waypoints: Vec<Waypoint>,

    /// Home point / takeoff location in WGS84 coordinates
    #[serde(with = "super::waypoint::wgs84_serde")]
    pub home_point: Wgs84,

    /// Mission constraints (altitude limits, range, etc.)
    pub constraints: MissionConstraints,

    /// Mission metadata (description, author, timestamps)
    pub metadata: MissionMetadata,

    /// Audit log of all changes to this mission
    pub audit_log: Vec<AuditEntry>,
}

/// Represents a single entry in the mission audit log
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    /// When this action occurred
    pub timestamp: DateTime<Utc>,

    /// What action was performed
    pub action: AuditAction,

    /// Human-readable description of the action
    pub description: String,
}

/// Types of actions that can be logged in the audit trail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuditAction {
    Created,
    WaypointAdded(usize),
    WaypointRemoved(usize),
    WaypointModified(usize),
    ConstraintsModified,
    Optimized,
}

impl Mission {
    /// Create a new mission
    pub fn new(name: String, home_point: Wgs84) -> Result<Self> {
        validate_mission_name(&name)?;

        let now = Utc::now();
        let mut mission = Self {
            name: name.clone(),
            waypoints: Vec::new(),
            home_point,
            constraints: MissionConstraints::default(),
            metadata: MissionMetadata {
                description: None,
                created_at: now,
                modified_at: now,
                author: None,
                version: "1.0.0".to_string(),
            },
            audit_log: Vec::new(),
        };

        mission.add_audit_entry(AuditAction::Created, format!("Mission '{}' created", name));

        Ok(mission)
    }

    /// Add a waypoint to the mission
    pub fn add_waypoint(&mut self, waypoint: Waypoint) -> Result<()> {
        // Check for duplicate IDs
        if self.waypoints.iter().any(|w| w.id == waypoint.id) {
            return Err(MissionError::DuplicateWaypointId(waypoint.id));
        }

        // Validate the waypoint
        waypoint.validate()?;

        let waypoint_id = waypoint.id;
        self.waypoints.push(waypoint);
        self.metadata.modified_at = Utc::now();

        self.add_audit_entry(
            AuditAction::WaypointAdded(waypoint_id),
            format!("Added waypoint {}", waypoint_id),
        );

        Ok(())
    }

    /// Remove a waypoint by ID
    pub fn remove_waypoint(&mut self, id: usize) -> Result<Waypoint> {
        let index = self
            .waypoints
            .iter()
            .position(|w| w.id == id)
            .ok_or(MissionError::WaypointNotFound(id))?;

        let waypoint = self.waypoints.remove(index);
        self.metadata.modified_at = Utc::now();

        self.add_audit_entry(
            AuditAction::WaypointRemoved(id),
            format!("Removed waypoint {}", id),
        );

        Ok(waypoint)
    }

    /// Get a waypoint by ID
    pub fn get_waypoint(&self, id: usize) -> Option<&Waypoint> {
        self.waypoints.iter().find(|w| w.id == id)
    }

    /// Get a mutable waypoint by ID
    pub fn get_waypoint_mut(&mut self, id: usize) -> Option<&mut Waypoint> {
        self.waypoints.iter_mut().find(|w| w.id == id)
    }

    /// Get the audit log
    pub fn audit_log(&self) -> &[AuditEntry] {
        &self.audit_log
    }

    /// Add an entry to the audit log
    fn add_audit_entry(&mut self, action: AuditAction, description: String) {
        self.audit_log.push(AuditEntry {
            timestamp: Utc::now(),
            action,
            description,
        });
    }
}

/// Validate mission name contains only valid filename characters
fn validate_mission_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(MissionError::InvalidMissionName(
            "Mission name cannot be empty".to_string(),
        ));
    }

    // Check for invalid filename characters
    let invalid_chars = ['/', '\\', ':', '*', '?', '"', '<', '>', '|', '\0'];
    if name.chars().any(|c| invalid_chars.contains(&c)) {
        return Err(MissionError::InvalidMissionName(format!(
            "Mission name '{}' contains invalid characters. Avoid: / \\ : * ? \" < > |",
            name
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Waypoint;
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
    fn test_mission_add_duplicate_waypoint_id() {
        let home = create_test_position(37.7749, -122.4194, 10.0);
        let mut mission = Mission::new("Test".to_string(), home).expect("Should create mission");

        let position1 = create_test_position(37.7750, -122.4195, 50.0);
        let waypoint1 = Waypoint::new(0, position1).expect("Should create waypoint");
        mission
            .add_waypoint(waypoint1)
            .expect("Should add waypoint");

        let position2 = create_test_position(37.7751, -122.4196, 60.0);
        let waypoint2 = Waypoint::new(0, position2).expect("Should create waypoint");
        let result = mission.add_waypoint(waypoint2);

        assert!(result.is_err());
    }

    #[test]
    fn test_mission_remove_nonexistent_waypoint() {
        let home = create_test_position(37.7749, -122.4194, 10.0);
        let mut mission = Mission::new("Test".to_string(), home).expect("Should create mission");

        let result = mission.remove_waypoint(999);
        assert!(result.is_err());
    }

    #[test]
    fn test_mission_name_validation_empty() {
        let home = create_test_position(37.7749, -122.4194, 10.0);
        let result = Mission::new("".to_string(), home);
        assert!(result.is_err());
    }

    #[test]
    fn test_mission_name_validation_invalid_chars() {
        let home = create_test_position(37.7749, -122.4194, 10.0);
        let invalid_names = vec!["Mission/Test", "Mission\\Test", "Mission:Test"];

        for name in invalid_names {
            let result = Mission::new(name.to_string(), home);
            assert!(result.is_err(), "Name '{}' should be invalid", name);
        }
    }

    #[test]
    fn test_mission_serialization() {
        let home = create_test_position(37.7749, -122.4194, 10.0);
        let mut mission =
            Mission::new("Test Mission".to_string(), home).expect("Should create mission");

        let position = create_test_position(37.7750, -122.4195, 50.0);
        let waypoint = Waypoint::new(0, position).expect("Should create waypoint");
        mission.add_waypoint(waypoint).expect("Should add waypoint");

        let json = serde_json::to_string(&mission).expect("Should serialize");
        let deserialized: Mission = serde_json::from_str(&json).expect("Should deserialize");

        assert_eq!(deserialized.name, mission.name);
        assert_eq!(deserialized.waypoints.len(), mission.waypoints.len());
    }
}
