//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path records only that short name (no build folder in NEEDED).
#![cfg(target_os = "linux")]

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

type Outcome = Result<(), Box<dyn core::error::Error>>;

fn built_library() -> Result<PathBuf, Box<dyn core::error::Error>> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target");
    for profile in ["release", "debug"] {
        let path = root.join(profile).join("libricemath_dynamics_capi.so");
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(
        "libricemath_dynamics_capi.so is not built: run cargo build -p ricemath-dynamics-capi"
            .into(),
    )
}

fn readelf_dynamic(path: &Path) -> Result<String, Box<dyn core::error::Error>> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err("readelf -d failed".into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

/// Given the built library, when it is read, then its SONAME is lib<name>.so.
#[test]
fn soname_is_the_short_library_name() -> Outcome {
    let lib = built_library()?;
    let dynamic = readelf_dynamic(&lib)?;
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .ok_or("the library has no SONAME")?;
    assert!(
        soname.contains("Library soname: [libricemath_dynamics_capi.so]"),
        "SONAME line was: {soname}"
    );
    Ok(())
}

/// Given a program linked with the full path of the library, when its dynamic section is read,
/// then NEEDED lists the short name only and no folder.
#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Outcome {
    let lib = built_library()?;
    let dir = std::env::temp_dir().join(format!("soname-probe-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let src = dir.join("probe.c");
    fs::write(&src, "int main(void) { return 0; }\n")?;
    let exe = dir.join("probe");
    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&src)
        // Keep the library in NEEDED even though the probe calls none of its functions.
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()?;
    assert!(
        status.success(),
        "linking the probe with the full path failed"
    );
    let dynamic = readelf_dynamic(&exe)?;
    let _ = fs::remove_dir_all(&dir);
    let needed: Vec<&str> = dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter(|line| line.contains("ricemath_dynamics_capi"))
        .collect();
    assert_eq!(needed.len(), 1, "NEEDED entries: {needed:?}");
    assert!(
        needed[0].ends_with("Shared library: [libricemath_dynamics_capi.so]"),
        "NEEDED line was: {}",
        needed[0]
    );
    Ok(())
}
