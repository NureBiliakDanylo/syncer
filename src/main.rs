mod adb;
mod standart;
mod confirm;

use adb::*;
use standart::*;
use confirm::*;
use clap::Parser;

#[derive(Parser)]
#[command(name = "syncer")]
pub struct Args {
    source: String,
    destination: String,
    #[arg(long)]
    device: Option<String>,
}

fn main() {
    let args = Args::parse();

    let source_is_adb = args.source.starts_with("adb:");
    let destination_is_adb = args.destination.starts_with("adb:");

    match (source_is_adb, destination_is_adb) {
        (false, true) => sync_to_adb(&args),
        (true, false) => sync_from_adb(&args),
        (true, true) => {
            println!("Error: Cannot sync from ADB to ADB.");
        }
        (false, false) => {
            sync_to_local(&args);
        }
    }
}