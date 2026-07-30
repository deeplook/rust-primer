//! Bindings, shadowing, mutability, and compound types.

fn main() {
    let number = 3;
    let number = number * 2; // Shadowing creates a new immutable binding.
    let mut label = String::from("draft");
    label.push_str(" task");
    let coordinates: (i32, i32) = (4, 7);

    println!("shadowed number: {number}");
    println!("mutable label: {label}");
    println!("tuple: ({}, {})", coordinates.0, coordinates.1);
}
