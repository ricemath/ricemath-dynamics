# Release notes

## Unreleased

<!-- parts -->
- CI: the GitHub check runs with corrected tool versions.

- Docs: Kotlin, PHP, Swift and Visual Basic have a page each (package in preparation), the Languages line links to them, and the gate has a step for each language folder.
- C library: the shared library now names itself by its file name (`libricemath_dynamics_capi.so` on Linux, `@rpath/libricemath_dynamics_capi.dylib` on macOS), not by a folder of the build machine, so a program linked with it starts on another Mac or Linux system. The release workflow checks the name and runs the archive from a folder with no build folder. No result changes.
- Licence: `NOTICE` now has the licence text of each crate that a compiled package contains (libc, libm, once_cell, pyo3, pyo3-ffi, and the Rust standard library note). `tools/third_party_notices.py --write` writes that last section; the gate runs it with `--check` and fails when NOTICE is old. `libm` is listed as MIT (its Cargo.toml says so), not MIT OR Apache-2.0. The Python wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (`license-files` in `python/pyproject.toml`; open point: the source package then holds two copies of each file, see the owner question for this task); the npm package and the C archive carry the same NOTICE, and the gate checks the three copy points. No result changes.
- Gate: the Ada AUnit step no longer reports a compile error of the Ada project as a missing tool. It asks only for the test library (`gprls -P aunit`, with `GPR_PROJECT_PATH` set to `/usr/share/gpr`), then builds and runs the tests with their messages visible. A syntax error in an Ada test source now fails the gate with the compiler message (`doc_tests.adb:227:01: error: end of file expected`, exit 4). No result changes.
- Package: the crates.io package leaves out the tests that read a file outside it or start python3, node or git (fn_docs, lint_standard, plain_api_unchanged, guide_uncertainty, cobol_uncertain, validation_report_coverage, tool_present, gate-neon.mjs, bibliography, data/plain_api.txt). `tools/gate.sh` unpacks the package and runs its tests with no python3, node or git; `release-ci.yml` tests the unpacked package on each system (new `.github/cross.toml`, `capi/tests/release_ci_package.rs`). No result changes.
- Gate: the Ada gnatcheck step puts `$HOME/.local/opt/gnatcheck/gate-bin` on the PATH when it exists, and a non-zero exit of gnatcheck makes the gate red and prints the findings (or the tool messages). `Run_Frf` in the Ada modal unit is split into a private input check and the calculation (cyclomatic complexity was 22, limit 20). No result changes.
- Tests: the C and WebAssembly test code reads and writes C `char` through `to_ne_bytes` and `c_char::from_ne_bytes`, so it builds where `char` is unsigned (ARM Linux) and where it is signed (x86-64). `cargo check --workspace --tests --target aarch64-unknown-linux-gnu` passes. No result changes.
- Rust API change (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field` and `Fraction` in `uncertain` are now the shared types of `ricemath-core`, so a measured value goes into another ricemath library with no conversion. `Measured::new` gives the shared `ricemath_core::measured::UncertainError`; `UncertainError<T>` of this library has `From` for it, with the same texts. The fields of `Uncertain` are unchanged. `WarningKind` has one more variant (`OutsideCalibration`). No result changes. The package version is not changed.
- CI: the `gate` workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests, not on each `task/...` branch push; a new push to the same ref cancels the older run, except for tags and release branches.

- `newmark`, `central_difference`, `piecewise_exact`, `piecewise_peak` and `response_spectrum` (in Rust, Go and Ada) now return `InvalidInput` naming `omega` before writing output when `omega * omega` overflows, instead of succeeding with non-finite values.
- COBOL: `cobol/tests/replay.cob` now replays the reference data of `newmark`, `central_difference`, `piecewise_exact`, `piecewise_peak`, `response_spectrum`, `modes`, `energy_history`, `input_energy_spectrum`, `response_spectrum_total`, `newmark_bilinear`, `ductility_demand`, `yield_strength_for_ductility` and `constant_ductility_spectrum` (`tests/fixtures/cases.tsv`, `tests/data/energy.tsv`, `ductility.tsv`, `spectrum_total.tsv`, `elastoplastic.tsv`) and `cobol/run_tests.sh` runs these files. Rows with a short `out` or `work` buffer are skipped, because the C calls have no length for them. It also replays `rayleigh_damping_matrix`, `modal_damping_matrix`, `modal_damping_ratios`, `modal_force_frf`, `modal_ground_frf`, `modal_time_history` and `newmark_mdof` (`tests/data/damping_matrix.tsv`, `modal_frf.tsv`, `modal_history.tsv`, `newmark_mdof.tsv`); rows that pass one input slice one value short are skipped for the same reason.
- Fortran has a user page (`fortran/README.md`). The gate builds and runs the Fortran tests (`fpm test`) and the COBOL tests (`cobol/run_tests.sh`); a missing tool is an error. Faults found by this: `fortran/fpm.toml` had keys that fpm rejects, the Fortran replay did not compile, and the COBOL replay counted values below 1E-60 as differences. COBOL calls the C exports by their C names, so its functions have no other names.
- JavaScript, Excel (Office.js), Perl and Excel XLL: the functions `sdof_from_period`, `sdof_from_mass_stiffness`, `sdof_period` and `sdof_damped_omega` are added, each with its form with an uncertainty. `sdof_new` has no function there (the system is `omega` and `zeta`). Each folder has a coverage test against the C header.
- Source register: `docs/bibliography/` (works and functions), `docs/methods/` (a method section for each function) and `docs/missing-citations.txt` (the functions whose source is not complete). `tools/bibliography.py --check` is in the gate. The rustdoc of each function has a `# References` part. No result changes.
- Ada: the six functions of the C library that the package did not have are added: `Energy_History`, `Input_Energy_Spectrum`, `Newmark_Bilinear`, `Ductility_Demand`, `Yield_Strength_For_Ductility` and `Constant_Ductility_Spectrum`. They are tested against `tests/data/`. They have no uncertain form, as the Rust library has none.
- Ada: package `Ricemath_Dynamics_Uncertain` has an overload with the same name for each function in scope, with `Measured` inputs, a result with `Output` (value, std_dev, note) and the gradient. It calls the `_propagate` functions of the C library. `tools/ada_uncertain_check.sh` replays `tests/data/uncertain_reference.tsv`. The plain Ada functions do not change.
- Python: `wheels.yml` builds a source package (`extra-sdist`, no built C library inside) and wheels for free-threaded Python 3.14t (`extra-freethreaded-*`). `publish` still takes only `wheels-*`.
- C: the release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows. Each is replayed against the baseline results.
- R: the 16 functions of the C library that the package did not have are added: `half_sine_pulse_response`, `triangular_pulse_response`, `rayleigh_damping_matrix`, `modal_damping_matrix`, `modal_damping_ratios`, `modal_force_frf`, `modal_ground_frf`, `modal_time_history`, `newmark_mdof`, `newmark_bilinear`, `energy_history`, `input_energy_spectrum`, `response_spectrum_total`, `ductility_demand`, `yield_strength_for_ductility` and `constant_ductility_spectrum`. They are tested against `tests/data/`. The two pulse responses also take numbers with an uncertainty.

- New guide page `docs/guide/numbers-with-an-uncertainty.md`: when to use numbers with an uncertainty, what `std_dev` means, warnings, unavailable outputs and correlated inputs. README.md has a later section with the plain and the uncertain call. `docs/pages/functions.md` has a line on the uncertain form of each function. Plain calls do not change.
- Python and R: the functions that `docs/uncertainty-scope.md` marks as in scope take numbers with an uncertainty under the same name (Python: any object with `nominal` and `std_dev`; R: the S3 class `uncertain`). Plain calls do not change, and no new dependency. `NearLimitWarning` (Python) and the condition class `ricemath_dynamics_near_limit` (R) report a near limit; `unavailable` names a field with no correct std_dev. Arrays of the batch functions take no uncertain numbers.
- COBOL has calls for numbers with an uncertainty: the copybooks `RMUNCERT` and `RMUNCALL` (entries that end in `-U`, over the C `_propagate` functions), the example `cobol/examples/uncertain.cob`, the replay `cobol/tests/replay_u.cob` of `tests/data/uncertain_reference.tsv` and the page `cobol/README.md`. Plain calls do not change.
- JavaScript, Perl and MATLAB functions accept numbers with an uncertainty under the same name: a record `{ value, stdDev }` (JavaScript), `{ value => ..., std_dev => ... }` (Perl) or a struct with the fields `value` and `std_dev` (MATLAB). The result has `value`, the standard deviation and the gradient, with `near_limit` warnings and `unavailable` outputs. Plain calls do not change. See `docs/wasm.md`, `docs/perl.md` and `docs/matlab.md`.
- The C library has an optional header `ricemath_dynamics_uncertain.h` with `_u` functions (measured inputs `rm_measured`, outputs `rm_measured_out` with a `note`) and `_propagate` functions (arrays, correlation matrix, gradient) for the response, damping, harmonic and pulse functions. The plain header and plain calls do not change. The five `Sdof` functions follow in a later row.
- Batch functions `rayleigh_ratio_batch` and `cqc_correlation_batch` are in the Rust library only (module `batch`). Each lane has the bits of the scalar function. The optional `simd` feature uses NEON on ARM64 and AVX2 on supported x86-64 processors. `batch_kernel()` names the active kernel. The default kernel is scalar.
- A C library is in this repository, in no package registry. You build it from a checkout. It has static and shared libraries, a header file, and the functions of `docs/c-api.md` in f64 and f32.
- A Go package and a Perl module are in this repository, in no package registry. You build them from a checkout. See `docs/go.md` and `docs/perl.md`.

- C#: methods accept numbers with an uncertainty under the same name (`Measured`, `Uncertain`, `MeasuredSdof`, and `...Propagate` with spans and a correlation matrix). New error kinds `BadStdDev`, `BadCorrelation`, `Unavailable`. Plain calls do not change. See `csharp/README.md`.
- Go: functions with the suffix `U` and `Propagate` take and return numbers with an uncertainty (`Measured`, `Uncertain`). They are a native port of `src/uncertain.rs`. The plain Go functions do not change. See `docs/go.md`.

- Java: methods with the same names take `Measured` inputs and give `Uncertain` results, and `...Propagate` methods take arrays and a correlation matrix. They call the `_propagate` C functions. The plain Java methods do not change. See `java/README.md`.

## Rust and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Batch functions `rayleigh_ratio_batch` and `cqc_correlation_batch` are in the Rust library only (module `batch`). Each lane has the bits of the scalar function. The kernel is scalar; `batch_kernel()` returns `"scalar"`.
- No change to the other functions or their results.

## Python 0.1.1 (2026-12-09)

- First release of the Python package `pyrmathdynamics` on PyPI. It works with f64 and f32 numbers. See `docs/python.md`.

## JavaScript 0.1.1 (2026-12-11)

- First release of the JavaScript and TypeScript package `@ricemath/dynamics` on npm. It runs on WebAssembly with f64 and f32 numbers. See `docs/wasm.md`.

## Rust 0.1.1 (2026-12-08)

- The README of the crate now explains the library for users.

## Rust 0.1.0 (2026-12-07)

- First release of the Rust crate `ricemath-dynamics` on crates.io.
- Shared types: the `Float` trait for f32 and f64, the `Error` type and the `Sdof` one-mass system, with functions to make it from a frequency, a period, or mass and stiffness.
- Free vibration for every damping ratio, harmonic amplification and resonance peak, and responses from rest to a step, a rectangular pulse and a ramp.
- Step-by-step responses: Newmark-beta (average and linear acceleration), central difference with its stability check, and the exact response to a load that is a straight line between samples, with its peak displacement.
- Elastic response spectra: spectral displacement, pseudo speed and pseudo acceleration.
- Rayleigh damping numbers and ratios, and damping estimates from a free decay or from half-power frequencies.
- Modes of a many-mass system with memory that you provide, mass normalization, participation factors, effective modal masses, and SRSS and CQC combination.
- The library does not allocate memory and has no unsafe code. It works without the standard library (`no_std`). Its only dependency is `libm`.
- A [validation report](docs/validation-report.json) lists the measured errors of the functions.

- Gate: a review (SKYBUILD_REVIEW_BASE set) runs only the steps of the languages that the change touches; the merge gate runs every step as before.
