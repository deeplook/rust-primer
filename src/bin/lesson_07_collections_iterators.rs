//! Collections own many values; iterator adapters transform them lazily.

use std::collections::HashMap;

fn main() {
    let squares: Vec<_> = (1..=3).map(|number| number * number).collect();
    let mut scores = HashMap::from([("Ada", 8), ("Lin", 10)]);
    scores.insert("Sam", 9);
    let mut ordered: Vec<_> = scores.into_iter().collect();
    ordered.sort_unstable_by_key(|(name, _)| *name);

    println!("squares: {squares:?}");
    println!("ordered scores: {ordered:?}");
}
