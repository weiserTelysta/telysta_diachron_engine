//! Local adapter for the same stateless use case as Tauri.
use std::io::{self, Read};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut raw = String::new();
    io::stdin().take(257).read_to_string(&mut raw)?;
    match telysta_application::creation::language_creation_options(&raw) {
        Ok(report) => println!("{}", serde_json::to_string(&report)?),
        Err(error) => {
            eprintln!("{}", serde_json::to_string(&error)?);
            std::process::exit(1);
        }
    }
    Ok(())
}
