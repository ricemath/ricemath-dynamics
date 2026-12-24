//! Each function that `docs/uncertainty-scope.md` marks as in scope has an uncertain form in COBOL:
//! a row in `RM-FUNCTIONS-U` of `cobol/copy/RMUNCERT.cpy` and a literal call of its `_propagate`
//! function in `cobol/copy/RMUNCALL.cpy`. Each function of the reference file has such a row too.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// C name part of every in-scope function: `Sdof::new` gives `sdof_new`.
fn in_scope() -> Vec<String> {
    read("docs/uncertainty-scope.md")
        .lines()
        .filter(|l| l.starts_with("| `") && l.contains("| in scope |"))
        .filter_map(|l| l.split('`').nth(1))
        .map(|n| n.replace("::", "_").to_lowercase())
        .collect()
}

#[test]
fn every_function_in_scope_has_a_cobol_entry() {
    let names = in_scope();
    assert!(names.len() >= 18, "scope list read: {names:?}");
    let cpy = read("cobol/copy/RMUNCERT.cpy");
    let calls = read("cobol/copy/RMUNCALL.cpy");
    let missing: Vec<_> = names
        .iter()
        .filter(|n| {
            !cpy.contains(&format!("VALUE \"{n} "))
                || !calls.contains(&format!("\"rm_dynamics_{n}_propagate\""))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "no uncertain form in COBOL: {missing:?}"
    );
}

#[test]
fn every_function_of_the_reference_file_has_a_cobol_entry() {
    let cpy = read("cobol/copy/RMUNCERT.cpy");
    for line in read("tests/data/uncertain_reference.tsv").lines() {
        let Some(name) = line.split('\t').next().filter(|_| !line.starts_with('#')) else {
            continue;
        };
        let name = name.strip_suffix("_3").unwrap_or(name);
        assert!(
            cpy.contains(&format!("VALUE \"{name} ")),
            "no entry for {name}"
        );
    }
}

#[test]
fn the_example_program_and_the_replay_use_the_copybooks() {
    for f in ["cobol/examples/uncertain.cob", "cobol/tests/replay_u.cob"] {
        let text = read(f);
        assert!(
            text.contains("COPY RMUNCERT.") && text.contains("COPY RMUNCALL."),
            "{f}"
        );
    }
    assert!(read("cobol/run_tests.sh").contains("replay_u"));
}
