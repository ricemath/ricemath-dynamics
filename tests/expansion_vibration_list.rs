//! Form check of the function list `docs/expansion/vibration.md`: each function block has input ranges, a formula, three worked values and a source line.
#![cfg(test)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// One function block of the list.
struct Block {
    name: String,
    lines: Vec<String>,
}

/// The text of a file of the repository; `None` when the file is not in the unpacked package.
fn read(rel: &str) -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(path).ok()
}

/// All function blocks, with the part number of each.
fn blocks(text: &str) -> Vec<(usize, Block)> {
    let mut out: Vec<(usize, Block)> = Vec::new();
    let mut part = 0;
    for line in text.lines() {
        if line.starts_with("## ") {
            if line.starts_with("## Part ") {
                part += 1;
            } else {
                part = 0;
            }
        } else if let Some(name) = line.strip_prefix("### ") {
            if part > 0 {
                out.push((
                    part,
                    Block {
                        name: name.trim().to_string(),
                        lines: Vec::new(),
                    },
                ));
            }
        } else if let Some((_, b)) = out.last_mut() {
            b.lines.push(line.to_string());
        }
    }
    out
}

/// The faults of one block; empty when the block is complete.
fn faults(b: &Block) -> Vec<String> {
    let mut f = Vec::new();
    let inputs: Vec<&String> = b.lines.iter().filter(|l| l.starts_with("Input:")).collect();
    if inputs.is_empty() || inputs.iter().any(|l| !l.contains("range:")) {
        f.push("an input has no range".to_string());
    }
    if !b
        .lines
        .iter()
        .any(|l| l.starts_with("Formula:") && l.len() > 10)
    {
        f.push("no formula".to_string());
    }
    let worked = b
        .lines
        .iter()
        .filter(|l| l.starts_with("Worked:") && l.contains("->"))
        .count();
    if worked < 3 {
        f.push(format!("{worked} worked values, need 3"));
    }
    if !b.lines.iter().any(|l| {
        l.starts_with("Source:") || l.starts_with("Derivation:") || l.starts_with("Definition:")
    }) {
        f.push("no Source, Derivation or Definition line".to_string());
    }
    f.iter().map(|m| format!("{}: {m}", b.name)).collect()
}

/// The names of the public functions of `src/`.
fn src_names() -> Option<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    let mut stack: Vec<PathBuf> = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut seen = false;
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        seen = true;
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let t = fs::read_to_string(&p).unwrap_or_default();
                for l in t.lines() {
                    let l = l.trim_start();
                    if let Some(rest) = l.strip_prefix("pub fn ") {
                        let n: String = rest
                            .chars()
                            .take_while(|c| c.is_alphanumeric() || *c == '_')
                            .collect();
                        names.insert(n);
                    }
                }
            }
        }
    }
    seen.then_some(names)
}

#[test]
fn each_block_is_complete() {
    let Some(text) = read("docs/expansion/vibration.md") else {
        eprintln!("docs/expansion/vibration.md is not in this package: check skipped");
        return;
    };
    assert!(
        text.starts_with("# Vibration isolation: function list\n"),
        "first line"
    );
    let bl = blocks(&text);
    assert!(bl.len() >= 18, "about 20 functions, found {}", bl.len());
    let bad: Vec<String> = bl.iter().flat_map(|(_, b)| faults(b)).collect();
    assert!(bad.is_empty(), "faults: {bad:?}");
}

#[test]
fn names_are_unique_and_parts_are_sized() {
    let Some(text) = read("docs/expansion/vibration.md") else {
        eprintln!("docs/expansion/vibration.md is not in this package: check skipped");
        return;
    };
    let bl = blocks(&text);
    let mut seen = BTreeSet::new();
    for (_, b) in &bl {
        assert!(seen.insert(b.name.clone()), "name twice: {}", b.name);
        assert!(
            b.name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "not snake_case: {}",
            b.name
        );
    }
    let last = bl.iter().map(|(p, _)| *p).max().unwrap_or(0);
    for part in 1..=last {
        let n = bl.iter().filter(|(p, _)| *p == part).count();
        assert!(n <= 14, "part {part} has {n} functions, at most 14");
        assert!(
            part == last || n >= 10,
            "part {part} has {n} functions, at least 10"
        );
    }
}

#[test]
fn no_name_is_in_src_already() {
    let Some(text) = read("docs/expansion/vibration.md") else {
        eprintln!("docs/expansion/vibration.md is not in this package: check skipped");
        return;
    };
    let Some(names) = src_names() else {
        eprintln!("src/ is not in this package: check skipped");
        return;
    };
    assert!(
        names.contains("harmonic_response"),
        "the scan of src/ found no known function"
    );
    for (_, b) in blocks(&text) {
        assert!(
            !names.contains(&b.name),
            "{} is a public function of src/ already",
            b.name
        );
    }
}

#[test]
fn a_bad_sample_fails_and_names_the_function() {
    let sample = "# t\n## Part 1: x\n### sample_function\nInput: x (m), range: > 0\nFormula: y = 2 * x\n\
Worked: x=1 -> 2\nWorked: x=2 -> 4\nWorked: x=3 -> 6\nDerivation: doubling.\n";
    let good = blocks(sample);
    assert_eq!(faults(&good[0].1).len(), 0);
    let bad_text = sample.replace("Worked: x=2 -> 4\n", "");
    let bad = blocks(&bad_text);
    let f = faults(&bad[0].1);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].starts_with("sample_function:"), "{f:?}");
    let no_range = blocks(&sample.replace("range: > 0", "positive"));
    assert_ne!(faults(&no_range[0].1).len(), 0);
    let no_source = blocks(&sample.replace("Derivation: doubling.\n", ""));
    assert_ne!(faults(&no_source[0].1).len(), 0);
}
