# Rust Primer

[![CI](https://github.com/deeplook/rust-primer/actions/workflows/ci.yml/badge.svg)](https://github.com/deeplook/rust-primer/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/deeplook/rust-primer)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-stable-orange?logo=rust)](https://www.rust-lang.org/tools/install)

A collection of small, self-contained Rust programs for learning the language and its everyday Cargo workflow on a local machine.

## Prerequisites

Install Rust with [rustup](https://rustup.rs). The repository’s `rust-toolchain.toml` selects stable Rust and installs the formatter and Clippy components automatically.

### macOS and Linux

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup update stable
```

Restart the shell, then verify the installation:

```bash
rustc --version
cargo --version
```

### Windows

Install `rustup-init.exe` from [rustup.rs](https://rustup.rs), restart PowerShell, then run `rustup update stable`.

## Installation and first lesson

```bash
git clone https://github.com/deeplook/rust-primer.git
cd rust-primer
cargo run --bin lesson_01_toolchain
```

Cargo downloads the few lesson dependencies on the first run, compiles them under `target/`, and reuses that cache later. No service, cloud account, credential, or network request is needed by a lesson after dependencies are fetched.

## Modules

Run any lesson with `cargo run --bin <name>`. Read them in order; each has a short module-level explanation and deterministic output.

### Foundations

| Binary | Topic |
|---|---|
| `lesson_01_toolchain` | Rust/cargo context; debug and release builds |
| `lesson_02_bindings_types` | bindings, mutability, shadowing, tuples |
| `lesson_03_functions_control_flow` | expressions, functions, `if`, `match` |
| `lesson_04_ownership_moves` | ownership, moves, `Copy`, return ownership |
| `lesson_05_borrowing_slices` | references, `String`, `&str`, slices |

### Modeling and errors

| Binary | Topic |
|---|---|
| `lesson_06_structs_enums_match` | structs, enums, exhaustive state handling |
| `lesson_07_collections_iterators` | `Vec`, `HashMap`, iterator adapters |
| `lesson_08_option_result` | absence, recoverable errors, `?` |
| `lesson_09_modules_tests_docs` | modules, integration tests, rustdoc/doctests |

### Abstractions

| Binary | Topic |
|---|---|
| `lesson_10_generics_traits` | generic types/functions, trait bounds, `Display` |
| `lesson_11_lifetimes` | relationships between borrowed references |
| `lesson_12_closures_iterators` | closure capture and iterator pipelines |
| `lesson_13_smart_pointers` | `Box` concepts, `Rc`, `RefCell` |

### Concurrency and async

| Binary | Topic |
|---|---|
| `lesson_14_threads_channels` | threads, `move`, channels, joining |
| `lesson_15_arc_mutex` | shared synchronized state across threads |
| `lesson_16_async_tokio` | `async`, `.await`, and `tokio::join!` |

### Ecosystem integration

| Binary | Topic |
|---|---|
| `lesson_17_serde_json` | typed JSON with Serde derives |
| `lesson_18_mini_cli` | a `clap` CLI using the shared task domain |

For example:

```bash
cargo run --bin lesson_16_async_tokio
cargo run --bin lesson_18_mini_cli -- sample
```

## Tooling you are learning

Cargo is the primary developer interface; there is deliberately no Makefile or wrapper task runner.

```bash
cargo check                                      # type-check quickly
cargo run --bin lesson_01_toolchain              # build and run one lesson
cargo fmt --check                                # verify rustfmt output
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features            # unit, integration, and smoke tests
cargo test --locked --doc                                 # runnable documentation examples
cargo doc --locked --no-deps --open                       # local API documentation
cargo build --locked --release                            # optimized binaries under target/release/
```

`tests/smoke_lessons.rs` launches every numbered binary in a fresh process and checks a stable output marker. `tests/domain.rs` covers the reusable task-domain behavior; the rustdoc example is covered by `cargo test --doc`.

### Optional Rust-native supply-chain tools

The core commands above need only rustup. For the checks used in CI, install these Rust binaries once:

```bash
cargo install cargo-nextest --locked
cargo install cargo-deny --locked
cargo install cargo-audit --locked

cargo nextest run --workspace --all-features
cargo deny check
cargo audit
```

`nextest` is a fast test runner; `cargo-deny` checks dependency licenses/advisories/sources; `cargo-audit` checks the RustSec advisory database. They complement, rather than replace, Cargo’s standard test and build commands.

## Docker

Docker is an optional clean-machine fallback. It builds all lesson binaries and dispatches the supplied binary name:

```bash
docker build -t rust-primer .
docker run --rm rust-primer lesson_01_toolchain
docker run --rm rust-primer lesson_18_mini_cli sample
```

## Notes

- Compiler errors are part of learning Rust. Lessons describe rejected ownership/borrowing patterns rather than embedding code that must be manually uncommented to fail.
- Lessons are intentionally network-free. Tokio arrives late so async concepts are not conflated with HTTP clients or services.
- A passing compiler, formatter, or linter does not substitute for understanding ownership and borrowing.
- CI verifies Linux. The toolchain/setup instructions include Windows but it is not manually verified here.

## Further reading

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust By Example](https://doc.rust-lang.org/rust-by-example/)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [Clippy](https://doc.rust-lang.org/clippy/)
- [rustfmt](https://github.com/rust-lang/rustfmt)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Tokio tutorial](https://tokio.rs/tokio/tutorial)
- [RustSec](https://rustsec.org/)
