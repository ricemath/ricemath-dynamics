//! Offline checks for C release archives and the tag-only publication boundary.

use std::{fs, path::PathBuf};

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn read(relative: &str) -> std::io::Result<String> {
    fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(relative),
    )
}

fn pinned_actions(workflow: &str) -> bool {
    let mut count = 0;
    for line in workflow.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses: ") {
            count += 1;
            let Some((_, revision)) = action.split_once('@') else {
                return false;
            };
            let Some(sha) = revision.split_whitespace().next() else {
                return false;
            };
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                return false;
            }
        }
    }
    count >= 3
}

fn tag_only_release(workflow: &str) -> bool {
    let Some((build, release)) = workflow.split_once("\n  release:\n") else {
        return false;
    };
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    conditions == [RELEASE_IF]
        && release.contains("    needs: build\n")
        && release.contains("      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
}

#[test]
fn workflow_builds_five_targets_and_releases_only_tag_pushes() -> std::io::Result<()> {
    // Given the workflow, when checked offline, then all archive and release guards exist.
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(workflow.contains("    tags: ['v*', 'c-v*']\n"));
    assert!(workflow.contains("  workflow_dispatch:\n"));
    assert!(workflow.contains("permissions:\n  contents: read\n"));
    assert!(workflow.contains("      fail-fast: false\n"));
    assert!(pinned_actions(&workflow));
    assert!(tag_only_release(&workflow));
    for target in TARGETS {
        assert!(workflow.contains(&format!("target: {target}\n")));
    }
    for required in [
        "cargo build --offline --locked --release --target",
        "LIB_CAPI_PACKAGE: ricemath-dynamics-capi",
        "LIB_CAPI_FILE: ricemath_dynamics_capi",
        "LIB_HEADER: ricemath_dynamics.h",
        "-p \"$LIB_CAPI_PACKAGE\"",
        "${LIB_CAPI_FILE}.dll.lib",
        "capi/include/\"$LIB_HEADER\"",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "sha256sum -c",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
        "capi/Cargo.toml",
    ] {
        assert!(workflow.contains(required), "missing {required}");
    }
    Ok(())
}

#[test]
fn workflow_check_rejects_manual_release_and_unpinned_actions() -> std::io::Result<()> {
    // Given unsafe mutations, when checked, then manual publication and loose pins fail.
    let workflow = read(".github/workflows/c-release.yml")?;
    assert!(tag_only_release(&workflow));
    for condition in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!tag_only_release(&workflow.replace(RELEASE_IF, condition)));
    }
    assert!(pinned_actions(&workflow));
    assert!(!pinned_actions(
        &workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7")
    ));
    Ok(())
}

#[test]
fn documents_archive_names_targets_and_checksum_verification() -> std::io::Result<()> {
    // Given the C guide, when read, then users can select and verify an archive.
    let docs = read("docs/c-api.md")?;
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-dynamics/releases",
        "ricemath-dynamics-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(docs.contains(target), "missing {target}");
    }
    Ok(())
}

#[test]
fn workflow_has_ten_entries_level_flags_and_count() -> std::io::Result<()> {
    // Given the workflow, when read, then it has 10 matrix entries, the level flags and the count 10.
    let workflow = read(".github/workflows/c-release.yml")?;
    assert_eq!(workflow.matches("            level: ").count(), 10);
    assert_eq!(workflow.matches("            level: baseline\n").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(
            workflow
                .matches(&format!("            level: {level}\n"))
                .count(),
            2
        );
    }
    assert!(workflow.contains("target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n"));
    assert!(workflow.contains("-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!workflow.contains("target-cpu=native"));
    assert!(workflow.contains("-arch=$arch -host_arch=$arch"));
    assert!(workflow.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(workflow.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!workflow.contains("-eq 5"));
    assert!(workflow.contains("RICEMATH_DYNAMICS_LIB"));
    assert!(workflow.contains("python/tests/test_replay.py"));
    assert!(workflow.contains("built and not run"));
    Ok(())
}

#[test]
fn guide_lists_archives_with_normal_first() -> std::io::Result<()> {
    // Given the C guide, when read, then the table puts the normal archive first.
    let docs = read("docs/c-api.md")?;
    let normal = docs.find("Archive (normal, recommended)");
    let level = docs.find("Archives for a fixed processor level");
    assert!(normal.is_some() && normal < level);
    for required in [
        "aarch64-pc-windows-msvc",
        "x86-64-v3",
        "x86-64-v4",
        "/lib64/ld-linux-x86-64.so.2 --help",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
    Ok(())
}
