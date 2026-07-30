//! A small CLI combines typed arguments with the shared task domain.

use clap::{Parser, Subcommand};
use rust_primer::domain::{Priority, Task, summarize_tasks};

#[derive(Debug, Parser)]
#[command(about = "Summarize Rust Primer sample tasks")]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    Sample,
}

fn sample_tasks() -> [Task; 3] {
    [
        Task::new("read", Priority::High, true),
        Task::new("test", Priority::Medium, true),
        Task::new("ship", Priority::Low, false),
    ]
}

fn main() {
    let args = Args::parse();
    match args.command.unwrap_or(Command::Sample) {
        Command::Sample => println!("sample: {}", summarize_tasks(&sample_tasks())),
    }
}
