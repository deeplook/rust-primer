//! Structs model data; enums model a closed set of meaningful states.

#[derive(Debug)]
struct Task {
    title: String,
    status: Status,
}

#[derive(Debug)]
enum Status {
    Todo,
    InProgress,
    Done,
}

fn status_label(status: &Status) -> &'static str {
    match status {
        Status::Todo => "todo",
        Status::InProgress => "in progress",
        Status::Done => "done",
    }
}

fn main() {
    let task = Task {
        title: String::from("learn enums"),
        status: Status::InProgress,
    };
    println!("task: {}", task.title);
    println!("task status: {}", status_label(&task.status));
    let _other_statuses = (Status::Todo, Status::Done);
}
