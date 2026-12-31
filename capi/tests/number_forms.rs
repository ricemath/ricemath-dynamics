//! Coverage and edge cases for the generated C number forms.

use std::{path::Path, process::Command};

// Given the shared index, when C coverage is checked, then every form exists or has a reason.
#[test]
fn index_coverage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let status = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(status.success());
}
