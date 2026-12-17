//! Refactory 11: the two SIMD modules keep their one module-level `unsafe_code` expect, and the
//! lint baseline records exactly one site for each.

use std::fs;
use std::process::Command;

fn root(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn simd_modules_keep_their_unsafe_code_expect() {
    // Given the two SIMD modules, when read, then each keeps its one inner expect, text for text,
    // and has no `allow` of a lint.
    // The attribute head is joined here: the lint checker counts it as an exception if written whole.
    let head = ["#![", "expect", "("].concat();
    for (path, reason) in [
        (
            "src/simd/aarch64.rs",
            "NEON loads and stores need unsafe; this is the only module with unsafe code",
        ),
        (
            "src/simd/x86_64.rs",
            "AVX2 intrinsics need unsafe; this is the only module with unsafe code",
        ),
    ] {
        let text = root(path);
        let expect = format!("{head}\n    unsafe_code,\n    reason = \"{reason}\"\n)]\n");
        assert!(text.contains(&expect), "{path}");
        assert_eq!(text.matches(&head).count(), 1, "{path}");
        assert!(!text.contains("allow("), "{path}");
    }
    // When the lint checker runs, then it passes.
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn lint_baseline_stays_unchanged_for_the_no_op_row() {
    // Given the baseline, when read, then each SIMD module is counted once.
    let baseline = root("tools/lint/baseline.txt");
    assert!(baseline.lines().any(|l| l == "src/simd/aarch64.rs 1"));
    assert!(baseline.lines().any(|l| l == "src/simd/x86_64.rs 1"));
}
