//! Lifetimes describe how borrowed references relate, not how long allocations live.

fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

fn main() {
    let first = "borrow";
    let second = "ownership";
    println!("longest: {}", longest(first, second));
}
