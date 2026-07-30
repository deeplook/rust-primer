//! Async tasks yield at `.await`; they are not one OS thread per task.

use tokio::time::{Duration, sleep};

async fn named(name: &'static str) -> &'static str {
    sleep(Duration::from_millis(1)).await;
    name
}

#[tokio::main]
async fn main() {
    let (first, second) = tokio::join!(named("first"), named("second"));
    println!("joined: [{first}, {second}]");
}
