//! Generics express a family of types; traits state the capabilities required.

use rust_primer::domain::Priority;
use std::fmt;

struct Labelled<T> {
    value: T,
    priority: Priority,
}

impl<T: fmt::Display> fmt::Display for Labelled<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} ({})", self.value, self.priority)
    }
}

fn largest<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().max()
}

fn main() {
    let item = Labelled {
        value: "build",
        priority: Priority::High,
    };
    println!("display: {item}");
    println!("largest: {:?}", largest(&[3, 8, 5]));
}
