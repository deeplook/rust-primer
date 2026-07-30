//! `Option` represents absence; `Result` represents a recoverable failure.

use rust_primer::domain::parse_priority;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let priority = parse_priority("HIGH")?;
    let notes = ["remember ownership"];
    let absent = notes.iter().find(|note| note.contains("async")).copied();
    println!("parsed priority: {priority}");
    println!("optional note: {}", absent.unwrap_or("none"));
    Ok(())
}
