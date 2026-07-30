//! Functions are expressions; `match` makes alternatives explicit.

fn classify(number: i32) -> &'static str {
    if number % 2 == 0 { "even" } else { "odd" }
}

fn main() {
    let value = 4;
    let label = match classify(value) {
        "even" => "even",
        _ => "odd",
    };
    println!("classification: {label}");
}
