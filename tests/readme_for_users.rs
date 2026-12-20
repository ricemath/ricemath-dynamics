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

// Given the README, when its headings are read, then they come in the planned order.
#[test]
fn sections_come_in_order() {
    let mut last = 0;
    for heading in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_at(heading).expect(heading);
        assert!(last < at, "{heading} is in order");
        last = at;
    }
    assert!(README.contains("cargo add ricemath-dynamics"));
}

// Given the README, when its start is read, then the Languages line comes before Install.
#[test]
fn languages_line_comes_before_install() {
    let install = heading_at("## Install").expect("## Install");
    let at = README.find("**Languages:** ").expect("Languages line");
    assert!(at < install);
    assert!(heading_at("## Other languages").is_none());
}

// Given the README, when it is searched, then it has dated release notes and the footer.
#[test]
fn release_notes_and_footer() {
    assert!(README.contains("### Rust 0.1.2 (2026-12-14)"));
    assert!(README.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("not yet published"));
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

// Given the README, when its tables are listed, then none has four or more columns.
#[test]
fn no_table_has_four_or_more_columns() {
    let mut fenced = false;
    for line in README.lines() {
        fenced ^= line.starts_with("```");
        if !fenced && line.starts_with('|') {
            assert!(line.matches('|').count() <= 4, "wide table: {line}");
        }
    }
}

// Given the fenced Rust code and signatures of the README, when measured, then lines fit 72.
#[test]
fn rust_code_lines_are_at_most_72_characters() {
    let mut fence = None;
    let mut rust = false;
    for line in README.lines() {
        if let Some(language) = line.strip_prefix("```") {
            fence = if fence.is_some() {
                None
            } else {
                Some(language)
            };
            rust = false;
            continue;
        }
        rust |= line.starts_with("pub ") || fence.is_some_and(|f| f.starts_with("rust"));
        if fence.is_some() && rust {
            assert!(line.chars().count() <= 72, "long line: {line}");
        }
    }
}
