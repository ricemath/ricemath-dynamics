# ricemath-dynamics

Compute linear structural dynamics in Rust for engineers and scientists: SDOF vibration, Newmark-beta time histories, elastic response spectra, and SRSS/CQC modal combinations in consistent units.

A pure Go port of every function is in `go/` (package `dynamics`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## What you can compute

The [guide index](docs/guide/index.md) maps common questions to these pages.

- [Compute free vibration of a damped SDOF system](docs/guide/free-vibration-of-damped-sdof.md): displacement, velocity, and acceleration for every damping ratio.
- [Compute harmonic response and resonance](docs/guide/harmonic-response-and-resonance.md): amplification, phase lag, and transmissibility.
- [Compute step, pulse, and ramp response](docs/guide/step-pulse-and-ramp-response.md): closed-form Duhamel responses from rest.
- [Compute time histories from sampled loads](docs/guide/time-history-from-sampled-loads.md): Newmark-beta, central difference, and piecewise exact integration.
- [Compute an elastic earthquake response spectrum](docs/guide/elastic-earthquake-response-spectrum.md): spectral displacement (SD), pseudo-velocity (PSV), and pseudo-acceleration (PSA).
- [Estimate damping and fit Rayleigh coefficients](docs/guide/damping-estimates-and-rayleigh-coefficients.md): free decay, half-power frequencies, and Rayleigh damping.
- [Compute natural modes and combine modal peaks](docs/guide/natural-modes-and-modal-combination.md): Cholesky and cyclic Jacobi, participation factors, SRSS, and Der Kiureghian CQC.

## Install and compute an elastic response spectrum

Version 0.1.0 is ready for the owner's first publication; it is not yet on crates.io and retains `publish = false`.
After publication, add this dependency to your Cargo manifest:

```toml
[dependencies]
ricemath-dynamics = "0.1.0"
```

Until then, use a local checkout with `ricemath-dynamics = { path = "../ricemath-dynamics" }`.
See the [release checklist](docs/release-checklist-0.1.md) for publication status.
This example computes an elastic response spectrum from a ground acceleration record, starting from rest:

```rust
use ricemath_dynamics::{Error, response_spectrum};
let ag = [0.0_f64, 0.2, -0.1, 0.0]; // Ground acceleration in m/s².
let periods = [0.2, 1.0, 2.0]; // Natural periods in seconds.
let mut spectrum = [[0.0; 3]; 3];
// Sample interval: 0.01 s. Damping ratio: 0.05.
response_spectrum(&ag, 0.01, 0.05, &periods, &mut spectrum)?;
assert!(spectrum.iter().flatten().all(|x| x.is_finite()));
assert!(spectrum.iter().flatten().all(|x| *x >= 0.0));
// Each row holds [SD (m), PSV (m/s), PSA (m/s²)].
Ok::<(), Error<f64>>(())
```

Spectra and `piecewise_peak` use peaks at sample times; extrema between samples are not searched.
The `response_spectrum` function is elastic and contains pseudo-acceleration, not total acceleration or design-code spectra.
The crate also ships extension APIs and the Go, C, WASM, Python and Perl bindings; see `docs/sverif/report.md` for their verification limits.

### Scope: release 0.1 and the shipped extensions

The `PLAN.md` section "Scope of release 0.1" lists the linear SDOF functions, the elastic response spectrum, Rayleigh damping estimates, modes, participation, SRSS and CQC. Everything in it ships, unchanged.
These public functions also ship, outside that 0.1 scope list (each has rustdoc with units, range and an example):

- Pulses: `half_sine_pulse_response`, `triangular_pulse_response`.
- Damping matrices: `rayleigh_damping_matrix`, `modal_damping_matrix`, `modal_damping_ratios`.
- MDOF time stepping and modal history: `newmark_mdof` (with `newmark_mdof_work_len`), `modal_time_history`, `modal_force_frf`, `modal_ground_frf`.
- Nonlinear SDOF and energy: `newmark_bilinear`, `energy_history`, `input_energy_spectrum`.
- Spectra: `spectrum::response_spectrum_total` (total acceleration), `ductility_demand`, `yield_strength_for_ductility`, `constant_ductility_spectrum` (inelastic).

`PLAN.md` still lists several of these under "Later" and in its 0.1 exclusions; the plan is immutable, so this list is the record of what ships, and the stale plan entries stay for owner reconciliation.
Open owner decisions: the calculation policy wording of D6.2 (no different arithmetic policy is adopted), and the contract differences in D4.11 (sign invariance of CQC), D4.13 (central difference as beta = 0) and D4.15 (harmonic-record comparison).

## Function index

Every free function re-exported by [the crate root](src/lib.rs) is listed here, followed by the `Sdof` methods.
Use one consistent unit system. The examples below use metres (m), seconds (s), and kilograms (kg).
`omega` is circular frequency (rad/s), `zeta` is a dimensionless damping ratio, and angles are radians.
A sampled load `p` is force per unit mass (m/s²), or `-ag` for ground acceleration `ag`.
For pulse functions, `u` is displacement divided by static deflection and `v` is velocity divided by static deflection.

| Function | Returns or writes (units) | Main inputs (units) | Note |
|---|---|---|---|
| `free_response` | `[u, v, a]` (m, m/s, m/s²) | `sys`, `u0` (m), `v0` (m/s), `t` (s) | Closed-form free vibration for every damping ratio. |
| `harmonic_response` | `[rd, phase, rv, ra, tr]` (factors dimensionless; phase rad) | `zeta`, forcing/natural frequency ratio `r` (dimensionless) | Displacement, velocity, acceleration amplification and transmissibility. |
| `resonance_peak` | `[r_peak, rd_peak]` (dimensionless) | `zeta` (dimensionless) | Requires positive damping; returns `[0, 1]` when no nonzero-frequency peak exists. |
| `step_response` | Normalized `[u, v]` (dimensionless, s⁻¹) | `sys`, `t` (s) | Unit step from rest. |
| `rectangular_pulse_response` | Normalized `[u, v]` (dimensionless, s⁻¹) | `sys`, duration `td`, `t` (s) | Rectangular pulse from rest. |
| `ramp_step_response` | Normalized `[u, v]` (dimensionless, s⁻¹) | `sys`, rise time `tr`, `t` (s) | Ramp to a constant force from rest. |
| `newmark` | Writes `[u, v, a]` per sample (m, m/s, m/s²); returns `()` | `sys`, `gamma`, `beta` (dimensionless), `dt` (s), `p`, initial `[u0, v0]`, `out` | Newmark-beta; average and linear acceleration choices. |
| `central_difference` | Writes `[u, v, a]` per sample (m, m/s, m/s²); returns `()` | `sys`, `dt` (s), `p`, initial `[u0, v0]`, `out` | Explicit method; requires `omega * dt < 2`. |
| `piecewise_exact` | Writes `[u, v, a]` per sample (m, m/s, m/s²); returns `()` | `sys`, `dt` (s), `p`, initial `[u0, v0]`, `out` | Exact solution for a load linear between samples. |
| `piecewise_peak` | Maximum sampled absolute displacement (m) | `sys`, `dt` (s), `p` | Same piecewise linear load, starting from rest. |
| `response_spectrum` | Writes `[SD, PSV, PSA]` per period (m, m/s, m/s²); returns `()` | `ag` (m/s²), `dt` (s), `zeta`, periods (s), `out` | Piecewise exact oscillator response from rest; sample peaks only. |
| `rayleigh_coefficients` | `[a0, a1]` (s⁻¹, s) | Two distinct `omega` (rad/s), two `zeta` (dimensionless) | Fits mass- and stiffness-proportional damping. |
| `rayleigh_ratio` | Damping ratio (dimensionless) | `a0` (s⁻¹), `a1` (s), `omega` (rad/s) | Computes `a0 / (2 omega) + a1 omega / 2`. |
| `zeta_from_decay` | Damping ratio (dimensionless) | `u_first`, `u_last` (same displacement units), cycle count | Logarithmic decrement of positive free-decay peaks. |
| `zeta_from_half_power` | Damping ratio (dimensionless) | `f1`, `f2` (same frequency units, e.g. Hz) | Exact half-power relation stated in the spec. |
| `modes_work_len` | Work slice length (number of scalar elements) | Matrix order `n` (count) | `3 * n * n`; the length must fit in `usize`. |
| `modes` | Writes `omega2` (s⁻²), mass-normalized `phi` (kg⁻¹ᐟ²); returns `()` | Stiffness `k` (N/m), mass `m` (kg), order `n`, output and work slices | Cholesky and cyclic Jacobi solve `K phi = omega² M phi`; eigenvalues sorted ascending. |
| `participation` | `[gamma, effective_mass]` (inverse mode-shape units, kg) | Mass matrix (kg), `n`, one mode `phi`, dimensionless influence `iota` | For mass-normalized modes, `gamma` has units kg¹ᐟ². |
| `srss` | Combined modal peak (same units as `r`) | Modal peaks `r` (one consistent response unit) | Square root of sum of squares. |
| `cqc_correlation` | Correlation coefficient (dimensionless) | Frequency ratio `beta`, common `zeta` (dimensionless) | Der Kiureghian complete quadratic combination correlation. |
| `cqc` | Combined modal peak (same units as `r`) | Modal peaks `r`, frequencies `omega` (rad/s), common `zeta` | Complete quadratic combination, including cross-modal correlations. |
| `Sdof::new` | `Sdof` with `omega` (rad/s), `zeta` (dimensionless) | `omega` (rad/s), `zeta` | Validates frequency and damping. |
| `Sdof::from_period` | `Sdof` | Natural period (s), `zeta` | Converts period to circular frequency. |
| `Sdof::from_mass_stiffness` | `Sdof` | Mass (kg), stiffness (N/m), viscous damping (N·s/m) | Computes `omega` and `zeta`. |
| `Sdof::period` | Natural period (s) | `&self` | `2 pi / omega`. |
| `Sdof::damped_omega` | Damped circular frequency (rad/s) | `&self` | Zero for critical or overdamping. |

Matrices use row-major storage. `modes` stores component `i` of mode `j` at `phi[j * n + i]`.
Modes satisfy `phiᵀ M phi = 1`; `participation` takes one mode at a time.
`Float` is the sealed arithmetic trait for `f32` and `f64`; `Error` is the shared error type; `VERSION` is the version string.

## Errors and input rules

Fallible calls return `Result<_, Error<T>>`. The enum is non-exhaustive; include a fallback when matching it.

- `InvalidInput { name, reason }`: non-finite values, values outside the domain, empty required records, or short slices. Checks follow argument order; the first failure names the input.
- `Unstable { limit }`: `central_difference` rejects `dt >= 2 / omega`; `limit` is the exclusive time-step limit in the chosen time unit.
- `NotPositiveDefinite { column }`: `modes` finds a non-positive mass-matrix Cholesky pivot; columns count from zero.
- `NotConverged { sweeps }`: `modes` fails to converge within its stated limit of 30 sweeps.

Frequencies, periods, mass, stiffness, time steps, and pulse durations must be finite and positive.
Damping ratios must be finite and nonnegative, except `resonance_peak`, `cqc_correlation`, and `cqc` require positive damping.
Time must be nonnegative. Undamped harmonic resonance (`zeta = 0`, `r = 1`) returns `InvalidInput`.
Newmark `gamma` and `beta` must be positive. Rayleigh coefficients may be signed but finite.
Decay requires `0 < u_last <= u_first` and at least one cycle; half-power frequencies require `0 < f1 < f2`.
For time histories, provide at least as many output rows as load samples, with finite initial displacement and velocity.
For `modes`, provide symmetric matrices and a positive-definite mass matrix, with output and work slices sized as its [spec](spec/modes.yaml) states.
See [the specs](spec/) and each public item's rustdoc for full argument checks.

Choose `f32` or `f64` with a type annotation such as `0.05_f32` or `0.05_f64`; results use the same type.
Disable the default `std` feature with `ricemath-dynamics = { version = "0.1.0", default-features = false }` for `no_std`.
The library allocates nothing; callers supply output and work slices. Transcendental functions use `libm` through `Float`.

## Accuracy and validation

[The validation report](docs/validation-report.json) records 3,870 fixture rows across `f32` and `f64`, including 120 error rows and 3,321 route X comparisons.
Route O uses mpmath at 60 digits with inputs rounded to the tested type; route S checks independent calculations during fixture generation, with coverage described in [PLAN.md](PLAN.md).
Route X uses scipy/numpy float64 as a coarse check; route P tests mathematical properties and input errors in the Rust test files.
The report's `worst` is route O error divided by `eps * scale`, not relative error; each fixture supplies its own `k` for the bound `|y - o| <= k * eps * scale`.
These are fixture measurements, not accuracy guarantees for every input; the report does not count route S or P checks.

## C library

The stateless C library `capi/` exposes the functions listed in [docs/c-api.md](docs/c-api.md) with the bits of the Rust result and builds without `std`.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
The C library is not published.

## JavaScript and WebAssembly

The private JavaScript package in `wasm/js/` calls the WebAssembly module in f64 and f32; it is not published.
See [docs/wasm.md](docs/wasm.md) for build commands, Node usage, rules and an example whose output the gate checks.
The Perl binding `Math::RiceMath::Dynamics` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).

## Python

The PyPI package is `pyrmdynamics` (`pip install pyrmdynamics`, `import pyrmdynamics`): a platform wheel that holds the C library and calls it in f64 and f32 with standard-library ctypes.
See [docs/python.md](docs/python.md) for setup, the API, thread rules and a checked example.

## Citations and licence

[The specs](spec/) record these method citations with `read: none` and `locator: missing` (no source text was read):

- A. K. Chopra, *Dynamics of Structures*: SDOF response, damping, spectra, and modal methods.
- R. W. Clough and J. Penzien, *Dynamics of Structures*: free vibration.
- N. M. Newmark, *A method of computation for structural dynamics* (1959): Newmark-beta integration.
- N. C. Nigam and P. C. Jennings, *Calculation of response spectra from strong-motion earthquake records* (1969): piecewise exact response and spectra.
- A. Der Kiureghian, *A response spectrum method for random vibration analysis of MDF systems* (1981): CQC correlation.
- G. H. Golub and C. F. Van Loan, *Matrix Computations*: Cholesky and cyclic Jacobi.

mpmath 1.4.1, numpy 2.5.5, and scipy 1.18.1 supply reference values only; their spec citations also record `read: none` (source not read).
See [PROVENANCE.md](PROVENANCE.md) and [NOTICE](NOTICE) for roles and licences. No upstream code was ported.

Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](Cargo.toml). Copyright © 2026 Kevin J. Rice.
