//! Checks that the release workflows run to their end: each program is installed, each `LIB_`
//! name is defined, and each Java job has the setup-java step.

use std::{fs, path::PathBuf};

/// The jobs of a workflow as (name, text), cut at each two-space key under `jobs:`.
fn jobs(workflow: &str) -> Vec<(String, String)> {
    let Some((_, body)) = format!("\n{workflow}")
        .split_once("\njobs:\n")
        .map(|(a, b)| (a.to_string(), b.to_string()))
    else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// Names `LIB_*` that the text uses and that it does not define as `  LIB_X:`.
fn undefined_lib_names(workflow: &str) -> Vec<String> {
    let mut used = Vec::new();
    let bytes: Vec<char> = workflow.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_uppercase() || bytes[j] == '_') {
                j += 1;
            }
            used.push(bytes[i..j].iter().collect::<String>());
            i = j;
        } else {
            i += 1;
        }
    }
    used.sort();
    used.dedup();
    used.retain(|n| {
        !workflow
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{n}:")))
    });
    used
}

/// True when `tool` is called in the text before any line that installs it.
fn calls_before_install(job: &str, call: &str, install: &str) -> bool {
    let call_at = job.find(call);
    let install_at = job.find(install);
    match (call_at, install_at) {
        (None, _) => false,
        (Some(_), None) => true,
        (Some(c), Some(i)) => c < i,
    }
}

/// Faults of one workflow text, each as a message.
fn faults(name: &str, workflow: &str) -> Vec<String> {
    let mut out = Vec::new();
    for n in undefined_lib_names(workflow) {
        out.push(format!("{name}: {n} is used and not defined"));
    }
    for (job, text) in jobs(workflow) {
        if text.contains("run: cpanm") || text.contains(" cpanm ") {
            let ok = !calls_before_install(&text, "cpanm --notest", "apt-get install -y cpanminus")
                && text.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
            if !ok {
                out.push(format!(
                    "{name}: job {job} calls cpanm with no earlier install and PERL5LIB"
                ));
            }
        }
        if text.contains("pytest -") && !text.contains("install") {
            out.push(format!(
                "{name}: job {job} calls pytest and installs nothing"
            ));
        }
        if text.contains("pytest -") && text.contains("install") {
            let before = text.split("pytest -").next().unwrap_or("");
            if !before.contains("pytest") {
                out.push(format!(
                    "{name}: job {job} calls pytest before it is installed"
                ));
            }
        }
        let java = text.lines().any(|l| {
            let l = l.trim();
            l.starts_with("javac ")
                || l.starts_with("java ")
                || l.starts_with("mvn ")
                || l.contains(" mvn ")
                || l.contains("\n java ")
        });
        if java && !text.contains("actions/setup-java@") {
            out.push(format!(
                "{name}: job {job} uses Java and has no setup-java step"
            ));
        }
    }
    out
}

fn workflows_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("SKIP: .github/workflows is not in this tree (unpacked crate)");
        None
    }
}

#[test]
fn workflows_install_what_they_call() {
    // Given each workflow, when read, then every program called is installed and every name defined.
    let Some(dir) = workflows_dir() else { return };
    let mut found = Vec::new();
    let mut count = 0;
    for entry in fs::read_dir(&dir).expect("read the workflow folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read a workflow");
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("?")
            .to_string();
        found.extend(faults(&name, &text));
        count += 1;
    }
    assert!(count >= 5, "the workflow folder has only {count} files");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn undefined_lib_name_fails_and_is_named() {
    // Given a workflow with an undefined LIB_ name, when checked, then it fails and names it.
    let bad =
        "env:\n  LIB_A: x\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    let f = faults("bad.yml", bad);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("LIB_MISSING"));
}

#[test]
fn cpanm_without_install_fails() {
    // Given a job that calls cpanm with no install step, when checked, then it fails.
    let bad = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n";
    assert_eq!(faults("c.yml", bad).len(), 1);
}

#[test]
fn java_without_setup_fails() {
    // Given a job with javac and no setup-java step, when checked, then it fails.
    let bad = "jobs:\n  t:\n    steps:\n      - run: |\n          javac --release 22 A.java\n";
    assert_eq!(faults("m.yml", bad).len(), 1);
}
