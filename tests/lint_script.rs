//! tools/lint.sh in a temporary git repository, with a small PATH of false linters.
//! The folder tools/ is not in the unpacked crate file: then the test prints a message and passes.
//! Every test here runs tools/lint.sh with `sh` and uses file modes, so the whole file is unix-only.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn tool(dir: &Path, name: &str, exit: i32) {
    let path = dir.join(name);
    write(&path, &format!("#!/bin/sh\nexit {exit}\n"));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn git(repo: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-C",
        ])
        .arg(repo)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

struct Fixture {
    root: PathBuf,
    repo: PathBuf,
    bin: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn fixture(name: &str, script: &str) -> Fixture {
    let root = std::env::temp_dir().join(format!("lint_script_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let repo = root.join("repo");
    let bin = root.join("bin");
    write(&repo.join("tools/lint.sh"), script);
    write(&repo.join("capi/a.c"), "int a;\n");
    write(&repo.join("go/a.go"), "package a\n");
    fs::create_dir_all(&bin).unwrap();
    for ok in ["gofmt", "go", "golangci-lint", "c++"] {
        tool(&bin, ok, 0);
    }
    tool(&bin, "cc", 0);
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "start"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Fixture { root, repo, bin }
}

fn run(f: &Fixture, args: &[&str]) -> (i32, String) {
    let out: Output = Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&f.repo)
        .env("PATH", format!("{}:/usr/bin:/bin", f.bin.display()))
        .env("HOME", f.root.join("home"))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap(), text)
}

fn script() -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !path.is_dir() {
        println!("tools/ is not here (unpacked crate file): lint script test skipped");
        return None;
    }
    Some(fs::read_to_string(path.join("lint.sh")).expect("tools/lint.sh is missing"))
}

#[test]
fn clean_branch_names_no_language() {
    let Some(s) = script() else { return };
    let f = fixture("clean", &s);
    let (code, text) = run(&f, &[]);
    assert_eq!(code, 0, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
fn new_file_lints_only_its_language() {
    let Some(s) = script() else { return };
    let f = fixture("new", &s);
    write(&f.repo.join("go/new.go"), "package a\n");
    let (code, text) = run(&f, &[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: go is done"), "{text}");
    assert!(!text.contains("capi"), "{text}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some(s) = script() else { return };
    let f = fixture("finding", &s);
    tool(&f.bin, "cc", 1);
    let (code, text) = run(&f, &["capi"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: capi has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(s) = script() else { return };
    let f = fixture("missing", &s);
    fs::remove_file(f.bin.join("golangci-lint")).unwrap();
    let (code, text) = run(&f, &["go"]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("golangci-lint is not installed"), "{text}");
}
