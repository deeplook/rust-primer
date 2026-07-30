//! Ownership moves non-`Copy` values; borrow or clone only when that fits the need.

fn consume(value: String) -> String {
    value
}

fn main() {
    let language = String::from("Rust");
    let returned = consume(language); // `language` moved into `consume`.
    let copied_number = 7_i32; // Integers implement `Copy`.

    println!("owned value: {returned}");
    println!("copied number: {copied_number}");
}
