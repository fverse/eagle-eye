use crate::{
    spatial::{CoordinateTransformer, HomeNed},
    Waypoint,
};
use sguaba::{systems::Ecef, Bearing, Coordinate};
use uom::si::f64::Length;
use uom::si::length::meter;

pub struct PathCalculator {
    transformer: CoordinateTransformer,
}

impl PathCalculator {
    /// Create a new PathCalculator with the given coordinate transformer
    pub fn new(transformer: CoordinateTransformer) -> Self {
        Self { transformer }
    }

    pub fn segment_distance(&self, from: &Waypoint, to: &Waypoint) -> Length {
        let from_ecf = Coordinate::<Ecef>::from_wgs84(&from.position);
        let to_ecef = Coordinate::<Ecef>::from_wgs84(&to.position);
        let distance = to_ecef - from_ecf;
        distance.magnitude()
    }

    pub fn segment_bearing(&self, from: &Waypoint, to: &Waypoint) -> Option<Bearing<HomeNed>> {
        self.transformer
            .calculate_bearing_ned(&from.position, &to.position)
    }

    pub fn total_path_length(&self, waypoints: &[Waypoint]) -> Length {
        if waypoints.len() < 2 {
            return Length::new::<meter>(0.0);
        }

        let mut total = Length::new::<meter>(0.0);

        // Iterate through consecutive pairs of waypoints
        for window in waypoints.windows(2) {
            let from = &window[0];
            let to = &window[1];

            total = total + self.segment_distance(from, to);
        }

        total
    }

    /// Calculate altitude change between two waypoints
    ///
    /// Returns positive value for climbing, negative for descending
    pub fn altitude_change(&self, from: &Waypoint, to: &Waypoint) -> Length {
        to.position.altitude() - from.position.altitude()
    }
}
