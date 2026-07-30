//! `Arc<Mutex<T>>` shares synchronized mutable state across threads.

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0_u32));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                let mut value = counter
                    .lock()
                    .expect("a worker must not panic while holding the lock");
                *value += 1;
            })
        })
        .collect();
    for handle in handles {
        handle.join().expect("worker should not panic");
    }
    println!(
        "counter: {}",
        counter.lock().expect("lock should be available")
    );
}
