//! Refactory 11: the two SIMD modules keep their one module-level `unsafe_code` expect, and the
//! lint baseline records exactly one site for each.

use std::fs;
use std::process::Command;

fn root(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn simd_modules_keep_their_unsafe_code_expect() {
    // Given the two SIMD modules, when read, then each has one inner expect naming unsafe_code
    // with a reason, and no `allow` of a lint.
    for path in ["src/simd/aarch64.rs", "src/simd/x86_64.rs"] {
        let text = root(path);
        assert_eq!(text.matches("#![expect(").count(), 1, "{path}");
        assert!(text.contains("reason = "), "{path}");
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
