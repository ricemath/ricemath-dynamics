# Changelog

## Unreleased

- Private Python ctypes package in f64 and f32, with equal-bit fixture and thread tests, documentation and a checked example (`docs/python.md`); not published, no wheel.

- Private WebAssembly module and JavaScript wrapper in f64 and f32, with build and usage documentation and a Node example checked by the gate (`docs/wasm.md`); not published.
- C library `capi/` (stateless, static and shared library, `no_std` static library, generated header `capi/include/ricemath_dynamics.h`, caller-owned error details, the functions listed in `docs/c-api.md` in f64 and f32, not published).

## 0.1.0 (not yet published)

- Shared API: sealed `Float` for f32/f64 through libm, `Error`, `Sdof` constructors and helpers,
  and root re-exports of every calculation function.
- Closed-form free vibration for every damping ratio, harmonic amplification and resonance peak,
  and responses from rest to a step, rectangular pulse and ramp.
- Newmark-beta (average and linear acceleration), central difference with its stability check,
  and piecewise exact response and sampled peak displacement.
- Elastic response spectra: spectral displacement, pseudo-velocity and pseudo-acceleration.
- Rayleigh damping coefficients and ratios; damping estimates from decay and half-power frequencies.
- Generalized symmetric eigen modes with caller-provided work memory, mass normalization,
  participation factors, effective modal masses, and SRSS/CQC combination.
- Allocation-free, no unsafe code, no_std without the default std feature; libm is the only dependency.
- Independent mpmath reference routes, scipy/numpy checks, property tests, fixture integrity checks,
  and lint standard v1 in `tools/gate.sh`.
- [Validation report](docs/validation-report.json): committed f64/f32 route O maxima, replayed and
  compared by `tests/validation_report.rs`; README lists the measured errors and stated ranges.
- [Owner release checklist](docs/release-checklist-0.1.md), including package contents and open points.
  Publication remains disabled until the owner performs the first publish.
