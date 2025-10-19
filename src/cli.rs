use crate::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "azimuth")]
#[command(about = "Azimuth - AI-enabled UAV mission planning tool", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create a new mission
    New {
        /// Home point latitude
        #[arg(long)]
        lat: f64,
        /// Home point longitude
        #[arg(long, allow_hyphen_values = true)]
        lon: f64,
        /// Home point altitude
        #[arg(long)]
        alt: f64,
        /// Mission name
        name: String,
    },
}

pub fn execute(args: Args) -> Result<()> {
    match args.command {
        Command::New {
            lat,
            lon,
            alt,
            name,
        } => {
            println!("Creating new mission: {}", name);
            println!("Home point: ({}, {}, {})", lat, lon, alt);
            Ok(())
        }
    }
}
