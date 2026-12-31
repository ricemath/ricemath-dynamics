//! Tests of `tools/check_language_functions.py` on a temporary tree: one gap file for each language.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HEAD: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py")
}

fn have(cmd: &str) -> bool {
    Command::new(cmd).arg("--version").output().is_ok()
}

/// A tree with three functions; `go` and `java` have `alpha` only, so both lack `beta` and `gamma`.
fn tree(name: &str) -> Option<PathBuf> {
    // The unpacked crate has no tools/ folder: the tests have nothing to run there.
    if !script().exists() {
        return None;
    }
    Some(tree_in(name))
}

fn tree_in(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rm_parity_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("capi/include")).unwrap();
    fs::copy(script(), root.join("tools/check_language_functions.py")).unwrap();
    fs::write(
        root.join("capi/include/ricemath_dynamics.h"),
        "int rm_dynamics_alpha(void);\nint rm_dynamics_beta(void);\nint rm_dynamics_gamma(void);\n",
    )
    .unwrap();
    for lang in ["go", "java"] {
        fs::create_dir_all(root.join(lang)).unwrap();
    }
    fs::write(root.join("go/a.go"), "alpha\n").unwrap();
    fs::write(root.join("java/A.java"), "alpha\n").unwrap();
    root
}

fn run(root: &Path, arg: &str) -> Output {
    let mut cmd = Command::new("python3");
    cmd.arg("-I")
        .arg(root.join("tools/check_language_functions.py"));
    if !arg.is_empty() {
        cmd.arg(arg);
    }
    cmd.output().unwrap()
}

fn gap(root: &Path, lang: &str) -> PathBuf {
    root.join("tools/language_gaps").join(format!("{lang}.txt"))
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout)
}

fn seeded(name: &str) -> Option<PathBuf> {
    let root = tree(name)?;
    assert!(run(&root, "--write").status.success());
    Some(root)
}

#[test]
fn two_languages_with_the_same_function_give_two_files() {
    if !have("python3") {
        return;
    }
    let Some(root) = seeded("two") else { return };
    let want = format!("{HEAD}beta\ngamma\n");
    assert_eq!(fs::read_to_string(gap(&root, "go")).unwrap(), want);
    assert_eq!(fs::read_to_string(gap(&root, "java")).unwrap(), want);
    assert!(run(&root, "").status.success());
}

#[test]
fn a_function_that_is_there_is_taken_out_of_one_file_only() {
    if !have("python3") {
        return;
    }
    let Some(root) = seeded("there") else { return };
    let java_before = fs::read(gap(&root, "java")).unwrap();
    fs::write(root.join("go/a.go"), "alpha beta\n").unwrap();
    let out = run(&root, "");
    assert!(!out.status.success());
    assert!(text(&out).contains("go: beta is there: run --write"));
    assert!(run(&root, "--write").status.success());
    assert_eq!(
        fs::read_to_string(gap(&root, "go")).unwrap(),
        format!("{HEAD}gamma\n")
    );
    assert_eq!(fs::read(gap(&root, "java")).unwrap(), java_before);
    fs::write(root.join("go/a.go"), "alpha beta gamma\n").unwrap();
    assert!(run(&root, "--write").status.success());
    assert!(!gap(&root, "go").exists());
}

#[test]
fn write_adds_no_line() {
    if !have("python3") {
        return;
    }
    let Some(root) = seeded("noadd") else { return };
    fs::write(gap(&root, "go"), format!("{HEAD}gamma\n")).unwrap();
    let out = run(&root, "--write");
    assert!(!out.status.success());
    assert!(text(&out).contains("go: beta is absent"));
    assert_eq!(
        fs::read_to_string(gap(&root, "go")).unwrap(),
        format!("{HEAD}gamma\n")
    );
}

#[test]
fn a_wrong_file_name_and_the_old_file_are_errors() {
    if !have("python3") {
        return;
    }
    let Some(root) = seeded("wrong") else { return };
    fs::write(root.join("tools/language_gaps/cobol2.txt"), HEAD).unwrap();
    let out = run(&root, "");
    assert!(!out.status.success());
    assert!(text(&out).contains("cobol2.txt"));
    fs::remove_file(root.join("tools/language_gaps/cobol2.txt")).unwrap();
    fs::write(root.join("tools/language_gaps.txt"), "beta: go\n").unwrap();
    let out = run(&root, "");
    assert!(!out.status.success());
    let message = text(&out);
    assert!(message.contains("tools/language_gaps.txt") && message.contains("--write"));
}

fn git(root: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn two_branches_in_two_languages_merge_without_a_conflict() {
    if !have("python3") || !have("git") {
        return;
    }
    let Some(root) = seeded("merge") else { return };
    assert!(git(
        &root,
        "init -q -b base".split(' ').collect::<Vec<_>>().as_slice()
    ));
    assert!(git(&root, &["add", "-A"]));
    assert!(git(&root, &["commit", "-q", "-m", "base"]));
    assert!(git(&root, &["checkout", "-q", "-b", "one"]));
    fs::write(root.join("go/a.go"), "alpha beta\n").unwrap();
    assert!(run(&root, "--write").status.success());
    assert!(git(&root, &["add", "-A"]));
    assert!(git(&root, &["commit", "-q", "-m", "go"]));
    assert!(git(&root, &["checkout", "-q", "base"]));
    assert!(git(&root, &["checkout", "-q", "-b", "two"]));
    fs::write(root.join("java/A.java"), "alpha beta\n").unwrap();
    assert!(run(&root, "--write").status.success());
    assert!(git(&root, &["add", "-A"]));
    assert!(git(&root, &["commit", "-q", "-m", "java"]));
    assert!(git(&root, &["merge", "-q", "--no-edit", "one"]));
    assert!(run(&root, "").status.success());
    assert_eq!(
        fs::read_to_string(gap(&root, "go")).unwrap(),
        format!("{HEAD}gamma\n")
    );
    assert_eq!(
        fs::read_to_string(gap(&root, "java")).unwrap(),
        format!("{HEAD}gamma\n")
    );
}
