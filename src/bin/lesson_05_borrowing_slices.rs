//! References let functions inspect data without taking ownership.

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut phrase = String::from("borrow slices safely");
    phrase.push('!');
    println!("first word: {}", first_word(&phrase));
    println!("whole string: {phrase}");
}
