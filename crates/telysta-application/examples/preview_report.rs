//! Local stdin/stdout adapter for checking the same use case as Tauri.
use std::io::{self, Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut raw = String::new();
    io::stdin().take(8193).read_to_string(&mut raw)?;
    match telysta_application::preview::preview_language(&raw) {
        Ok(report) => println!("{}", serde_json::to_string(&report)?),
        Err(error) => {
            eprintln!("{}", serde_json::to_string(&error)?);
            std::process::exit(1);
        }
    }
    Ok(())
}
