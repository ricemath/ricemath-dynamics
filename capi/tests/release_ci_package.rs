//! Offline check that each job of `release-ci.yml` tests the unpacked crate package.

use std::{fs, path::PathBuf};

type Outcome = Result<(), Box<dyn core::error::Error>>;

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(".github/workflows/release-ci.yml"),
    )
}

/// The text of one top-level job: from `  <name>:` to the next job or the end.
fn job<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head)? + 1;
    let rest = text.get(start..)?;
    let body = rest.get(head.len() - 1..)?;
    let end = body
        .lines()
        .skip(1)
        .scan(0usize, |offset, line| {
            let at = *offset;
            *offset += line.len() + 1;
            Some((at, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':'))
        .map_or(body.len(), |(at, _)| at);
    body.get(..end)
}

#[test]
fn each_job_tests_the_unpacked_package() -> Outcome {
    let text = workflow()?;
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name).ok_or(format!("job {name} not found"))?;
        assert!(
            body.contains("cargo package --no-verify --allow-dirty"),
            "{name}: no cargo package"
        );
        assert!(
            body.contains("tar -xzf"),
            "{name}: the package is not unpacked"
        );
        assert!(
            body.contains("$LIB_CRATE"),
            "{name}: the crate name is not LIB_CRATE"
        );
    }
    let native = job(&text, "native").ok_or("no native job")?;
    assert!(native.contains("package-test") && native.contains("cargo test --release"));
    let musl = job(&text, "musl").ok_or("no musl job")?;
    assert!(musl.contains("/tmp/unpacked") && musl.contains("cargo test --release"));
    let emulated = job(&text, "emulated").ok_or("no emulated job")?;
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
    Ok(())
}

#[test]
fn native_and_alpine_jobs_check_for_exactly_one_crate_file() -> Outcome {
    let text = workflow()?;
    let native = job(&text, "native").ok_or("no native job")?;
    assert!(native.contains(r#"[ "${#crates[@]}" -ne 1 ]"#));
    assert!(native.contains("expected exactly one .crate file"));
    let musl = job(&text, "musl").ok_or("no musl job")?;
    assert!(musl.contains(r#"[ "$#" -ne 1 ]"#));
    assert!(musl.contains("expected exactly one .crate file"));
    assert!(musl.contains("CARGO_TARGET_DIR:-target"));
    Ok(())
}

#[test]
fn windows_path_goes_through_cygpath() -> Outcome {
    let text = workflow()?;
    let native = job(&text, "native").ok_or("no native job")?;
    assert!(
        native.contains(
            r#"if [ "$RUNNER_OS" = Windows ]; then pkg_dir="$(cygpath -u "$pkg_dir")"; fi"#
        )
    );
    Ok(())
}

#[test]
fn cross_config_has_a_table_for_each_emulated_target() -> Outcome {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let config = fs::read_to_string(root.join(".github/cross.toml"))?;
    let text = workflow()?;
    for target in [
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ] {
        assert!(config.contains(&format!("[target.{target}]")), "{target}");
        assert!(text.contains(&format!("- {target}")), "{target}");
    }
    assert_eq!(config.matches("runner = \"native\"").count(), 2);
    Ok(())
}
