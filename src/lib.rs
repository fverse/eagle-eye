//! Azimuth

pub mod models;
pub mod spatial;
pub mod validation;

pub mod error;

pub use error::{MissionError, Result};
pub use models::{Mission, Waypoint};
