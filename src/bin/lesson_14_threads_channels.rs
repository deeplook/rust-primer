//! Threads run independently; channels transfer owned values safely.

use std::sync::mpsc;
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();
    let handles: Vec<_> = (1..=3)
        .map(|number| {
            let sender = sender.clone();
            thread::spawn(move || sender.send(number * 2).expect("receiver remains alive"))
        })
        .collect();
    drop(sender);
    for handle in handles {
        handle.join().expect("worker should not panic");
    }
    let mut results: Vec<_> = receiver.into_iter().collect();
    results.sort_unstable();
    println!("worker results: {results:?}");
}
