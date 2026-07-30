//! Serde derives encode/decode typed data without hand-writing a parser.

use rust_primer::domain::{Priority, Task};

fn main() -> Result<(), serde_json::Error> {
    let task = Task::new("serialize", Priority::Medium, false);
    let json = serde_json::to_string(&task)?;
    let round_trip: Task = serde_json::from_str(&json)?;
    println!("json: {json}");
    println!("round trip title: {}", round_trip.title);
    Ok(())
}
