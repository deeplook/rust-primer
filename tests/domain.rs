use rust_primer::domain::{Priority, Task, TaskError, parse_priority, summarize_tasks};

#[test]
fn parses_known_priority_case_insensitively() {
    assert_eq!(parse_priority("HIGH"), Ok(Priority::High));
}

#[test]
fn reports_unknown_priority() {
    assert_eq!(
        parse_priority("urgent"),
        Err(TaskError::UnknownPriority("urgent".into()))
    );
}

#[test]
fn summarizes_tasks_by_completed_state() {
    let tasks = [
        Task::new("Read the book", Priority::High, true),
        Task::new("Run clippy", Priority::Low, false),
        Task::new("Write a test", Priority::Medium, true),
    ];

    assert_eq!(summarize_tasks(&tasks), "2 completed, 1 remaining");
}
