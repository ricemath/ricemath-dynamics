//! The names of the plain public functions: each one is in the pins and in the edge test.
//! A name that is not there needs a row in `docs/validation-gaps.tsv` or a line `// not here: NAME: REASON` in the test.
//! The validation report has its own test: `tests/validation_report_coverage.rs`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_dynamics_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(path).unwrap_or_default()
}

/// The text of each file in a folder of the repository; empty when the folder is not there.
fn read_folder(name: &str) -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|file| fs::read_to_string(file.ok()?.path()).ok())
        .collect()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// The plain functions of the C header and of the register of the sources; empty in the crate package.
fn plain_functions() -> BTreeSet<String> {
    // Generated forms inherit the plain function's pins and edge coverage.
    let generated = read_folder("src/generated");
    let generated: BTreeSet<&str> = generated
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter_map(|line| line.split_once('(').map(|(name, _)| name))
        .collect();
    let header = read_folder("capi/include");
    let register = read_folder("docs/bibliography/functions.d");
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let entries: Vec<String> = entries
        .map(|name| name.replace("Sdof::", "sdof_"))
        .collect();
    let all: BTreeSet<&str> = exports
        .chain(entries.iter().map(String::as_str))
        .filter(|name| !generated.contains(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

/// The names with a reason in `docs/validation-gaps.tsv` (`function`, tab, reason; the first line is a comment).
fn gaps() -> BTreeSet<String> {
    read("docs/validation-gaps.tsv")
        .lines()
        .skip(1)
        .filter_map(|line| {
            let (name, reason) = line.split_once('\t')?;
            (!reason.trim().is_empty()).then(|| name.to_string())
        })
        .collect()
}

fn missing(text: &str) -> Vec<String> {
    // The C name `sdof_new` is the method `Sdof::new`.
    let text = text.replace("Sdof::", "sdof_");
    let there: BTreeSet<&str> = words(&text).collect();
    let gaps = gaps();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()) && !gaps.contains(name))
        .collect()
}

#[test]
fn each_function_has_a_pin_and_an_edge_test() {
    let pins = read("tests/plain_api_unchanged.rs") + &read("tests/data/plain_api.txt");
    for (what, text) in [
        ("the pins (tests/plain_api_unchanged.rs and its data)", pins),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}
