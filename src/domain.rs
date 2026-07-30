//! A deliberately small task domain for lessons about modules, errors, traits, and CLI data.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A task priority accepted by the lesson parsers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl fmt::Display for Priority {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        };
        formatter.write_str(text)
    }
}

/// A small value object shared by later examples.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub title: String,
    pub priority: Priority,
    pub completed: bool,
}

impl Task {
    /// Constructs a task from a title and its current state.
    pub fn new(title: impl Into<String>, priority: Priority, completed: bool) -> Self {
        Self {
            title: title.into(),
            priority,
            completed,
        }
    }
}

/// Errors produced by the deliberately explicit priority parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskError {
    UnknownPriority(String),
}

impl fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPriority(value) => write!(formatter, "unknown priority: {value}"),
        }
    }
}

impl std::error::Error for TaskError {}

/// Parses a priority without making case part of the lesson's business rule.
pub fn parse_priority(value: &str) -> Result<Priority, TaskError> {
    match value.to_ascii_lowercase().as_str() {
        "low" => Ok(Priority::Low),
        "medium" => Ok(Priority::Medium),
        "high" => Ok(Priority::High),
        _ => Err(TaskError::UnknownPriority(value.into())),
    }
}

/// Returns a stable, human-readable count of task state.
///
/// ```
/// use rust_primer::domain::{summarize_tasks, Priority, Task};
/// let tasks = [Task::new("Read", Priority::Low, true)];
/// assert_eq!(summarize_tasks(&tasks), "1 completed, 0 remaining");
/// ```
pub fn summarize_tasks(tasks: &[Task]) -> String {
    let completed = tasks.iter().filter(|task| task.completed).count();
    format!(
        "{completed} completed, {} remaining",
        tasks.len() - completed
    )
}
