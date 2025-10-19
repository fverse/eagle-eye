//! Azimuth CLI
//!
//! Command-line interface for the UAV mission planner.

use azimuth::Result;
use clap::Parser;

mod cli;

fn main() -> Result<()> {
    let args = cli::Args::parse();
    cli::execute(args)
}
