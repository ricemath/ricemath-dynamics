# PLAN: ricemath-dynamics

Status 2026-12-01: all rows of release 0.1 are done. Release 0.1.0 is ready for the owner to publish;
nothing is published and `publish = false` remains set. The row keys below use their tails (the service
adds the project prefix `DYN-`). Plan source: the owner's `ricemathplan` directory
(domains/struct-structural-architectural.md row STRUCT-6).

## Why this crate is still worth it (overlap check)

1. The plan row names no Rust overlap, and the shelf table lists none: Rust has no maintained crate for
   SDOF response, response spectra and modal combination. OpenSeesPy has a custom licence (not read).
2. `no_std`, `f32` and no allocation: the time-step methods and the spectrum run on a microcontroller
   (vibration monitors, shake-table controllers), which the Python and C++ programs do not.
3. Every value is checked by two mpmath routes at 60 digits and scipy, with committed fixtures that any
   port (WebAssembly, C, Python bindings) can replay.
4. Provenance is clean: written from the mathematics, no code of another program read.

## Scope of release 0.1

Linear structural dynamics, for `f32` and `f64`:

- The system `Sdof` (omega, zeta) from omega, from the period, or from m, k, c.
- `free_response`: the free vibration for every damping ratio (seed).
- `harmonic_response`, `resonance_peak`: the steady state under a harmonic force.
- `step_response`, `rectangular_pulse_response`, `ramp_step_response`: closed-form responses from rest.
- `newmark` (any gamma, beta: average and linear acceleration), `central_difference` (explicit, with the
  stability limit), `piecewise_exact` and `piecewise_peak` (exact for a load linear between samples).
- `response_spectrum`: SD, PSV, PSA of a ground acceleration record for a list of periods.
- `rayleigh_coefficients`, `rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power`.
- `modes`, `modes_work_len`: the generalized symmetric eigenproblem `K phi = omega^2 M phi` of a small
  dense system (Cholesky and cyclic Jacobi), mass-normalized modes.
- `participation`, `srss`, `cqc_correlation`, `cqc`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation (the caller gives the output and work
memory as slices); no unsafe code; `publish = false` until the owner publishes; dependency `libm` only, no
dev-dependency. The crate is unit-neutral (one consistent unit system; radians; omega in radians per unit
time).

Adjustments to the plan row STRUCT-6 (2026-12-01). The owner can change each one:

1. The book of Chopra was not read (`read: none`). Every method is written from the mathematics and
   checked by two independent mpmath routes.
2. "Duhamel" is covered by the closed-form step, pulse and ramp responses and by the piecewise exact
   method (the exact Duhamel integral of a load linear between samples). There is no general numerical
   Duhamel quadrature in 0.1.
3. MDOF response is covered by helpers only: modes, participation factors and the SRSS/CQC combination
   of peak modal responses. A time-step method for a coupled MDOF system (it needs a linear solve), modal
   time-history superposition and non-classical damping are later.
4. Response spectra are elastic only (SD, PSV, PSA). No inelastic (constant ductility) spectra, no total
   acceleration spectrum, no design spectra (design code equations belong to `ricemath-loads`, STRUCT-8,
   owner decision D13).
5. Linear systems only: no nonlinear SDOF (elastoplastic, bilinear) in 0.1.

## Design points

| Point | Rule |
|---|---|
| D1 | `Float` (`src/float.rs`): a sealed trait for `f32` and `f64` with the constants and the `libm` functions the crate needs (sqrt, exp, ln, sin, cos, atan2, hypot); `from_f64` rounds to the type. |
| D2 | `Sdof<T>` (`src/system.rs`, `#[non_exhaustive]`, public fields `omega`, `zeta`): the equation of motion per unit mass `u'' + 2 zeta omega u' + omega^2 u = p(t)`. The constructors check: omega, m, k, period finite and > 0; zeta, c finite and >= 0. |
| D3 | `Error<T>` (`src/error.rs`, `#[non_exhaustive]`): `InvalidInput { name, reason }`, `Unstable { limit }`, `NotPositiveDefinite { column }`, `NotConverged { sweeps }`. Inputs are checked first, in the order of the arguments; helpers `crate::error::{invalid, check_finite, check_positive, check_nonnegative}`. |
| D4 | Time histories: the load `p` (force per unit mass, or `-ag`) is sampled at `t_i = i dt`; `init = [u0, v0]`; the output is `out: &mut [[T; 3]]` with `out[i] = [u_i, v_i, a_i]` and `out.len() >= p.len()`. `a_0 = p_0 - 2 zeta omega v0 - omega^2 u0`. |
| D5 | Free vibration (seed): one formula `u = E C u0 + E S (v0 + sigma u0)` for every zeta; `crate::free::transition(sys, t)` gives `E C` and `E S` with the series near `zeta = 1` and the two-exponential form for `zeta > 1` (module doc of `src/free.rs`). The piecewise exact method uses it with `t = dt`. |
| D6 | Pulse responses are per unit static deflection and are written with `free_response`. |
| D7 | Each time-step method has the exact operation order of its stub doc (the fixture bounds were measured with it). |
| D8 | `modes`: `phi[j * n + i]` = component i of mode j; omega2 rising; mass-normalized; sign rule: the first component with `2 |x| >= max |x|` is positive (a symmetric structure has modes with two components of equal size, so "the largest component" is not a stable rule). Work `3 n n`. |
| D9 | Combination: SRSS and CQC scale by the largest response first (no overflow or underflow of the squares, also in f32); CQC uses one damping ratio for all modes. |
| D10 | Accuracy. Each fixture row holds its bound `|y - o| <= k * eps * scale` (eps of the type). `scale` is stated per function in the fixture header and the spec (for a time history: the largest value of the component over the record times `1 + omega t_i`). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16. |

One public module per row, declared in the seed. A stub holds only its doc (row, signatures, spec name,
method). Only the seed items are re-exported at the crate root now; the report row adds the other
re-exports, so no function row edits `src/lib.rs`.

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites its book or
paper with `read: none` and no locator. No code of OpenSees or another program was read or copied
(`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath at 60 digits of the stated formula or method, with the inputs rounded to the type | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: `mpmath.expm` of the state matrix (free vibration) and of the augmented 4 by 4 matrix (piecewise exact, spectrum); the Duhamel integral by `mpmath.quad` (pulses, f64 file); a 3 by 3 solve of the Newmark equations per step; the rearranged central difference recurrence; the complex transfer function; `mpmath.findroot` (peak, decay, half power); a 2 by 2 solve (Rayleigh); `mpmath.eig` of `M^-1 K` (modes); matrix products (participation); the white-noise integral (CQC correlation). The generator stops when O and S differ (largest difference 5e-32 of the scale over 1780 values) | the generator only |
| X | scipy `linalg.expm`, `signal.lsim`, `integrate.solve_ivp`, `linalg.eigh`, `optimize.minimize_scalar`, numpy float64: a coarse check | the `x` column |
| P | Properties in the test files: energy of an undamped system, continuity at zeta = 1, convergence order of Newmark, the stability limit of central difference, sums of effective masses, rho(1) = 1, the input error rows | the test files |

Input records (`tests/fixtures/records.tsv`, made by the generator from stated formulas): `quake` (600
samples, dt 0.01, a sum of three sines under an envelope), `sine` (300, period 0.8), `zero` (401), `unit`
(201). Hard cases in the fixtures: zeta = 0, 1 - 2^-40, 1, 1 + 1e-9, 50 and 1e4 (free vibration); long
times (omega t = 4000); resonance with and without damping (r = 1); r = 1e6; the peak near
zeta = 1/sqrt(2); a step much shorter than the period (`omega dt = 12.6`, average acceleration and
piecewise exact); `omega dt = 1.99` and `> 2` (central difference); a long period (T = 10 s, cancellation
in the particular solution); an overdamped system under a step; spectrum periods from 0.02 to 10 s;
near-equal Rayleigh frequencies; two near-equal natural frequencies (values only: the modes are
ill-conditioned); a consistent (full) mass matrix; responses of 1e20 and 1e-25 in f32 (SRSS, CQC).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
items are set from a float mirror of the method stated in the stub doc, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (case, index), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `Sdof`, `free_response`, oracle, fixtures, stubs, specs, gate | - |
| HARMONIC-RESPONSE | `harmonic`: `harmonic_response`, `resonance_peak` | - |
| PULSE-RESPONSES | `pulse`: 3 items | - |
| NEWMARK-BETA | `newmark`: `newmark` | - |
| CENTRAL-DIFFERENCE | `central`: `central_difference` | - |
| PIECEWISE-EXACT | `piecewise`: `piecewise_exact`, `piecewise_peak` | - |
| DAMPING-ESTIMATES | `damping`: 4 items | - |
| GENERALIZED-EIGEN | `modes`: `modes`, `modes_work_len` | - |
| MODAL-COMBINATION | `modal`: 4 items | - |
| RESPONSE-SPECTRUM | `spectrum`: `response_spectrum` | piecewise row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/` (stateless): C functions for the 21 functions named in the rows and the `Sdof` items in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module, private JavaScript wrapper and types, fixture replay with native bits, docs/wasm.md and gate-checked Node example | C library rows |
| PYTHON-1 to -4 | Private ctypes package, full f64/f32 API, equal-bit fixture replay, thread tests, docs/python.md and gate-checked example; not published, no wheel | C library rows |

Each function row edits only its own module file and spec file and creates its own test file, so the
eight rows without a dependency run in parallel without conflicts.

## Later (not 0.1)

MDOF time stepping (Newmark with a linear solve), modal time-history superposition, non-classical
damping and complex modes, nonlinear SDOF (elastoplastic, bilinear) and inelastic spectra, total
acceleration and energy spectra, a general Duhamel quadrature, Fourier amplitude spectra (with the
spectral shelf), design spectra (STRUCT-8, after owner decision D13), units, the Python package,
calculator pages, WebAssembly, the platform matrix.

## Not measured or not done in the seed

- The fixtures of the stub items were checked against a float mirror of each stated method (numpy), not
  against Rust code of the rows: no throwaway Rust implementation of the stubs was written in the seed
  session.
- The float mirror uses the C library of the host for `exp`, `sin`, `cos` and `sqrt`, the crate uses
  `libm`; the factor 4 covers the difference.
- Route S of the pulse responses (the Duhamel integral) runs for the f64 file only (time); the f32 rows
  have route O and X.
- Route X of `newmark` and `central_difference` is coarse: scipy `lsim` is the exact solution, not the
  method; the x value is kept where it is within 0.1 of the scale (4 values dropped per file).
- No comparison with the worked examples of Chopra (book not read, not on this machine).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
