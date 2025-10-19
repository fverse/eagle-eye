//! Coordinate system definitions

use sguaba::system;

// Define our coordinate systems using sguaba's system! macro

system! {
    /// Home NED (North-East-Down) coordinate system
    ///
    /// This is the primary reference frame for the mission, centered at the home point
    /// (typically the takeoff location). All waypoints are ultimately referenced relative
    /// to this coordinate system.
    ///
    /// - North: Positive X axis points towards true North
    /// - East: Positive Y axis points towards East
    /// - Down: Positive Z axis points towards the center of the Earth
    ///
    /// This is an earth-bound coordinate system, meaning two observers at the same location
    /// but facing different directions will measure the same NED coordinates to a given point.
    pub struct HomeNed using NED
}

system! {
    /// UAV FRD (Forward-Right-Down) coordinate system
    ///
    /// This is the body frame of the UAV, centered at the UAV's center of mass.
    /// It moves and rotates with the UAV.
    ///
    /// - Forward: Positive X axis points in the direction of UAV travel (nose direction)
    /// - Right: Positive Y axis points to the right of the UAV (right wing direction)
    /// - Down: Positive Z axis points through the belly of the UAV
    ///
    /// This is a body-fixed coordinate system, meaning it rotates with the UAV's orientation.
    /// Two UAVs at the same location but facing different directions will measure different
    /// FRD coordinates to the same point.
    ///
    /// This coordinate system is used for:
    /// - Camera/sensor pointing calculations
    /// - UAV orientation representation
    /// - Target acquisition in the UAV's reference frame
    pub struct DroneFrd using FRD
}

system! {
    /// Waypoint NED coordinate system
    ///
    /// This is a local NED coordinate system centered at a specific waypoint.
    /// It's used for calculating bearings and distances relative to that waypoint.
    ///
    /// - North: Positive X axis points towards true North
    /// - East: Positive Y axis points towards East
    /// - Down: Positive Z axis points towards the center of the Earth
    ///
    /// Like HomeNed, this is an earth-bound coordinate system, but with a different origin.
    /// This allows us to perform local calculations around a waypoint without converting
    /// everything back to the home point.
    ///
    /// This coordinate system is used for:
    /// - Calculating bearings between waypoints
    /// - Local path planning around a waypoint
    /// - Orientation calculations relative to a waypoint
    pub struct WaypointNed using NED
}

#[cfg(test)]
mod tests {
    use super::*;
    use sguaba::Coordinate;

    #[test]
    fn test_coordinate_system_type_safety() {
        // Compile-time test: verify that different coordinate systems are distinct types
        // This test mainly serves as documentation that the type system prevents mixing frames
        let _home: Coordinate<HomeNed> = Coordinate::origin();
        let _uav: Coordinate<DroneFrd> = Coordinate::origin();
        let _waypoint: Coordinate<WaypointNed> = Coordinate::origin();

        // The following would not compile (type mismatch):
        // let _: Coordinate<DroneFrd> = _home;
        // let _: Coordinate<WaypointNed> = _home;
    }
}
