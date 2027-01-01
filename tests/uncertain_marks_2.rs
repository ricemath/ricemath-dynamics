//! The five dynamics functions of task DYN-UNCERTAIN-REST-2 have no `to do` in the column `reason`.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 5] = [
    ("damping", "modal_damping_matrix"),
    ("damping", "modal_damping_ratios"),
    ("modal", "participation"),
    ("modal", "srss"),
    ("modes", "modes"),
];

#[test]
fn no_function_of_the_task_says_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let path = root.join(format!("docs/number-forms/{module}.tsv"));
        let text = std::fs::read_to_string(&path).expect("list of the module");
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line absent"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason says `to do`"
        );
    }
}
