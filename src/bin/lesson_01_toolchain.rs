//! Toolchain basics. Run with `cargo run --bin lesson_01_toolchain`.

fn main() {
    println!("Rust Primer {}", env!("CARGO_PKG_VERSION"));
    println!("Run lessons with: cargo run --bin lesson_01_toolchain");
    println!(
        "Use cargo check for a fast compile check and cargo build --release for optimized code."
    );
}
