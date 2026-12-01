//! Public-function documentation lint behavior, exercised through its command line.

use std::fs;
use std::process::{Command, Output};

fn check(root: &std::path::Path) -> Output {
    Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .arg(root)
        .output()
        .unwrap()
}

#[test]
fn public_function_sections_are_required() {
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

    // Given the actual crate, when checked, then all public function docs pass.
    assert!(
        check(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
            .status
            .success()
    );
    fs::remove_dir_all(root).unwrap();
}
