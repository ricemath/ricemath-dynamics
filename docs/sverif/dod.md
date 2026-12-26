SVERIF definitions of done, written from the inputs only, 2026-12-06, base 796d93a

## Input limits

Read: PLAN.md (scope, design points D1 to D10, "Later (not 0.1)"), the header fields of spec/*.yaml (name, status,
signatures, range_note), the `pub use` lines of src/lib.rs, the function names of capi/include/ricemath_dynamics.h,
go/*.go, wasm/js/dynamics.d.ts and python/ricemath_dynamics. Not read: function bodies in src/, tests/, tools/oracle/.
Not run: any test.
SKIPPED: upstream sources (mpmath, numpy, scipy, Chopra) were not opened or downloaded; the upstream names are taken
from the spec fields and PLAN.md. There is no upstream "module" with a public function list for STRUCT-6 (the source
is a book), so the "every upstream public function" part of D1 is checked against the scipy functions of PROVENANCE.md
(`linalg.expm`, `linalg.eigh`, `signal.lsim`, `integrate.solve_ivp`) as route X references only.
Note for SVERIF-2: spec/ lists 20 files, and src/lib.rs declares 11 modules. The specs damping_matrix, ductility,
elastoplastic, energy, modal_frf, modal_history, newmark_mdof, pulse_shapes and spectrum_total have no src/<name>.rs
file in the base listing, while the C header has `rm_dynamics_*` functions for them. D1.3 and D1.4 settle this.
Routes: O = crate oracle (mpmath, 60 digits), X = scipy/numpy float64, P = path of the test files.

| id | statement | input | check by SVERIF-2 |
|---|---|---|---|
| D1.1 | Each of these exists with the PLAN.md name: `Sdof` (new, from_period, from_mass_stiffness, period, damped_omega), `free_response`, `harmonic_response`, `resonance_peak`, `step_response`, `rectangular_pulse_response`, `ramp_step_response`, `newmark`, `central_difference`, `piecewise_exact`, `piecewise_peak`, `response_spectrum`, `rayleigh_coefficients`, `rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power`, `modes`, `modes_work_len`, `participation`, `srss`, `cqc_correlation`, `cqc` | PLAN.md lines 18-36 | `grep -n 'pub fn\|pub const fn' src/*.rs`, one name per item |
| D1.2 | `Error<T>` has the four variants InvalidInput{name,reason}, Unstable{limit}, NotPositiveDefinite{column}, NotConverged{sweeps}, is `#[non_exhaustive]`; `Sdof` has public `omega`, `zeta`, is `#[non_exhaustive]`; `Float` is sealed and implemented for f32 and f64 only | PLAN.md D1-D3 | read src/error.rs, src/system.rs, src/float.rs with a line filter; a doc test of an outside impl of `Float` fails to compile |
| D1.3 | Every name in the `signatures` field of each of the 20 spec files is a public item of the crate (module path or crate root) with that signature | spec/*.yaml signatures | script: extract names from signatures, `grep -n 'pub fn NAME'` in src/; list each spec name with no match |
| D1.4 | Each spec file whose module has no src/<name>.rs is either declared by another module or is listed in PLAN.md "Later (not 0.1)"; any in neither is a finding | spec/*.yaml name, PLAN.md 128-134 | `ls src`, `grep -n 'mod ' src/lib.rs`, compare with the 20 spec names |
| D1.5 | Every `pub fn` of the spec signatures that names `T: Float` is callable with f32 and f64 (one generic function, no f64 only function) | spec signatures, PLAN.md line 20 | compile a call with `f32` and `f64` of each (a doc example) |
| D1.6 | The root re-exports of src/lib.rs hold every function of the scope list of PLAN.md, and the docs state which items are only in their module | src/lib.rs 82-96, PLAN.md | `grep -n 'pub use' src/lib.rs` against D1.1 |
| D1.7 | No `todo!`, `unimplemented!`, `unreachable!` stub, stub error text or `status: planned` remains in src/ and spec/ | spec status field | `grep -rn 'todo!\|unimplemented!' src; grep -n '^status:' spec/*.yaml` shows only `implemented` |
| D1.8 | Each item of PLAN.md "Later (not 0.1)" that the crate nevertheless exposes (MDOF time stepping, modal superposition, non-classical damping, bilinear SDOF, inelastic or total spectra, energy) is marked in PLAN.md as moved into 0.1 or is a doc finding | PLAN.md 128-134 | compare the exported names with that list |
| D1.9 | The scipy functions of PROVENANCE.md (`linalg.expm`, `linalg.eigh`, `signal.lsim`, `integrate.solve_ivp`) each map to a crate function or to a PLAN.md reason | PROVENANCE.md | read the table, name the match per function |
| D1.10 | The crate is `no_std` with default feature `std`, dependency `libm` only, no dev-dependency, `#![forbid(unsafe_code)]`, license `MIT OR Apache-2.0` | PLAN.md 38-42, AGENTS.md 1.4 | `cargo tree -e normal,dev`, `grep -n 'forbid\|no_std' src/lib.rs`, read Cargo.toml |
| D1.11 | No function in src/ allocates (no `Vec`, `Box`, `String` outside `cfg(test)`) | PLAN.md owner rules | `grep -n 'Vec<\|Box<\|alloc::' src/*.rs`; each hit is in test code |
| D2.1 | `Sdof::new(omega, zeta)`, `from_period(T, zeta)`, `from_mass_stiffness(m, k, c)` give omega = 2 pi / T, sqrt(k/m), zeta = c / (2 sqrt(k m)); `period()` = 2 pi / omega; `damped_omega()` = omega sqrt(1 - zeta^2) for zeta < 1 | PLAN.md D2, spec/system.yaml formula | 20 new points, route O, tolerance of the spec |
| D2.2 | `free_response` equals u(t) of u'' + 2 zeta omega u' + omega^2 u = 0 for zeta = 0, 0.05, 1 - 2^-40, 1, 1 + 1e-9, 2, 1e4 | spec/free.yaml range_note, PLAN.md D5 | 10 fresh (omega, zeta, u0, v0, t) points per zeta, routes O and X (`solve_ivp`, `expm`) |
| D2.3 | `harmonic_response` agrees with the steady state formulas (amplitude, phase, velocity, acceleration, transmissibility as the spec names) | spec/harmonic.yaml | 10 fresh (zeta, r) points, route O |
| D2.4 | `resonance_peak` returns r = sqrt(1 - 2 zeta^2) and the matching amplitude 1 / (2 zeta sqrt(1 - zeta^2)) when the spec formula says so, else the spec peak | spec/harmonic.yaml formula | 10 fresh zeta points, route O; the peak is a maximum of `harmonic_response` over r (route X scan) |
| D2.5 | `step_response`, `rectangular_pulse_response`, `ramp_step_response` equal the closed forms per unit static deflection for zeta 0, 0.05, 1, 2 | spec/pulse.yaml, PLAN.md D6 | 10 fresh points per function, route O; route X: `signal.lsim` of the load |
| D2.6 | `newmark` equals the Newmark recurrence of its stub doc for any gamma, beta, with the operation order of PLAN.md D7; the average (1/2, 1/4) and linear acceleration (1/2, 1/6) cases agree with a route O run of the same recurrence | spec/newmark.yaml, PLAN.md line 25 | 5 fresh records per case, `out[i] = [u,v,a]`, route O |
| D2.7 | `central_difference` equals the central difference recurrence of its stub doc; the start value `a_0 = p_0 - 2 zeta omega v0 - omega^2 u0` holds | spec/central.yaml, PLAN.md D4 | 5 fresh records, route O |
| D2.8 | `piecewise_exact` is exact for a load linear between samples: it agrees with the exact solution (route X `signal.lsim` first order hold, route O) to the spec tolerance for every zeta | spec/piecewise.yaml | 5 fresh piecewise linear records, zeta 0, 0.05, 1, 2 |
| D2.9 | `piecewise_peak` returns the maximum of absolute u over the record as the spec says (value and index or time as the signature says) | spec/piecewise.yaml signatures | compare with the max of the `piecewise_exact` output, fresh records |
| D2.10 | `response_spectrum` gives SD, PSV = omega SD, PSA = omega^2 SD for each period | spec/spectrum.yaml | 5 fresh records, periods 0.02 to 10 s, dt = 0.01, route O; PSV and PSA by identity |
| D2.11 | `rayleigh_coefficients` solve zeta_i = a0 / (2 omega_i) + a1 omega_i / 2 at two omegas; `rayleigh_ratio` returns that zeta at any omega | spec/damping.yaml | 10 fresh points, route O; round trip in D4.8 |
| D2.12 | `zeta_from_decay` = delta / sqrt(4 pi^2 + delta^2) with delta = ln(u_first / u_last) / cycles (or the exact spec form); `zeta_from_half_power` = (f2 - f1) / (f2 + f1) (or the spec form) | spec/damping.yaml formula | 10 fresh points each, route O |
| D2.13 | `modes` solves K phi = omega^2 M phi: omega2 rising, `phi^T M phi = I` | spec/modes.yaml, PLAN.md D8 | 5 fresh systems n = 1 to 6, route X `linalg.eigh(K, M)`, compare omega2 and the modes up to the sign rule of D8 |
| D2.14 | `modes_work_len(n)` = 3 n n and `modes` works with exactly that work length | PLAN.md D8 | call with `3*n*n` and with one less (error) |
| D2.15 | `participation` = phi^T M r / (phi^T M phi) in the spec form | spec/modal.yaml | 10 fresh points, route O |
| D2.16 | `srss` = sqrt(sum r_i^2), `cqc_correlation` is the spec formula (Der Kiureghian form or as the spec names), `cqc` = sqrt(sum_i sum_j r_i rho_ij r_j) with one zeta | spec/modal.yaml, PLAN.md D9 | 10 fresh points each, route O |
| D2.17 | Each function above is within the bound `k eps scale` the spec states, for f32 and f64, at the fresh points (route O first, route X where it exists) | PLAN.md D10 | report max error / bound per function; the ratio must be at most 1 |
| D2.18 | For the specs outside the 0.1 scope list that the crate exposes (damping_matrix, ductility, elastoplastic, energy, modal_frf, modal_history, newmark_mdof, pulse_shapes, spectrum_total) the same check as D2.17 holds with their formula field | spec/*.yaml formula | 5 fresh points per function, route O |
| D3.1 | Each end of each `range_note` is accepted and the value just outside is rejected with `InvalidInput` naming the argument | spec/*.yaml range_note | one pair of calls per range_note end, 20 specs |
| D3.2 | Each float input of each function, given 0, a negative value, NaN, +inf, -inf, a subnormal and the largest finite value, returns an `Error` or a finite documented result, never a panic and never a silent NaN | AGENTS.md, PLAN.md D3 | table test driven by SVERIF-2, per function and argument; outcome logged |
| D3.3 | Each of the 12 explicit-recurrence and closed-form functions of D2.1 to D2.9 returns `InvalidInput` for NaN in any scalar input | PLAN.md D3 | one call per scalar argument |
| D3.4 | Checks run first, in the order of the arguments: with two bad arguments the error names the first | PLAN.md D3 | pairs of bad arguments, compare `name` |
| D3.5 | `central_difference` returns `Unstable { limit }` when omega dt >= 2, with limit = 2 / omega (the spec bound), and accepts omega dt just below 2 | spec/central.yaml, PLAN.md line 26 | boundary calls at 2 -/+ 1 ulp |
| D3.6 | `modes` returns `NotPositiveDefinite { column }` for a mass with a zero or negative pivot, naming the first bad column | PLAN.md D3, spec/modes.yaml | fresh matrices with the bad pivot in column 0, 1, n-1 |
| D3.7 | `modes` returns `NotConverged { sweeps }` when 30 sweeps do not suffice, or the file states that no input can do it | spec/modes.yaml range_note | search of 1000 random systems n up to 6 (route X for the count); if none, read the sweep rule and say so |
| D3.8 | All four `Error` variants are reachable from a public call | PLAN.md D3 | one public call per variant, quoted in the report |
| D3.9 | `free_response` is continuous across zeta = 1: the values at 1 - 2^-40, 1 and 1 + 1e-9 agree within the bound of the spec | PLAN.md D5, spec/free.yaml | route O at the three zetas, compare neighbours |
| D3.10 | `free_response` at t = 0 returns u0, v0 and a = -2 zeta omega v0 - omega^2 u0 exactly | formula of PLAN.md D4 | calls with t = 0 |
| D3.11 | `harmonic_response` with zeta = 0 and r = 1 returns an error, with zeta = 0 and r != 1 a finite result; `resonance_peak` with zeta = 0 returns an error | spec/harmonic.yaml range_note | calls |
| D3.12 | Each time-history function accepts a record of one sample and returns `out[0] = [u0, v0, a_0]` | PLAN.md D4 | calls with `p.len() == 1` |
| D3.13 | Each time-history function returns `InvalidInput` for `out.len() < p.len()` and an empty `p`, and writes nothing to `out` on error | PLAN.md D3, D4, spec/*.yaml | out filled with a marker before the call, compared after |
| D3.14 | f32 inputs whose f64 result is finite and whose f32 result overflows (omega^2 for omega > 1.8e19, the sum of squares in `srss`, `cqc`) return a documented result: no inf from the squares of SRSS and CQC | PLAN.md D9 | `srss` of [1e30, 1e30] in f32 equals sqrt(2) 1e30; also 1e-30 (no underflow) |
| D3.15 | `piecewise_exact` for omega dt very small and very large (1e-8, 1e8) and for zeta near 1 stays finite and within bound | spec/piecewise.yaml range_note | route O at the points |
| D3.16 | `response_spectrum` for the smallest and largest tested period (0.02 s and 10 s) and for a period of one sample (T = dt) is within bound | spec/spectrum.yaml range_note | route O |
| D3.17 | `modes` for n = 1 returns omega2 = k / m, phi = 1 / sqrt(m) with the sign rule; for a repeated omega2 (identical stories) and a diagonal K it still satisfies D4.5 | PLAN.md D8 | calls |
| D3.18 | The sign rule of D8 holds: the first component with `2 abs(x) >= max abs` is positive, in each mode | PLAN.md D8 | all modes of the D2.13 systems |
| D3.19 | `rayleigh_coefficients` returns `InvalidInput` for equal omegas; `zeta_from_decay` for u_last > u_first, u_last = 0 and cycles = 0 | spec/damping.yaml range_note | calls |
| D3.20 | A `Sdof` constructor with zeta = 0 and with zeta very large (1e4) works; with omega subnormal or inf returns an error | PLAN.md D2 | calls |
| D4.1 | Energy: for zeta = 0 and p = 0, `free_response` keeps 1/2 v^2 + 1/2 omega^2 u^2 constant | physics, spec/free.yaml | 20 times t, relative change within the bound |
| D4.2 | Decay: for 0 < zeta < 1 and p = 0 the energy of `free_response` falls with t | physics | 20 times t, monotone |
| D4.3 | `harmonic_response` amplitude tends to 1 for r -> 0 and to 0 for r -> infinity; it is largest near r = sqrt(1 - 2 zeta^2) | spec/harmonic.yaml | route O scan |
| D4.4 | `step_response` tends to 1 as t -> infinity for zeta > 0, the overshoot for zeta < 1 is exp(-pi zeta / sqrt(1 - zeta^2)) | spec/pulse.yaml | fresh zeta; route O |
| D4.5 | `modes` identities: K phi_j = omega2_j M phi_j (residual), phi_i^T M phi_j = delta_ij, phi_i^T K phi_j = omega2_i delta_ij, omega2 rising and > 0 | spec/modes.yaml, PLAN.md D8 | 20 fresh systems, residual within the bound |
| D4.6 | Mass scaling: with M -> a M, omega2 -> omega2 / a and phi -> phi / sqrt(a); with K -> a K, omega2 -> a omega2 | physics | fresh systems |
| D4.7 | Completeness: `sum_j participation_j * phi_j` rebuilds r (for all n modes) and `sum_j (Gamma_j)^2` equals `r^T M r` | spec/modal.yaml | fresh systems, all modes |
| D4.8 | Round trips: `rayleigh_ratio(rayleigh_coefficients(w1, z1, w2, z2), w1)` = z1 and at w2 = z2; `zeta_from_decay` of the log decrement of `free_response` returns the zeta | spec/damping.yaml | fresh points |
| D4.9 | `zeta_from_half_power` of the half power band of `harmonic_response` is within the small damping error of zeta | spec/damping.yaml | fresh zeta <= 0.05, from a route X scan |
| D4.10 | `cqc` with rho_ij = delta_ij (well separated modes, small zeta) tends to `srss`; `cqc_correlation(w, w, zeta)` = 1 and rho_ij = rho_ji, 0 <= rho <= 1 | spec/modal.yaml | fresh points |
| D4.11 | `cqc` and `srss` are invariant to the order of the modes and to the signs of r; scaling r by a scales both by abs(a) | PLAN.md D9 | fresh points |
| D4.12 | Linearity: for each time-history function, scaling p and init by a scales out by a; superposition of two loads holds within the bound | linear scope of PLAN.md | fresh records |
| D4.13 | Consistency of methods: `newmark` (1/2, 1/4) and `piecewise_exact` converge to the same u as dt -> 0 (error falls at order 2 for newmark); `central_difference` is the same as `newmark` with gamma = 1/2, beta = 0 where the spec says so | spec/newmark.yaml, spec/central.yaml | halve dt over 4 steps, the error ratio is near 4 |
| D4.14 | Stability: `newmark` with (1/2, 1/4) is stable (no growth) for a very large omega dt; for beta = 0 it is not | PLAN.md line 25 | one long run |
| D4.15 | A spectrum of a harmonic ground record has PSA near the amplification of D4.3 at the period of the record; SD of a very stiff system (T -> 0) tends to the peak ground displacement scaled by PSA = max abs(ag) | spec/spectrum.yaml | fresh records |
| D4.16 | Responses are symmetric: negating p negates out; the response at t of a pulse after td equals the free vibration from the state at td | spec/pulse.yaml, PLAN.md D6 | fresh points |
| D4.17 | Energy balance of the energy spectrum (if exposed): input energy = kinetic + strain + damping dissipated for each time | spec/energy.yaml | fresh records, route O |
| D4.18 | Constant ductility spectrum: ductility demand at the returned yield strength equals the target mu within the spec tolerance; with mu = 1 the strength equals the elastic strength; demand falls as strength rises | spec/ductility.yaml | fresh records, route X (`solve_ivp`) |
| D4.19 | Bilinear SDOF: with hardening 1 it equals the linear `newmark`; with a yield force above the peak force it equals the linear run; the residual force never exceeds the yield force beyond the hardening line | spec/elastoplastic.yaml | fresh records |
| D4.20 | MDOF: `newmark_mdof` with n = 1 equals `newmark`; with a modal basis it agrees with `modal_time_history` for classical damping; `rayleigh_damping_matrix` and `modal_damping_ratios` round trip (the ratio of the Rayleigh matrix at a mode equals `rayleigh_ratio`) | spec/newmark_mdof.yaml, spec/modal_history.yaml, spec/damping_matrix.yaml | fresh systems n = 2 to 4, route O |
| D4.21 | `response_spectrum_total` with zeta = 0 gives total acceleration equal to PSA; the half sine and the triangular pulse responses agree with step and ramp superposition | spec/spectrum_total.yaml, spec/pulse_shapes.yaml | fresh points, route O |
| D5.1 | C (capi/): the header has one `rm_dynamics_<name>` and one `rm_dynamics_<name>_f32` for each Rust function of D1.1 and D1.3 that has a generic number type; the work length helpers `rm_dynamics_modes_work_len` and `rm_dynamics_newmark_mdof_work_len` exist | capi/include/ricemath_dynamics.h | `grep -o 'rm_dynamics_[a-z_0-9]*(' header | sort -u` against the Rust list; list the differences |
| D5.2 | C: `rm_dynamics_error_kind` and `rm_dynamics_error_kind_name` map the four Rust variants and the extra codes null pointer, panic, unknown, with the same numbers as wasm (STATUS) and Python | header, wasm/js/dynamics.d.ts 3-13 | read the enum in the header; compare the numbers 0 to 7 and 100 across bindings |
| D5.3 | C: a call with a bad argument returns the status of the matching Rust error and names the argument and the reason | header | for each of the four variants, call and read the status and name |
| D5.4 | C: no panic crosses the C boundary (a panic is status PANIC); a null pointer gives NULL_POINTER | header | call with a null output |
| D5.5 | C: each function replays tests/fixtures/cases.tsv and cases_f32.tsv within the route tolerance | MANIFEST, PLAN.md D10 | run the capi test of the checked fixtures; the count of rows replayed per function is at least 1 |
| D5.6 | wasm (wasm/js/dynamics.js and .d.ts): each function of D5.1 is exported once (f64 and f32 by an option or by a name, as the .d.ts says), the `DynamicsError` carries status, code, input, reason | wasm/js/dynamics.d.ts | `grep -n 'export function' wasm/js/dynamics.d.ts` against the list of D5.1 |
| D5.7 | wasm: `STATUS` has OK 0, INVALID_INPUT 1, UNSTABLE 2, NOT_POSITIVE_DEFINITE 3, NOT_CONVERGED 4, NULL_POINTER 5, PANIC 6, UNKNOWN_ERROR 7, BAD_CALL 100 and each is reachable | wasm/js/dynamics.d.ts 3-13 | one call per status that a call can raise |
| D5.8 | wasm: each function agrees with the Rust result at 5 fresh points (route O) within the route tolerance | wasm/ | node script run of the wasm example plus fresh points |
| D5.9 | Go pure (go/): each function of D5.1 is an exported `func` (`grep -n '^func [A-Z]' go/*.go`), generic over float32 and float64 where the spec names both | go/*.go | grep; compile a call per type |
| D5.10 | Go pure: `ErrInvalidInput`, `ErrUnstable`, `ErrNotPositiveDefinite`, `ErrNotConverged` exist with `InvalidInputError{Name, Reason}`, `UnstableError`, and the matching typed errors; `errors.Is` matches each | go/errors.go 12-44 | read errors.go with a line filter; call and check each |
| D5.11 | Go pure: replays the fixtures within the route tolerance and agrees with Rust at 5 fresh points per function | go/replay_test.go (name only), MANIFEST | `go test ./...` result counts; fresh points by a script |
| D5.12 | Go cgo (go/cgo/): exposes every function of D5.9 through the C library, with the same error mapping and the same fresh point results as Go pure (bit equal for f64 where the order of operations is the same, else within the bound) | go/cgo/dynamicscgo.go | grep names; compare with Go pure at fresh points |
| D5.13 | Python ctypes (python/ricemath_dynamics): `__init__.py` exports each function of D5.1; errors are InvalidInputError, UnstableError, NotPositiveDefiniteError, NotConvergedError, NullPointerError, PanicError, UnknownError (all of `DynamicsError`) | python/ricemath_dynamics/__init__.pyi 14-20 | `python -I -c` import and list `__all__`; call per error |
| D5.14 | Python: the `.pyi` stubs and the signature of each function agree (names, argument order, f32 and f64 by `precision`) | __init__.pyi | compare the names of `__init__.pyi` and `_functions.py` |
| D5.15 | Python: replays the fixtures within the tolerance and agrees with Rust at fresh points | MANIFEST | python script over the fixture rows |
| D5.16 | A binding surface not on the base (pyo3, SIMD, any open row) is not a finding; SVERIF-2 lists the surfaces present on the base and the surface of each | task text of D5 | `ls` of capi wasm go go/cgo python |
| D5.17 | All bindings agree on argument names and order for each function, and on the output layout `out[i] = [u, v, a]` (and `[u, v, a, fs]` for the bilinear) | PLAN.md D4, spec signatures | table of the names per binding; a difference is a finding |
| D6.1 | Each public item (function, struct, const, trait, enum variant) has a doc comment with units, valid range, citation, and the f32 rule | PLAN.md, AGENTS.md citation rule, task D6 | `cargo doc` with `#![warn(missing_docs)]` output; read the doc of each item per list |
| D6.2 | The f32 rule (owner decision D45) is stated per function: published f64 coefficient formulas compute in f64 and round once; general algorithms use the caller's type | task D6 | read each doc; list functions without the sentence |
| D6.3 | Each public item has at least one doc example that compiles and runs | task D6 | `cargo test --doc` count and names, items without an example |
| D6.4 | Each citation locator in docs and spec `citations` was read as the file records: no page or equation number is stated where `read: none` is the source state | AGENTS.md citation rule, PROVENANCE.md | read the `citations` field of each spec; a locator without a read source is a finding |
| D6.5 | The crate doc, README and PLAN.md agree on the scope of 0.1; an outdated sentence (for example the Later list for bindings) is a doc finding | PLAN.md 128-134 | read both; list the differences |
| D6.6 | Each error variant is documented with the condition that raises it | PLAN.md D3 | read src/error.rs docs |
| D6.7 | The docs say the crate is unit neutral (one consistent unit system, radians, omega in radians per time) | PLAN.md 41-42 | read the crate doc |
| D7.1 | Fixtures come from tools/oracle (mpmath or scipy), never from the crate: no fixture row has a source field that names the crate | AGENTS.md 2.1, 2.4 | read the headers of cases.tsv and cases_f32.tsv; `python tools/check_fixtures.py` exits 0 |
| D7.2 | The MANIFEST sha256 of each fixture and generator file matches | AGENTS.md 2.3 | `python tools/check_fixtures.py` |
| D7.3 | No test tolerance is wider than the bound the spec states (k eps scale); the k of each row is at least 16 and a power of two | PLAN.md D10 | list the bounds in the fixture rows and in test files; compare with the spec |
| D7.4 | No test is `#[ignore]` without a reason string; no `#[allow]` of a lint and no new `expect` of a lint | AGENTS.md | `grep -rn '#\[ignore\|#\[allow\|expect(clippy' src tests` |
| D7.5 | Each spec function has a fixture or oracle test for f32 and f64 and a test for each error variant it can return | spec/*.yaml | map function names to the test files; list the gaps |
| D7.6 | A test of a function checks values, not only that the call returns Ok (no test whose only assert is `is_ok()`) | task D7 | `grep -rn 'is_ok()' tests` with a count of the asserts that remain |
| D7.7 | The mutants of the crate: the surviving mutants are listed with a reason; a survivor in a formula line is a finding | task text (mutants at the bar) | read the mutants record that the repository holds, no run |
| D7.8 | The gate (`tools/gate.sh`) exits 0 with `GATE GREEN` on the last line, in a run-local temporary folder | task text | `mkdir -p target/sverif-tmp target/sverif-cache && TMPDIR="$PWD/target/sverif-tmp" XDG_CACHE_HOME="$PWD/target/sverif-cache" bash tools/gate.sh` |

## Scope added since 2026-12-07

Written before any function body was read, from PLAN.md, spec/*.yaml, PROVENANCE.md and the public signatures
only. The base of the previous check is 051080c2151a (43 public function names); the head has 82. The 39 new
names are: `batch_kernel`, `rayleigh_ratio_batch`, `cqc_correlation_batch`, and the `_u` and `_propagate` forms
of `new`, `from_period`, `from_mass_stiffness`, `period`, `damped_omega` (all of `Sdof`), `free_response`,
`harmonic_response`, `resonance_peak`, `step_response`, `rectangular_pulse_response`, `ramp_step_response`,
`half_sine_pulse_response`, `triangular_pulse_response`, `rayleigh_ratio`, `rayleigh_coefficients`,
`zeta_from_decay`, `zeta_from_half_power` and `cqc_correlation`. The numbering goes on from each class.

| ID | Statement | Source | How it is checked |
|---|---|---|---|
| D1.12 | Each of the 39 new names above is public, exported from its module, and in its spec file `items` | spec/*.yaml, src/lib.rs | `git grep` of the names in spec and src |
| D1.13 | Every uncertainty form has a `_propagate` form (arrays: values, std_dev, optional correlation) and a `_u` form (`Measured` inputs); the three batch names have no uncertainty form | spec signatures | compare signatures with the spec text |
| D2.19 | `Sdof::new_u`, `new_propagate`, `from_period_*` and `from_mass_stiffness_*` give the constructor value and the first-order sigma of omega and zeta from the inputs, with gradient in the order of the plain arguments | spec signatures, GUM first-order rule in the spec | fresh points of the constructors against mpmath derivatives |
| D2.20 | `period_*`, `damped_omega_*`, `rayleigh_ratio_*`, `zeta_from_decay_*`, `zeta_from_half_power_*`, `cqc_correlation_*` give the value of the plain function and sigma = sqrt(sum (d out / d x_i * s_i)^2) for uncorrelated inputs, at f32 and f64 | spec, PLAN.md | fresh points (tests/sverif.rs d2_20_*) |
| D2.21 | Each lane of `rayleigh_ratio_batch` and `cqc_correlation_batch` equals the scalar function of the same inputs | spec/batch.yaml | lane-by-lane comparison |
| D2.22 | `free_response_*` give u, v, a with sigma of each; `step_response_*` give u, v; the pulse forms give the same pair as the plain pulse function | spec signatures | fresh points against mpmath expm and derivatives |
| D2.23 | `harmonic_response_*` give Rd, phase, Rv, Ra and transmissibility; `resonance_peak_*` give the peak ratio and its frequency ratio, with sigma | spec signatures | fresh points against the closed form |
| D2.24 | `rayleigh_coefficients_*` give a0 and a1 with sigma from four inputs (omega_i, omega_j, zeta_i, zeta_j) | spec signatures | fresh points against the closed form and the 2 by 2 solve |
| D3.21 | A negative, NaN or infinite standard deviation is refused with an error that names the input | spec errors | tests/sverif.rs d3_21_* |
| D3.22 | A value that the plain function refuses (NaN, infinity, negative, zero where positive is required) gives the error of the plain call, for each family | PLAN.md D3 | tests/sverif.rs d3_22_* |
| D3.23 | A batch call with a slice of the wrong length writes nothing and names the argument; a bad lane is NaN and the other lanes are computed | spec/batch.yaml | tests/sverif.rs d3_23_* |
| D3.24 | Largest finite and subnormal inputs give an error or a non-NaN result in each form | PLAN.md D3 | tests/sverif.rs d3_24_* |
| D3.25 | Near a regime change (zeta = 1; a seam of the response formulas) a form gives either the first-order sigma, or a wider sigma with a `near_limit` warning, or an unavailable output; never a smaller sigma and never a silent wrong value | spec range notes | fresh points on both sides of zeta = 1 |
| D3.26 | At zero standard deviation sigma is 0 and the value is the value of the plain function | spec | tests/sverif.rs d4_23_* |
| D4.22 | A gradient returned by a `_propagate` form equals a central difference of the plain function | first-order rule | tests/sverif.rs d4_22_* |
| D4.23 | Zero standard deviation gives bit equality with the plain function | spec | tests/sverif.rs d4_23_* |
| D4.24 | An identity correlation matrix gives the sigma of no matrix; a matrix that is not symmetric, has a diagonal other than 1 or an entry outside [-1, 1] is refused | spec errors | tests/sverif.rs d4_24_* |
| D4.25 | `period_*` sigma is 2 pi s_omega / omega^2 and does not depend on zeta | closed form | tests/sverif.rs d4_25_* |
| D4.26 | `batch_kernel` returns a non-empty name of the kernel; the scalar and the SIMD kernel give the same lanes | spec/batch.yaml | tests/sverif.rs d3_23_* (name); the SIMD comparison is SKIPPED unless the feature is on |
| D5.18 | The `_u` form and the `_propagate` form of one function give the same value and sigma (bits) | spec | tests/sverif.rs d5_18_* |
| D5.19 | The C, Wasm, Go and Python surfaces expose the 39 new names or the spec says that they do not | spec, capi header | compare the export lists with the 39 names |
| D6.8 | Each of the 39 new items has a doc comment with units, range, a compiling example, a citation line and the f32 rule | AGENTS.md citation rule, PLAN.md | `cargo doc`, `cargo test --doc`, read each doc |
| D6.9 | `_u` and `_propagate` docs state that the sigma is first order, which warning they give near a corner, and what an unavailable output is | spec | read the docs |
| D7.9 | Fresh points of the new families come from mpmath at 50 digits (derivatives by mpmath), are not fixture inputs, and are at most 400 rows in the file in total | task text | read tools/sverif/fresh_points.py and the first line of the TSV |
| D7.10 | Each new test runs in less than 5 seconds | task text | `cargo test --offline --test sverif` time |
