//! Every function with a section in `docs/pages/functions.md` is in the validation report, or in
//! `NOT_IN_REPORT` with a reason. A name in both gives an error.

use std::fs;
use std::path::Path;

/// Documented functions that have no reference rows, with the reason. A function with an
/// "open fault" reason would also go here, with the numbers.
const NOT_IN_REPORT: [(&str, &str); 2] = [
    (
        "modes_work_len",
        "helper that gives the work length of `modes`; no reference rows",
    ),
    (
        "response_spectrum_total",
        "its fixture file has one placeholder row (zero record); no reference values, only property tests",
    ),
];

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display()))
}

/// The names of the `### name` sections; `Sdof::x` methods count as `sdof`.
fn documented() -> Vec<String> {
    let mut names: Vec<String> = read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| {
            let n = n.trim().trim_matches('`');
            if n.starts_with("Sdof::") { "sdof" } else { n }.to_string()
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The function names of the report file.
fn reported() -> Vec<String> {
    let mut names: Vec<String> = read("docs/validation-report.json")
        .lines()
        .filter_map(|l| l.strip_prefix("{\"function\":\""))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    names
}

fn check(documented: &[String], reported: &[String], skipped: &[(&str, &str)]) -> Vec<String> {
    let mut problems = Vec::new();
    for name in documented {
        let listed = skipped.iter().find(|(n, _)| n == name);
        match (reported.contains(name), listed) {
            (false, None) => {
                problems.push(format!("{name}: not in the report, not in NOT_IN_REPORT"));
            }
            (true, Some(_)) => problems.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            (false, Some((_, reason))) if reason.trim().is_empty() => {
                problems.push(format!("{name}: NOT_IN_REPORT with no reason"));
            }
            _ => {}
        }
    }
    for (name, _) in skipped {
        if !documented.iter().any(|d| d == name) {
            problems.push(format!("{name}: in NOT_IN_REPORT but not documented"));
        }
    }
    problems
}

#[test]
fn every_documented_function_is_in_the_report_or_listed() {
    let problems = check(&documented(), &reported(), &NOT_IN_REPORT);
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_check_finds_a_missing_function_and_a_double_entry() {
    let docs = vec!["a".to_string(), "b".to_string()];
    let report = vec!["a".to_string()];
    assert_eq!(check(&docs, &report, &[("b", "why")]).len(), 0);
    assert_eq!(check(&docs, &report, &[]).len(), 1);
    assert_eq!(
        check(&docs, &report, &[("a", "why"), ("b", "why")]).len(),
        1
    );
    assert_eq!(check(&docs, &report, &[("b", " ")]).len(), 1);
}
