# ricemath-dynamics

Structural dynamics in Rust for `f32` and `f64`: the free vibration of a damped single-degree-of-freedom
(SDOF) system for every damping ratio, the harmonic steady state and resonance peak, the responses to a
step, a rectangular pulse and a ramp, three time-step methods for a sampled load (Newmark-beta, central
difference, piecewise exact), the elastic response spectrum of a ground acceleration record, Rayleigh
damping and damping estimates, natural frequencies and mass-normalized modes of small multi-degree-of-
freedom systems (`K phi = omega^2 M phi`), participation factors, and the SRSS and CQC combinations. The
caller gives the output and work memory as slices: no allocation, `no_std`, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All release 0.1 items are implemented and validated. Version 0.1.0 is ready for the owner's first
publish. Nothing is on crates.io yet; the crate keeps `publish = false`.
See the [release checklist](docs/release-checklist-0.1.md) for the remaining owner steps.

Every function is checked against an mpmath oracle at 60 digits with a second, independent mpmath route
(for example the matrix exponential of the state matrix, the Duhamel integral, a direct solve of the
Newmark equations), with bounds of a few units of rounding measured with a float mirror of the stated
method, and against scipy and numpy values as a coarse check.

```rust
use ricemath_dynamics::{Sdof, free_response};

// m = 2, k = 800, c = 4 in one consistent unit system: omega = 20 rad/s, zeta = 0.05.
let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0).unwrap();
let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.25).unwrap();
// u, v and a are the displacement, velocity and acceleration at t = 0.25.
```

For an elastic response spectrum, give a ground acceleration record, its sample interval, damping,
and oscillator periods. Each output row is `[SD, PSV, PSA]`; the peak is taken at the sample times.

```rust
use ricemath_dynamics::response_spectrum;

let ag = [0.0_f64, 0.2, -0.1, 0.0];
let periods = [0.2, 1.0, 2.0];
let mut spectrum = [[0.0; 3]; 3];
response_spectrum(&ag, 0.01, 0.05, &periods, &mut spectrum).unwrap();
// If ag is in m/s^2 and time in seconds: SD is in m, PSV in m/s, PSA in m/s^2.
```

The crate is unit-neutral: the caller gives every value in one consistent unit system; angles are in
radians and `omega` in radians per unit time. The load of a time-step method is the force per unit mass
(or `-ag` for a ground acceleration `ag`).

This crate is a calculation library, not a design tool. It does no design code check and holds no seismic
hazard data; check every result that a design depends on.

## Functions

Every spec item and the shared root API are listed below. Summaries and ranges come from `spec/`.
The last columns are the largest route O errors from [the validation report](docs/validation-report.json),
in units of `eps * scale` for each fixture row, **not relative errors or units of the bound**.
`eps` is the type's machine epsilon; the permitted bound is `k * eps * scale` (see the specs).
Where several methods share an item (`Sdof`, `newmark`), the maximum is taken over those methods.
A dash means no separate numerical measurement; `modes_work_len` is exercised by the modes tests.
These are measured fixture results, not error guarantees for every input in the stated range.

| Item | What it gives (spec summary) | Stated range (short form) | Route O f64 | Route O f32 |
|---|---|---|---:|---:|
| `Sdof` | the linear SDOF system (omega, zeta) and its constructors | m, k, period, omega finite, > 0; c, zeta finite, >= 0 | 1.250e+00 | 5.985e-01 |
| `free_response` | the free vibration of a damped SDOF system from an initial state (closed form, every zeta) | u0, v0 finite; t finite, >= 0; zeta from 0 to 1e4 tested, also 1 - 2^-40, 1 and 1 + 1e-9 | 9.852e-01 | 5.639e-01 |
| `harmonic_response` | the steady-state amplification factors, phase, transmissibility and resonance peak | zeta, r finite, >= 0; zeta = 0 with r = 1 is an error; resonance_peak: zeta > 0 | 1.639e+00 | 1.226e+00 |
| `resonance_peak` | the steady-state amplification factors, phase, transmissibility and resonance peak | zeta, r finite, >= 0; zeta = 0 with r = 1 is an error; resonance_peak: zeta > 0 | 1.000e+00 | 4.319e-01 |
| `step_response` | the response from rest to a unit step, a rectangular pulse and a ramp to a constant (per unit static deflection) | td, tr finite, > 0; t finite, >= 0; zeta 0, 0.05, 1 and 2 tested | 3.524e-01 | 3.453e-01 |
| `rectangular_pulse_response` | the response from rest to a unit step, a rectangular pulse and a ramp to a constant (per unit static deflection) | td, tr finite, > 0; t finite, >= 0; zeta 0, 0.05, 1 and 2 tested | 3.622e-01 | 5.232e-01 |
| `ramp_step_response` | the response from rest to a unit step, a rectangular pulse and a ramp to a constant (per unit static deflection) | td, tr finite, > 0; t finite, >= 0; zeta 0, 0.05, 1 and 2 tested | 4.000e+00 | 3.997e+00 |
| `newmark` | the Newmark-beta method (average and linear acceleration) for a sampled load | gamma, beta, dt finite, > 0; p not empty and finite; out at least p.len() rows | 7.893e+02 | 9.921e+02 |
| `central_difference` | the central difference method (explicit, stable for omega dt < 2) for a sampled load | dt finite, > 0, omega dt < 2 (else Unstable); p not empty and finite | 1.261e+02 | 1.859e+02 |
| `piecewise_exact` | the exact response for a load linear between samples, and the peak displacement from rest | dt finite, > 0; p not empty and finite; every zeta | 5.973e+02 | 3.236e+02 |
| `piecewise_peak` | the exact response for a load linear between samples, and the peak displacement from rest | dt finite, > 0; p not empty and finite; every zeta | 3.398e+02 | 1.032e+02 |
| `response_spectrum` | the elastic response spectrum (SD, PSV, PSA) of a ground acceleration record | ag not empty and finite; dt > 0; zeta >= 0; periods finite, > 0; 0.02 to 10 s tested with dt = 0.01 | 3.400e+02 | 1.032e+02 |
| `rayleigh_coefficients` | Rayleigh damping coefficients and ratios, and the damping ratio from a free decay or the half-power frequencies | omegas finite, > 0 and different; zetas >= 0; 0 < u_last <= u_first; cycles >= 1; 0 < f1 < f2 | 5.341e-01 | 5.350e-01 |
| `rayleigh_ratio` | Rayleigh damping coefficients and ratios, and the damping ratio from a free decay or the half-power frequencies | omegas finite, > 0 and different; zetas >= 0; 0 < u_last <= u_first; cycles >= 1; 0 < f1 < f2 | 0.000e+00 | 1.875e-01 |
| `zeta_from_decay` | Rayleigh damping coefficients and ratios, and the damping ratio from a free decay or the half-power frequencies | omegas finite, > 0 and different; zetas >= 0; 0 < u_last <= u_first; cycles >= 1; 0 < f1 < f2 | 2.518e+01 | 3.379e+01 |
| `zeta_from_half_power` | Rayleigh damping coefficients and ratios, and the damping ratio from a free decay or the half-power frequencies | omegas finite, > 0 and different; zetas >= 0; 0 < u_last <= u_first; cycles >= 1; 0 < f1 < f2 | 6.104e-01 | 4.166e-01 |
| `modes_work_len` | work slice length for the generalized eigenproblem | n >= 1 for modes; size calculation only | — | — |
| `modes` | natural frequencies squared and mass-normalized modes of K phi = omega^2 M phi (Cholesky and cyclic Jacobi) | n >= 1; K symmetric, M symmetric positive definite (else NotPositiveDefinite); at most 30 sweeps (else NotConverged) | 2.444e+00 | 2.456e+00 |
| `participation` | participation factors, effective modal masses, and the SRSS and CQC combinations | n >= 1; phi^T M phi > 0; r not empty and finite; omega > 0; zeta > 0 | 2.721e-01 | 4.079e-01 |
| `srss` | participation factors, effective modal masses, and the SRSS and CQC combinations | n >= 1; phi^T M phi > 0; r not empty and finite; omega > 0; zeta > 0 | 0.000e+00 | 2.107e-01 |
| `cqc_correlation` | participation factors, effective modal masses, and the SRSS and CQC combinations | n >= 1; phi^T M phi > 0; r not empty and finite; omega > 0; zeta > 0 | 2.260e+00 | 1.352e+00 |
| `cqc` | participation factors, effective modal masses, and the SRSS and CQC combinations | n >= 1; phi^T M phi > 0; r not empty and finite; omega > 0; zeta > 0 | 2.460e-01 | 8.312e-02 |
| `Float` | sealed arithmetic and libm interface | f32 and f64 only | — | — |
| `Error` | invalid input, instability, non-positive mass matrix or non-convergence | non-exhaustive enum | — | — |
| `VERSION` | crate version string | 0.1.0 | — | — |

`Sdof` includes `new`, `from_period`, `from_mass_stiffness`, `period`, `damped_omega`, and the fields
`omega` and `zeta`. `Float` supplies the constants, conversions, arithmetic helpers, transcendental
functions and finite/NaN checks used by the generic API. The public modules `free`, `harmonic`, `pulse`,
`newmark`, `central`, `piecewise`, `spectrum`, `damping`, `modes` and `modal` also expose their items;
the table uses their root re-exports.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
