# Release notes

## Unreleased

- Ada: package `Ricemath_Dynamics_Uncertain` has an overload with the same name for each function in scope, with `Measured` inputs, a result with `Output` (value, std_dev, note) and the gradient. It calls the `_propagate` functions of the C library. `tools/ada_uncertain_check.sh` replays `tests/data/uncertain_reference.tsv`. The plain Ada functions do not change.
- COBOL has calls for numbers with an uncertainty: the copybooks `RMUNCERT` and `RMUNCALL` (entries that end in `-U`, over the C `_propagate` functions), the example `cobol/examples/uncertain.cob`, the replay `cobol/tests/replay_u.cob` of `tests/data/uncertain_reference.tsv` and the page `cobol/README.md`. Plain calls do not change.
- JavaScript, Perl and MATLAB functions accept numbers with an uncertainty under the same name: a record `{ value, stdDev }` (JavaScript), `{ value => ..., std_dev => ... }` (Perl) or a struct with the fields `value` and `std_dev` (MATLAB). The result has `value`, the standard deviation and the gradient, with `near_limit` warnings and `unavailable` outputs. Plain calls do not change. See `docs/wasm.md`, `docs/perl.md` and `docs/matlab.md`.
- The C library has an optional header `ricemath_dynamics_uncertain.h` with `_u` functions (measured inputs `rm_measured`, outputs `rm_measured_out` with a `note`) and `_propagate` functions (arrays, correlation matrix, gradient) for the response, damping, harmonic and pulse functions. The plain header and plain calls do not change. The five `Sdof` functions follow in a later row.
- Batch functions `rayleigh_ratio_batch` and `cqc_correlation_batch` are in the Rust library only (module `batch`). Each lane has the bits of the scalar function. The optional `simd` feature uses NEON on ARM64 and AVX2 on supported x86-64 processors. `batch_kernel()` names the active kernel. The default kernel is scalar.
- A C library is in this repository, in no package registry. You build it from a checkout. It has static and shared libraries, a header file, and the functions of `docs/c-api.md` in f64 and f32.
- A Go package and a Perl module are in this repository, in no package registry. You build them from a checkout. See `docs/go.md` and `docs/perl.md`.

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
