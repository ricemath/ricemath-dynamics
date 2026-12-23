//! Builds the C99 test `uncertain.c`, the C++ test `uncertain_cpp.cpp` and runs them against the
//! static library: replay of `tests/data/uncertain_reference.tsv`, errors, notes and 4 threads.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn build_library() -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let target = root().join("target").join("uncertain_c");
    let status = Command::new(cargo)
        .args(["build", "--offline", "-p", "ricemath-dynamics-capi"])
        .env("CARGO_TARGET_DIR", &target)
        .current_dir(root())
        .status()
        .expect("cargo runs");
    assert!(status.success(), "the C library builds");
    target.join("debug").join("libricemath_dynamics_capi.a")
}

fn compile_and_run(compiler: &str, standard: &str, source: &str, name: &str) {
    let lib = build_library();
    let exe = lib.with_file_name(name);
    let status = Command::new(compiler)
        .args([standard, "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .args([
            "-D_POSIX_C_SOURCE=200809L",
            "-I",
            "capi/include",
            "-I",
            "capi/tests",
        ])
        .arg(source)
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .current_dir(root())
        .status()
        .expect("the compiler runs");
    assert!(status.success(), "{source} compiles");
    let status = Command::new(&exe)
        .arg("tests/data/uncertain_reference.tsv")
        .current_dir(root())
        .status()
        .expect("the test program runs");
    assert!(status.success(), "{source} passes");
}

#[test]
fn c99_replay_errors_notes_and_threads() {
    compile_and_run("cc", "-std=c99", "capi/tests/uncertain.c", "uncertain_c99");
}

#[test]
fn cpp_with_two_headers_compiles_and_runs() {
    compile_and_run(
        "c++",
        "-std=c++11",
        "capi/tests/uncertain_cpp.cpp",
        "uncertain_cpp",
    );
}
