//! Checks that README.md, the crates.io page of the crate, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Gives the byte position of a line that is exactly `heading`.
fn heading_at(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given the README, when it is read, then its first line is the crate name.
#[test]
fn first_line_is_the_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-dynamics"));
}

// Given the README, when its headings are read, then Install, Example and Citations come in order.
#[test]
fn install_example_and_citations_come_in_order() {
    let install = heading_at("## Install").expect("## Install");
    let example = heading_at("## Example").expect("## Example");
    let citations = heading_at("## Citations and licence").expect("## Citations and licence");
    assert!(install < example, "Install comes before Example");
    assert!(
        example < citations,
        "Example comes before Citations and licence"
    );
    assert!(README.contains("cargo add ricemath-dynamics"));
}

// Given the README, when the paragraph after the title is read, then it describes the calculations.
#[test]
fn introduction_comes_before_install() {
    let install = heading_at("## Install").expect("## Install");
    let intro = README.get(..install).unwrap_or_default();
    assert!(
        intro.contains("calculates"),
        "the introduction says what the crate calculates"
    );
}

// Given the README, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_repository_work_text() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

// Given the README, when Other languages exists, then it comes after Example and has each language.
#[test]
fn other_languages_follow_the_example() {
    let Some(other) = heading_at("## Other languages") else {
        return;
    };
    let example = heading_at("## Example").expect("## Example");
    assert!(example < other, "Other languages comes after Example");
    let mut last = other;
    for (heading, doc) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
    ] {
        let at = heading_at(heading).expect(heading);
        assert!(last <= at, "{heading} is in order");
        last = at;
        let section = README.get(at..).unwrap_or_default();
        let section = section.split("\n## ").next().unwrap_or_default();
        let section = section.get(heading.len()..).unwrap_or_default();
        let section = section.split("\n### ").next().unwrap_or_default();
        assert!(section.contains("Status: "), "{heading} has a status");
        assert!(
            section.contains(&format!("]({doc})")),
            "{heading} links {doc}"
        );
    }
}
