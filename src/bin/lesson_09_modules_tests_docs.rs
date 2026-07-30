//! Modules collect related public APIs. Run `cargo test --doc` for library documentation examples.

use rust_primer::domain::{Priority, Task, summarize_tasks};

fn main() {
    let tasks = [
        Task::new("read docs", Priority::Medium, true),
        Task::new("run tests", Priority::High, false),
    ];
    println!("summary: {}", summarize_tasks(&tasks));
}
