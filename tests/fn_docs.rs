//! Public-function documentation lint behavior, exercised through its command line.

#[cfg(unix)]
mod tool_present;

use std::fs;
use std::process::{Command, Output};

/// Runs the repository checker `tools/lint/check_fn_docs.py`; Unix only.
#[cfg(unix)]
fn check(root: &std::path::Path) -> Output {
    Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .arg(root)
        .output()
        .unwrap()
}

#[cfg(unix)]
#[test]
fn public_function_sections_are_required() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = std::env::temp_dir().join(format!("fn-docs-{}", std::process::id()));
    fs::create_dir_all(root.join("src/nested")).unwrap();
    // Given a public function without rustdoc, when checked, then report its line and sections.
    fs::write(root.join("src/nested/api.rs"), "pub fn missing() {}\n").unwrap();
    let output = check(&root);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("src/nested/api.rs:1"));
    for section in ["# Usage", "# Examples", "# See also"] {
        assert!(diagnostic.contains(section));
    }
    assert!(!diagnostic.contains("# Errors"));

    // Given complete docs, when checking const functions and methods, then accept them.
    let docs = "/// # Usage\n/// Call it.\n/// # Examples\n/// ```\n/// pub fn example() {}\n/// ```\n/// # See also\n/// Related items.\n";
    let complete = format!(
        "{docs}#[must_use]\npub const fn size() -> usize {{ 0 }}\nimpl Api {{\n{docs}pub fn value(&self) -> usize {{ 0 }}\n}}\npub(crate) fn helper() -> Result<(), ()> {{ Ok(()) }}\n"
    );
    fs::write(root.join("src/nested/api.rs"), &complete).unwrap();
    assert!(check(&root).status.success());

    // Given each required section is removed alone, when checked, then name that section.
    for section in ["# Usage", "# Examples", "# See also"] {
        fs::write(
            root.join("src/nested/api.rs"),
            complete.replace(section, "# Other"),
        )
        .unwrap();
        let output = check(&root);
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8(output.stdout).unwrap().contains(section));
    }

    // Given comments and literals containing declarations, when checked, then ignore them.
    fs::write(
        root.join("src/nested/api.rs"),
        "/* outer /* nested */ pub fn comment() {} */\nconst TEXT: &str = r###\"\npub fn literal() {}\n\"###;\n",
    )
    .unwrap();
    assert!(check(&root).status.success());

    // Given a multiline Result signature, when Errors is absent, then reject only that section.
    let fallible = format!(
        "{docs}pub fn fallible<T>(\n    value: T,\n) -> core::result::Result<T, ()>\nwhere T: Copy,\n{{ Ok(value) }}\n"
    );
    fs::write(root.join("src/nested/api.rs"), &fallible).unwrap();
    let output = check(&root);
    assert_eq!(output.status.code(), Some(1));
    let diagnostic = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostic.contains("missing # Errors"));
    assert!(!diagnostic.contains("missing # Usage"));
    fs::write(
        root.join("src/nested/api.rs"),
        format!("/// # Errors\n{fallible}"),
    )
    .unwrap();
    assert!(check(&root).status.success());

    // Given headings only inside an example, when checked, then they do not count as sections.
    fs::write(
        root.join("src/nested/api.rs"),
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn incomplete() {}\n",
    )
    .unwrap();
    assert_eq!(check(&root).status.code(), Some(1));

    fs::write(root.join("src/nested/api.rs"), &complete).unwrap();

    // Given generated forms with inherited docs, when checked, then skip those declarations.
    fs::create_dir_all(root.join("src/generated")).unwrap();
    fs::write(
        root.join("src/generated/forms.rs"),
        "pub fn inherited_f32() {}\npub fn inherited_ratio() {}\n",
    )
    .unwrap();
    assert!(check(&root).status.success());

    // Given a handwritten ratio form, when its docs are absent, then still reject it.
    fs::write(
        root.join("src/nested/manual.rs"),
        "pub fn manual_ratio() {}\n",
    )
    .unwrap();
    assert_eq!(check(&root).status.code(), Some(1));
    fs::write(root.join("src/nested/manual.rs"), "").unwrap();

    // Given the actual crate, when checked, then all public function docs pass.
    assert!(
        check(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
            .status
            .success()
    );
    fs::remove_dir_all(root).unwrap();
}

/// The attached rustdoc lines (`///` and attributes) directly above line `index`.
fn doc_block(lines: &[&str], index: usize) -> String {
    let mut block = Vec::new();
    for line in lines[..index].iter().rev() {
        let t = line.trim_start();
        if t.starts_with("///") || t.starts_with("#[") {
            block.push(t);
        } else {
            break;
        }
    }
    block.reverse();
    block.join("\n")
}

#[test]
fn every_public_function_documents_units_range_and_an_example() {
    // Given the public-item gap inventory (docs/sverif/report.md, D6.1 and D6.3), when each
    // public function of src/ is read, then its rustdoc has units, a range and a code example.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut count = 0;
    for entry in fs::read_dir(&src).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            count += 1;
            let doc = doc_block(&lines, i);
            let at = format!("{}:{}", path.display(), i + 1);
            assert!(
                doc.contains("# Units and range"),
                "{at}: no # Units and range"
            );
            assert!(doc.contains("Units:"), "{at}: no Units:");
            assert!(doc.contains("Range:"), "{at}: no Range:");
            assert!(doc.contains("# References"), "{at}: no references");
            assert!(doc.contains("/// ```"), "{at}: no code example");
        }
    }
    assert_eq!(
        count, 82,
        "public function count changed; update the D6 inventory"
    );
}

#[test]
fn public_types_document_units_range_and_an_example() {
    // Given the D6 inventory of public types, when their item docs are read, then each has an
    // executable example; the MDOF matrices and modal basis also state units and ranges.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (file, item, needs) in [
        ("src/system.rs", "pub struct Sdof", &["/// ```"][..]),
        ("src/error.rs", "pub enum Error", &["/// ```"][..]),
        ("src/modal.rs", "pub struct ModalBasis", &["/// ```"][..]),
        (
            "src/newmark.rs",
            "pub struct MdofMatrices",
            &["/// ```", "Units:", "Range:"][..],
        ),
    ] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let i = lines.iter().position(|l| l.starts_with(item)).unwrap();
        let doc = doc_block(&lines, i);
        for need in needs {
            assert!(doc.contains(need), "{file}: {item} lacks {need}");
        }
    }
    // D6.6: the error that names a non-positive-definite matrix covers effective stiffness.
    let error = fs::read_to_string(root.join("src/error.rs")).unwrap();
    assert!(error.contains("effective stiffness"));
}

#[test]
fn readme_scope_names_the_shipped_extension_api() {
    // Given the shipped extension API, when README.md and the PLAN.md scope are compared, then
    // README names each extension function outside the 0.1 scope and points at PLAN.md.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let plan = fs::read_to_string(root.join("PLAN.md")).unwrap();
    let scope = plan
        .split("## Scope of release 0.1")
        .nth(1)
        .and_then(|s| s.split("\n## ").next())
        .unwrap();
    let mut missing = Vec::new();
    for name in [
        "response_spectrum_total",
        "newmark_mdof",
        "newmark_bilinear",
        "modal_time_history",
        "modal_force_frf",
        "modal_ground_frf",
        "energy_history",
        "input_energy_spectrum",
        "ductility_demand",
        "yield_strength_for_ductility",
        "constant_ductility_spectrum",
        "rayleigh_damping_matrix",
        "modal_damping_matrix",
        "modal_damping_ratios",
        "half_sine_pulse_response",
        "triangular_pulse_response",
    ] {
        if !readme.contains(&format!("`{name}`")) && !readme.contains(&format!("::{name}`")) {
            missing.push(name);
        }
        // An extension is a function the 0.1 scope does not list.
        assert!(
            !scope.contains(&format!("`{name}`")),
            "{name} is in the 0.1 scope"
        );
    }
    assert!(missing.is_empty(), "README does not name {missing:?}");
}

/// Given public Sdof methods, when the spec checker scans them, then it includes impl items.
#[test]
fn spec_checker_includes_public_methods() {
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy; m = runpy.run_path('tools/check_specs.py'); names = m['ITEM'].findall('    pub fn new_u(\\n    pub fn period_propagate(\\n'); assert names == ['new_u', 'period_propagate'], names",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given the ten uncertainty methods, when the system spec is read, then each is listed with a signature.
#[test]
fn system_spec_lists_uncertainty_methods() {
    let text =
        fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/spec/system.yaml")).unwrap();
    let items = text
        .lines()
        .find(|line| line.starts_with("items:"))
        .unwrap();
    let items: Vec<_> = items
        .trim_start_matches("items: [")
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .collect();
    for name in [
        "new_u",
        "new_propagate",
        "from_period_u",
        "from_period_propagate",
        "from_mass_stiffness_u",
        "from_mass_stiffness_propagate",
        "period_u",
        "period_propagate",
        "damped_omega_u",
        "damped_omega_propagate",
    ] {
        assert!(items.contains(&name), "missing {name} in items");
        assert!(
            text.contains(&format!("pub fn {name}(")),
            "missing signature of {name}"
        );
    }
}

/// Given every historical no/SKIPPED statement, when followups is read, then each has a disposition.
#[test]
fn followups_account_for_every_open_statement() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let report = fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let followups = fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    let ledger = followups
        .split("## Open-finding repair ledger")
        .nth(1)
        .unwrap();
    for line in report.lines() {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if cells.len() >= 5 && matches!(cells[2], "no" | "SKIPPED" | "S" | "partial") {
            assert!(
                ledger
                    .lines()
                    .any(|row| row.starts_with(&format!("| {} |", cells[1]))),
                "unaccounted statement {}",
                cells[1]
            );
        }
    }
    assert!(ledger.contains("| F5 | repaired |"));
    assert!(ledger.contains("| F2 | open |"));
}

/// Given every public function, its arithmetic precision is explicit at the call site.
#[test]
fn every_function_states_its_calculation_policy() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for entry in fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let lines: Vec<_> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let doc = doc_block(&lines, i);
            assert!(
                doc.contains("Calculation policy:"),
                "{}:{}",
                path.display(),
                i + 1
            );
            if t.contains("_u<")
                || t.contains("_propagate<")
                || t.contains("_u(")
                || t.contains("_propagate(")
            {
                assert!(doc.contains("First-order sigma"));
                assert!(doc.contains("unavailable"));
                assert!(doc.contains("warning"));
                assert!(doc.contains("f64"));
            }
            count += 1;
        }
    }
    assert_eq!(count, 82);
}

/// Given authored prose after References, regeneration preserves it and is idempotent.
#[test]
fn bibliography_preserves_calculation_policy() {
    let script = r#"
import runpy
from pathlib import Path
from tempfile import TemporaryDirectory

module = runpy.run_path('tools/bibliography.py')
with TemporaryDirectory() as directory:
    root = Path(directory)
    path = root / 'api.rs'
    original = '''/// API.
///
/// # References
///
/// - Old generated source.
///
/// Calculation policy: caller type.
/// First-order sigma is unavailable with a warning.
///
/// # Examples
/// ```
/// api();
/// ```
#[must_use]
pub fn api() {}
'''
    path.write_text(original, encoding='utf-8')
    found = {'api': (path, original.splitlines().index('pub fn api() {}'), '')}
    funcs = {'api': {'kind': 'definition', 'method': 'docs/methods/api.md'}}
    updated = module['doc_edits'](root, found, {}, funcs, {})['api.rs']
    assert 'Old generated source' not in updated
    assert 'Method: `docs/methods/api.md`' in updated
    tail = original[original.index('/// Calculation policy:'):]
    assert updated.endswith(tail), updated
    path.write_text(updated, encoding='utf-8')
    found['api'] = (path, updated.splitlines().index('pub fn api() {}'), '')
    assert module['doc_edits'](root, found, {}, funcs, {})['api.rs'] == updated
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
