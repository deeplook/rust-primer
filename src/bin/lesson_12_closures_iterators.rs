//! Closures can capture local values; iterators express a data pipeline.

fn main() {
    let limit = 6;
    let total: i32 = (1..=limit).filter(|number| number % 2 == 0).sum();
    let add_limit = |number| number + limit;
    println!("total: {total}");
    println!("closure result: {}", add_limit(3));
}
