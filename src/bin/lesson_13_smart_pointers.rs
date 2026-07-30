//! `Rc` shares ownership; `RefCell` checks mutable borrows at runtime.

use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let boxed_number = Box::new(42);
    let note = Rc::new(RefCell::new(String::from("learn Rc")));
    let first_owner = Rc::clone(&note);
    first_owner.borrow_mut().push_str(" and RefCell");
    println!("boxed number: {boxed_number}");
    println!("shared note: {}", note.borrow());
    println!("owners: {}", Rc::strong_count(&note));
}
