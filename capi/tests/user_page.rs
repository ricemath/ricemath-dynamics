//! C user-page coverage and executable examples.

use core::fmt::Write as _;
use std::{fs, path::PathBuf, process::Command};

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");
const HEADER: &str = include_str!("../include/ricemath_dynamics.h");

fn library_in(dir: &std::path::Path) -> std::io::Result<Option<PathBuf>> {
    let direct = dir.join("libricemath_dynamics_capi.a");
    if direct.is_file() {
        return Ok(Some(direct));
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            if let Some(found) = library_in(&path)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}

fn exports() -> Vec<&'static str> {
    HEADER
        .lines()
        .filter(|line| line.ends_with(';'))
        .filter_map(|line| {
            let (_, tail) = line.split_once("rm_dynamics_")?;
            let (name, _) = tail.split_once('(')?;
            (!name.contains(' ')).then_some(name)
        })
        .collect()
}

// Given the C guide, when read, then its user sections and footer appear in order.
#[test]
fn page_frame() {
    assert!(PAGE.starts_with("# "));
    let mut rest = PAGE;
    for field in [
        "**Languages:**",
        "## Install\n",
        "## Quick start\n",
        "## Functions\n",
        "## Errors\n",
        "## Number types\n",
        "## Accuracy\n",
        "## Release notes\n",
        "## Help\n",
        "## Technical notes\n",
        "https://justanyone.com",
        "<!-- user-page -->",
    ] {
        let (_, next) = rest
            .split_once(field)
            .unwrap_or_else(|| panic!("missing or misplaced {field}"));
        rest = next;
    }
    assert!(PAGE.trim_end().ends_with("<!-- user-page -->"));
    for banned in [
        "## Status",
        "## Why this route",
        "## Lint and tests",
        "PLAN.md",
        "dev-0",
        "mutants",
        "fixture",
        "route O",
        "route X",
        "names no overlap",
    ] {
        assert!(
            !PAGE.to_lowercase().contains(&banned.to_lowercase()),
            "banned {banned}"
        );
    }
}

// Given the header exports, when the guide is checked, then each has all seven fields and an index link.
#[test]
fn every_export_has_a_complete_section() {
    let names = exports();
    assert!(names.len() > 80);
    for name in names {
        let heading = format!("\n### `rm_dynamics_{name}`\n");
        assert_eq!(PAGE.matches(&heading).count(), 1, "section {name}");
        let (_, tail) = PAGE
            .split_once(&heading)
            .unwrap_or_else(|| panic!("{name}"));
        let section = tail.split("\n##").next().unwrap_or_default();
        let mut rest = section;
        for field in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            let label = format!("**{field}:**");
            let (_, next) = rest
                .split_once(&label)
                .unwrap_or_else(|| panic!("{name}: {label}"));
            rest = next;
        }
        assert!(
            section.contains("| Name | Type | Unit | Meaning | Limits |"),
            "inputs {name}"
        );
        assert!(
            section.contains("```c\n") && section.contains("Prints:\n```text\n"),
            "example {name}"
        );
        assert!(
            PAGE.contains(&format!("[`rm_dynamics_{name}`](#rm_dynamics_{name})")),
            "index {name}"
        );
        let declaration = HEADER
            .lines()
            .find(|line| line.ends_with(';') && line.contains(&format!("rm_dynamics_{name}(")))
            .unwrap_or_default();
        assert!(section.contains(declaration), "declaration {name}");
    }
}

// Given all printed C examples, when compiled together and run, then their exact output matches the guide.
#[cfg(all(unix, not(target_env = "musl")))]
#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn examples_print_the_documented_output() -> Result<(), Box<dyn core::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::current_exe()?
        .parent()
        .ok_or("test directory")?
        .join(format!("c-page-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let mut source = String::from(
        "#include <stdio.h>\n#include <stdint.h>\n#include <stdlib.h>\n#include <ricemath_dynamics.h>\n",
    );
    let mut expected = String::new();
    let mut calls = String::new();
    let mut count = 0;
    for block in PAGE.split("```c\n").skip(1) {
        let (code, tail) = block.split_once("```").ok_or("C block end")?;
        let Some(tail) = tail.strip_prefix("\nPrints:\n```text\n") else {
            continue;
        };
        let (printed, _) = tail.split_once("```").ok_or("text block end")?;
        if code.contains("int main(") {
            writeln!(source, "#define main example_{count}\n{code}\n#undef main")?;
        } else {
            writeln!(
                source,
                "static int example_{count}(void) {{\n{code}\nreturn 0;\n}}"
            )?;
        }
        writeln!(calls, "if (example_{count}() != 0) return 1;")?;
        expected.push_str(printed);
        count += 1;
    }
    assert!(count >= exports().len() + 2, "only {count} examples");
    writeln!(source, "int main(void) {{\n{calls}\nreturn 0;\n}}")?;
    fs::write(dir.join("examples.c"), source)?;
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|path| {
            matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("debug" | "release")
            )
        })
        .ok_or("build profile")?;
    let library = library_in(profile)?.ok_or("C static library")?;
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let compile = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root.join("include"))
        .arg(dir.join("examples.c"))
        .arg(library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(dir.join("examples"))
        .output()?;
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(dir.join("examples")).output()?;
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8(run.stdout)?, expected);
    Ok(())
}
