use std::{
    process::{Command, Stdio},
    time::Duration,
};

use wait_timeout::ChildExt;

const LESSONS: &[(&str, &str)] = &[
    ("lesson_01_toolchain", "cargo run --bin lesson_01_toolchain"),
    ("lesson_02_bindings_types", "shadowed number: 6"),
    ("lesson_03_functions_control_flow", "classification: even"),
    ("lesson_04_ownership_moves", "owned value: Rust"),
    ("lesson_05_borrowing_slices", "first word: borrow"),
    ("lesson_06_structs_enums_match", "task status: in progress"),
    ("lesson_07_collections_iterators", "squares: [1, 4, 9]"),
    ("lesson_08_option_result", "parsed priority: high"),
    (
        "lesson_09_modules_tests_docs",
        "summary: 1 completed, 1 remaining",
    ),
    ("lesson_10_generics_traits", "display: build (high)"),
    ("lesson_11_lifetimes", "longest: ownership"),
    ("lesson_12_closures_iterators", "total: 12"),
    ("lesson_13_smart_pointers", "shared note: learn Rc"),
    ("lesson_14_threads_channels", "worker results: [2, 4, 6]"),
    ("lesson_15_arc_mutex", "counter: 4"),
    ("lesson_16_async_tokio", "joined: [first, second]"),
    ("lesson_17_serde_json", "round trip title: serialize"),
    ("lesson_18_mini_cli", "sample: 2 completed, 1 remaining"),
];

#[test]
fn every_numbered_lesson_runs_cleanly() {
    for &(name, marker) in LESSONS {
        let mut child = Command::new(assert_cmd::cargo::cargo_bin(name))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| panic!("{name} should start: {error}"));
        let status = child
            .wait_timeout(Duration::from_secs(5))
            .expect("process should be waitable")
            .unwrap_or_else(|| {
                child.kill().expect("hung lesson should be killable");
                panic!("{name} exceeded its five-second smoke-test timeout")
            });
        let output = child
            .wait_with_output()
            .expect("completed lesson should yield output");
        assert!(status.success(), "{name} failed: {output:?}");
        let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
        assert!(
            stdout.contains(marker),
            "{name} did not contain {marker:?}: {stdout}"
        );
    }
}
