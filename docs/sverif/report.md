# SVERIF report: recheck 1 against docs/sverif/dod.md

Fresh oracle points: tests/sverif/generated/fresh_points.tsv (made by tools/sverif/fresh_points.py, mpmath).
Tests: tests/sverif.rs. R2-2 core evidence and validation below supersede historical counts.
No SVERIF test is ignored on this head. The historical F4 failure below was repaired before this task; see recheck 4 and the repair evidence at the end.

## Statements

Evidence key: T = test in tests/sverif.rs that passes; G = grep or read; S = SKIPPED.
Follow-up entries refer to the DYN-SVERIF-FIX-3 audit below; partial means the stated limits remain unproved.
Recheck entries below supersede the historical FIX-3 inventory where stated.
The final R2 C/Wasm section supersedes earlier D5 C/Wasm evidence; its explicit
omissions keep F2 open.

| Id | Result | Evidence |
|----|--------|----------|
| D1.1 | yes | G: the `pub use` lines of src/lib.rs hold the names; the tests import and call them |
| D1.2 | yes | G recheck: src/error.rs and src/system.rs have the four variants/public fields and non_exhaustive; src/float.rs seals Float for f32/f64 |
| D1.3 | yes | G recheck: check_specs.py reports 20 implemented specs, 41 items, all consistent; signature-name scan finds no missing public name |
| D1.4 | yes | G recheck: all nine spec-only names map via their module field to damping, spectrum, newmark, piecewise, modal or pulse |
| D1.5 | no | recheck 4: was partial, so not fully proved (F2); R2-2: independent_total_spectrum_values_f32/f64 now assert numerical values; remaining API-wide precision audit is recorded below. |
| D1.6 | yes | G recheck: src/lib.rs root exports include every PLAN release-0.1 function; extension items are public through their declared modules |
| D1.7 | yes | G: `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.8 | no | G recheck: extension specs and public functions exist, but PLAN Later still lists them; same scope drift as D6.5 (F2) |
| D1.9 | yes | G recheck: formulas.py free_s/piecewise_s correspond to expm; modes to eigh; piecewise/spectrum to lsim; transient ODEs to solve_ivp; PLAN route X describes these references |
| D1.10 | yes | G recheck: cargo tree --offline --locked -e normal,dev shows only libm 0.2.16; Cargo.toml and src/lib.rs confirm std default, no_std switch, licence and forbid(unsafe_code) |
| D1.11 | yes | G recheck: scanning production source before cfg(test) finds no Vec, Box, String or alloc:: tokens |
| D2.1 | no | recheck 4: was partial, so not fully proved (F2); T recheck: SVERIF constructor checks pass; tests/system.rs fixture replay covers both constructors and queries in f32/f64; requested ten fresh constructor points not supplied (F2) |
| D2.2 | no | recheck 4: was partial, so not fully proved (F2); T recheck: 14 fresh free-response rows pass both types and scipy parity; requested ten points per damping ratio, including zeta=1e4, not supplied (F2) |
| D2.3 | no | recheck 4: was partial, so not fully proved (F2); T recheck: six fresh harmonic rows pass both types; requested ten points not supplied (F2) |
| D2.4 | no | recheck 4: was partial, so not fully proved (F2); T recheck: five fresh resonance rows pass both types; requested ten points and independent maximum scan not supplied (F2) |
| D2.5 | no | recheck 4: was partial, so not fully proved (F2); T recheck: pulse superposition tests pass; fresh generator covers step only, not ten independent points per pulse (F2) |
| D2.6 | no | recheck 4: was partial, so not fully proved (F2); T recheck: d2_6_newmark_equals_its_recurrence passes; five fresh independent route-O records still absent (F2) |
| D2.7 | no | recheck 4: was partial, so not fully proved (F2); T recheck: d2_7_central_difference_start_value_and_recurrence passes; five fresh independent route-O records still absent (F2) |
| D2.8 | no | recheck 4: was partial, so not fully proved (F2); T recheck: closed-form linear-load tests pass; existing tests/piecewise.rs replays O/X fixtures, but fresh lsim records not supplied (F2) |
| D2.9 | yes | T: d2_9_piecewise_peak_is_the_maximum_of_exact_u (value only) |
| D2.10 | yes | R2-2: d3_16_independent_endpoint_spectra_f32/f64 replay five independently generated records, periods 0.02, 10 and dt, three damping ratios; O/X numerical assertions and prescribed bounds. |
| D2.11 | no | recheck 4: was partial, so not fully proved (F2); T recheck: four fresh rows for each Rayleigh helper pass both types; requested ten points per function not supplied (F2) |
| D2.12 | no | recheck 4: was partial, so not fully proved (F2); T recheck: four fresh rows per damping estimator pass both types; requested ten points per function not supplied (F2) |
| D2.13 | no | recheck 4: was partial, so not fully proved (F2); T recheck: 24 fresh-system residual/normalization checks pass; independent fresh scipy eigh comparison absent (F2) |
| D2.14 | yes | T: d2_14_modes_work_length (3 n n accepted, one less gives InvalidInput `work`) |
| D2.15 | no | recheck 4: was partial, so not fully proved (F2); T recheck: participation/completeness passes; requested ten fresh route-O points absent (F2) |
| D2.16 | no | recheck 4: was partial, so not fully proved (F2); T recheck: formula/property checks pass; requested ten fresh route-O points per function absent (F2) |
| D2.17 | no | recheck 4: was partial, so not fully proved (F2); R2-2: 198 new precision-specific core rows pass independent O/X replay with measured per-function bound ratios below; remaining fresh-count and bound gaps are enumerated below. |
| D2.18 | no | recheck 4: was partial, so not fully proved (F2); R2-2: independent_total_spectrum_values_f32/f64 replay 45 numerical rows each; remaining extension fresh-point gaps are explicit below. |
| D3.1 | no | recheck 4: was partial, so not fully proved (F2); T recheck: both SVERIF range-end tests pass; full 20-spec range matrix not supplied (F2) |
| D3.2 | yes | T recheck 2: d3_2_special_values_never_panic_or_give_nan and huge_finite_inputs_have_no_nan both pass without ignore; F3 closed |
| D3.3 | no | recheck 4: was partial, so not fully proved (F2); T recheck: both NaN tests pass for their named functions; this is not a complete public-API input matrix (F2) |
| D3.4 | yes | T: first_bad_argument_is_named |
| D3.5 | yes | T: central_difference_stability_boundary |
| D3.6 | yes | T: d3_6_modes_names_the_first_bad_column (column 0, 1, n-1; zero and negative pivot) |
| D3.7 | no | recheck 4: was partial, so not fully proved (F2); T recheck: 300 random systems converge; requested 1000-system/scipy count not supplied; no modes NotConverged witness (F2) |
| D3.8 | yes | T: d3_8_each_error_variant_is_reachable (InvalidInput, Unstable, NotPositiveDefinite from `modes`, NotConverged from `spectrum::yield_strength_for_ductility` with a zero record) |
| D3.9 | no | recheck 4: was partial, so not fully proved (F2); T recheck: critical-damping neighbour property passes; independent fresh O comparison at specified offsets remains absent (F2) |
| D3.10 | yes | T: time_zero_returns_initial_state_exactly |
| D3.11 | yes | T: zero_damping_resonance_is_an_error |
| D3.12 | no | recheck 4: was partial, so not fully proved (F2); R2-2: d3_12_d3_14_history_edges_and_cqc_both_types checks one-sample u/v/a and spare output for all three base time-history methods; extension matrix remains open. |
| D3.13 | no | recheck 4: was partial, so not fully proved (F2); R2-2: d3_12_d3_14_history_edges_and_cqc_both_types checks empty and short-output errors and unchanged buffers for all three base methods, both types; extensions remain open. |
| D3.14 | no | recheck 4: was partial, so not fully proved (F2); R2-2: d3_12_d3_14_history_edges_and_cqc_both_types adds equal-frequency CQC at 1e30 and 1e-30, both types. R3-4: d3_14_omega_square_overflow_both_types runs 40 omega-square overflow calls (F4 below); 19 give Ok with non-finite values, so D3.14 stays partial. |
| D3.15 | yes | R2-2: d3_15_independent_extreme_steps_f32/f64 replay 9 O/X histories per type at omega dt = 1e-8, 0.125, 1e8 and three near-critical zetas; measured method-bound ratios <= 0.25. Large k and serious accuracy limits disclosed below. |
| D3.16 | yes | R2-2: d3_16_independent_endpoint_spectra_f32/f64 replay 45 O/X rows per type at periods 0.02, 10 and dt; measured method-bound ratios <= 0.580. Large long-period factors disclosed below. |
| D3.17 | yes | T: d3_17_modes_n1_and_repeated_frequencies |
| D3.18 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities (sign rule in every mode) |
| D3.19 | yes | T: damping_helpers_reject_bad_inputs |
| D3.20 | yes | F1 closed: subnormal_omega_is_rejected (f64/f32); constructors_at_the_ends passes |
| D4.1 to D4.21 | no | recheck 4: was partial, so not fully proved (F2); Individual rows below distinguish proven properties from remaining F2 gaps |
| D4.1 | yes | T: d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped |
| D4.2 | yes | T: d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped |
| D4.3 | no | recheck 4: was partial, so not fully proved (F2); T recheck: harmonic limit and peak-location property passes; independent route-O scan remains absent (F2) |
| D4.4 | no | recheck 4: was partial, so not fully proved (F2); T recheck: step overshoot/limit property passes; independent fresh route-O comparison remains absent (F2) |
| D4.5 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities |
| D4.6 | yes | T: d4_6_mass_and_stiffness_scaling |
| D4.7 | yes | T: d2_15_d4_7_participation_and_completeness |
| D4.8 | yes | T: d4_8_damping_round_trips |
| D4.9 | no | recheck 4: was partial, so not fully proved (F2); T recheck: half-power property passes via crate calls; requested independent route-X scan remains absent (F2) |
| D4.10 | yes | T: d2_16_d4_10_d4_11_srss_cqc_correlation |
| D4.11 | no | G/T recheck: order/scaling tests pass, but independent sign flips change CQC cross terms in the specified quadratic form; the literal DoD sign-invariance claim is false (F2, owner clarification needed) |
| D4.12 | yes | T: d4_12_linearity_of_the_time_history_functions (newmark, piecewise_exact, central_difference: scale and superposition) |
| D4.13 | yes | T: d4_13_methods_agree_and_newmark_is_second_order (error ratio 3.5 to 4.5; the gap of newmark and piecewise_exact falls; "central difference = newmark with beta = 0" not checked, newmark rejects beta = 0) |
| D4.14 | yes | T: d4_14_newmark_average_acceleration_is_stable_and_central_difference_is_not (central difference gives Unstable) |
| D4.15 | no | recheck 4: was partial, so not fully proved (F2); T recheck: tests/spectrum.rs::short_period_psa_near_peak_ground_acceleration passes; harmonic-record comparison absent (F2); SD tends to zero as stiffness grows |
| D4.16 | no | recheck 4: was partial, so not fully proved (F2); T recheck: negated-record/peak tests in spectrum.rs and piecewise.rs pass; independent post-pulse/free-state comparison absent (F2) |
| D4.17 | no | recheck 4: was partial, so not fully proved (F2); T recheck: tests/energy.rs::replay_all_rows and balance_error_shrinks_about_four_times_when_dt_halves pass; balance converges with dt, not exact at each time (F2) |
| D4.18 | no | recheck 4: was partial, so not fully proved (F2); T recheck: tests/ductility.rs::oracle_rows_f64_and_f32 replays O values and inverse-demand checks; full strength-monotonicity property absent (F2) |
| D4.19 | yes | T recheck: tests/elastoplastic.rs::elastic_limits_match_linear_newmark and reversed_cycles_dissipate_and_obey_equilibrium pass |
| D4.20 | yes | T recheck: tests/newmark_mdof.rs::scalar_equivalence, rayleigh_modal_history and tests/damping_matrix.rs::oracle_rows_and_properties pass |
| D4.21 | no | recheck 4: was partial, so not fully proved (F2); T recheck: tests/spectrum_total.rs::undamped_total_acceleration_matches_pseudo_acceleration and tests/pulse_shapes.rs::properties pass; full half-sine superposition remains unproved (F2) |
| D5.1 | yes | follow-up: C header contains numeric twins and both count helpers; binding inventory below |
| D5.2 | no | recheck 4: was partial, so not fully proved (F2); T recheck: C smoke checks names for kinds 0-7 and encoded null-pointer; replay still covers actual errors only 1-3, not public-call reachability of all codes (F2) |
| D5.3 | yes | R3-2 recheck: capi/tests/replay.rs::extension_boundary_f64/_f32 replay public NotConverged inputs (zero record, sweeps 0; unreachable ductility, sweeps 199) and compare status 4 and the whole detail struct with the Rust error |
| D5.4 | no | recheck 4: was partial, so not fully proved (F2); T recheck: C smoke/thread tests check null pointers; panic capture visible at boundary but no forced-panic replay (F2) |
| D5.5 | no | recheck 4: was partial, so not fully proved (F2); R3-2 recheck: capi/tests/replay.rs::extension_boundary_f64/_f32 compare the 16 extension C exports with core bits; five short rows/type still skipped (F2) |
| D5.6 | no | recheck 4: was partial, so not fully proved (F2); follow-up: 38 operations exposed for both types; generic call replayed, only three convenience members replayed |
| D5.7 | no | recheck 4: was partial, so not fully proved (F2); follow-up: STATUS matches required constants; only OK and native kinds 1–3 replayed |
| D5.8 | no | recheck 4: was partial, so not fully proved (F2); Recheck 3 (was S): wasm/tests/replay.mjs replays at least five fresh O rows of tests/sverif/generated/fresh_points.tsv for free_response, harmonic_response and resonance_peak in f64 and f32 (bound 64 eps scale + min normal); the other Wasm functions have no fresh points (F2) |
| D5.9 | yes | follow-up: pure Go API/replay adapters cover f32/f64 operations; helpers are counts |
| D5.10 | yes | follow-up: go/errors.go and go/dynamics_test.go::TestErrors cover four typed errors and errors.Is; NotConverged is synthetic there |
| D5.11 | no | recheck 4: was partial, so not fully proved (F2); R3-2 recheck: go/cgo TestExtensionFixtureAgreement replays spectrum_total in f32 and f64; TestExtensionIndependentPointsAndNotConverged adds fresh FRF and step points; ten fresh points per function still absent (F2) |
| D5.12 | yes | R3-2 recheck: go/cgo/extensions.go exposes the 17 extension operations; TestExtensionFixtureAgreement calls the 16 numerical functions in both types and compares every Go value with the native (cgo) value and typed error; TestExtensionWorkspaceParity covers the MDOF work helper. The Go port is not bit-identical everywhere: 1710/1732 f64 and 1730/1732 f32 rows have equal bits, the rest agree within the row bound |
| D5.13 | yes | follow-up: 38 Python numerical operations have public twins; seven native exception classes exported |
| D5.14 | no | recheck 4: was partial, so not fully proved (F2); R3-2 recheck: __init__.pyi declares all 38 functions and python/tests/test_replay.py::test_declaration_inventory checks them; precision still uses the _f32 suffix, not a precision keyword (owner choice) |
| D5.15 | no | recheck 4: was partial, so not fully proved (F2); follow-up: 38 public Python twins replay native bits; fresh independent points not supplied |
| D5.16 | yes | follow-up: six surfaces present, including Perl; absent surfaces not counted as findings |
| D5.17 | no | follow-up: names/order differ across public surfaces; adapter examples and preserved layouts below |
| D6.1 | no | follow-up: heading checker passes; per-item units/ranges/citations/f32 gaps inventoried below |
| D6.2 | no | follow-up: all 43 public functions/methods lack the specified calculation-policy sentence |
| D6.3 | no | follow-up: 42 function examples plus two crate examples pass; newmark_mdof_work_len has prose only; other items lack examples |
| D6.4 | yes | G recheck: all spec citation blocks retain read:none with missing or reference-value-only locators; no fabricated page/equation locator found |
| D6.5 | no | follow-up: existing scope drift: extension APIs and bindings remain in Later or omitted from scope summaries |
| D6.6 | no | recheck 4: was partial, so not fully proved (F2); follow-up: all four error conditions documented; NotPositiveDefinite omits effective-stiffness failures |
| D6.7 | yes | follow-up: src/lib.rs:21 states consistent units, radians and omega in radians per time |
| D7.1 | yes | G recheck: base fixture headers name oracle generator/mpmath; formulas.py imports only mpmath, mirror.py only numpy; MANIFEST matches, no crate-produced fixture route |
| D7.2 | yes | follow-up: python3 -I tools/check_fixtures.py: six files match MANIFEST |
| D7.3 | no | recheck 4: was partial, so not fully proved (F2); R2-2: new core rows use per-value powers-of-two k >=16 derived from numpy mirror by the existing 4x rule; other test/spec tolerance gaps remain explicit below. |
| D7.4 | yes | the only `#[ignore]` of tests/sverif.rs has a reason string; no `#[allow]` was added |
| D7.5 | no | recheck 4: was partial, so not fully proved (F2); R3-4: per-error outcome of each omega-square overflow call is listed in the R3-4 section. R2-2: core function/type/error evidence map and remaining per-error/precision gaps below; total-spectrum InvalidInput names and buffer preservation now tested in both types. |
| D7.6 | no | recheck 4: was partial, so not fully proved (F2); R2-2: total spectra now have independent numerical assertions in both Rust types; existing presence-only test and Go f32 count-only replay remain identified gaps. |
| D7.7 | no | recheck 4: was partial, so not fully proved (F2); R3-4: the 25 spectrum survivors are mapped to named tests or explicit gaps in the R3-4 section. R2-2: committed mutant records reviewed without reading logs or running mutants; unresolved spectrum 25 and incomplete broad sweeps remain explicit below. |
| D7.8 | yes | follow-up: unchanged tools/gate.sh exited 0; final line GATE GREEN; run-local temp/cache paths below |

## Findings

- F1, CLOSED (was grade C), D3.20: `subnormal_omega_is_rejected` passes for f64 and f32; `constructors_at_the_ends` passes. `Sdof::new` now returns `InvalidInput` naming `omega` for subnormal omega. The regression was already enabled by the fix row.
- F2, OPEN, grade B: all remaining S, partial and no entries other than D3.2 in the table. FIX-2 added useful property checks; FIX-3 inventoried binding/doc gaps. Neither supplies the complete independent fresh-point, binding/error, documentation or mutation evidence of the DoD. Recheck commands and the surviving limits are below. Follow-ups R2-2 through R2-6 divide this work. Recheck 2: still open, grade B; see the section SVERIF recheck 2. Recheck 3: still open, grade B. The R3 rows moved D2.2-D2.4, D2.11, D2.12, D4.3, D4.4, D4.9, D5.3, D5.12 and D6.6 to yes or added evidence, and D5.8 from S to partial, but the partial and no rows of the table remain; see the section SVERIF recheck 3.
- F3, CLOSED (was grade C), D3.2: recheck 2 ran `cargo test --offline --test sverif`: 52 passed, 0 failed, 0 ignored. `huge_finite_inputs_have_no_nan` has no `#[ignore]` and passes, so the huge-input NaN is gone (fix row DYN-SVERIF-FIX-R2-1-HARMONIC-MODAL).
- F4, OPEN, grade C, D3.14 (R3-4): when `omega * omega` overflows (f32 omega 1e20 and 3e38; f64 omega 1e160 and 1e300), `newmark`, `central_difference` with a stable small `dt`, `piecewise_exact`, `piecewise_peak` and `response_spectrum` return `Ok` with values that are not finite, in both types. Their docs state no such limit and no error. `tests/sverif.rs::d3_14_omega_square_overflow_both_types` pins these 19 outcomes (list `F4_NONFINITE`); `d3_14_omega_square_overflow_strict` states the DoD and is ignored until a source row adds an error or a finite result. This row may change tests only, so no source was changed. Recheck 3: still open, grade C. `cargo test --offline --test sverif -- --include-ignored` gives 56 passed and 1 failed: `d3_14_omega_square_overflow_strict` panics with the same 19 non-finite `Ok` results (f32 omega 1e20 and 3e38, f64 omega 1e160 and 1e300). No fix row changed the source, so the test keeps its `#[ignore]`.
  - 2026-12-25: F4 closed; `newmark`, `central_difference`, `piecewise_exact`, `piecewise_peak` and `response_spectrum` (in Rust, Go and Ada) now return `InvalidInput` naming `omega` when `omega * omega` overflows, and `tests/sverif.rs::d3_14_omega_square_overflow_strict` (without `#[ignore]`) and `d3_14_omega_square_overflow_both_types` pass.

## Tools that were missing

- `cargo public-api`: SKIPPED, not used. `cargo llvm-cov`: SKIPPED (coverage is not correctness evidence).
- Route X: retried successfully with installed scipy/numpy via `--upstream-src .`; libraries called for values only, source not read. Committed upstream column remains `-`; scratch results are checked against the identical committed oracle digits.
- Gate: not run in the original SVERIF-2 session; see FIX-3 validation below.

Original SVERIF-2 grade: C (2026-12-06, base 31b09ca).

## DYN-SVERIF-FIX-3 audit

This follow-up (2026-12-06) audits the binding replay tests present on the base and the public-item
rustdoc. It records gaps without changing numerical code, fixtures or API contracts.
`python3 -I tools/lint/check_fn_docs.py` prints `public function docs: OK` (exit 0).
That checker requires Usage, Examples, See also, and Errors headings on unrestricted
public functions under `src/`; it does not check units, ranges, citations, f32 policy,
public types, fields, constants or enum variants.

### Binding replay inventory (D5, binding part of D7.5)

Present: C ABI (`capi/`), WebAssembly with JavaScript/TypeScript (`wasm/`),
pure Go (`go/`), cgo (`go/cgo/`), Python ctypes (`python/`), and Perl FFI (`perl/`).
No absent binding is treated as a finding (D5.16). The names below are core names:
C adds `rm_dynamics_` and `_f32`; Go uses the exported names in its test adapters,
cgo adds `F32`; Python and Perl add `_f32`; JavaScript uses the camelCase members
of `wasm/js/dynamics.d.ts` and exposes both `f64` and `f32` objects.

Coverage means an actual call whose result or expected error is compared. Merely
listing a name, declaring a match arm for an error, or reading a fixture is not
coverage. R = replayed for both types; N = exported but not replayed; A = absent
from that surface; H = helper exercised without a standalone oracle fixture;
I = called indirectly as replay setup, without its own replay case.
W/P/L = Wasm generic `call` / Python public wrapper / Perl public wrapper.

| Function | C replay | W/P/L replay | Pure Go replay | cgo replay |
|---|---|---|---|---|
| `free_response` | R | R/R/R | R | R |
| `central_difference` | R | R/R/R | R | R |
| `rayleigh_coefficients` | R | R/R/R | R | R |
| `rayleigh_ratio` | R | R/R/R | R | R |
| `zeta_from_decay` | R | R/R/R | R | R |
| `zeta_from_half_power` | R | R/R/R | R | R |
| `rayleigh_damping_matrix` | N | R/R/R | R | A |
| `modal_damping_matrix` | N | R/R/R | R | A |
| `modal_damping_ratios` | N | R/R/R | R | A |
| `harmonic_response` | R | R/R/R | R | R |
| `resonance_peak` | R | R/R/R | R | R |
| `modes_work_len` | N | H/H/H | H | H |
| `modes` | R | R/R/R | R | R |
| `newmark` | R | R/R/R | R | R |
| `newmark_bilinear` | N | R/R/R | R | A |
| `newmark_mdof_work_len` | N | H/H/H | H | A |
| `newmark_mdof` | N | R/R/R | R | A |
| `piecewise_exact` | R | R/R/R | R | R |
| `piecewise_peak` | R | R/R/R | R | R |
| `energy_history` | N | R/R/R | R | A |
| `input_energy_spectrum` | N | R/R/R | R | A |
| `participation` | R | R/R/R | R | R |
| `srss` | R | R/R/R | R | R |
| `cqc_correlation` | R | R/R/R | R | R |
| `cqc` | R | R/R/R | R | R |
| `modal_time_history` | N | R/R/R | R | A |
| `modal_force_frf` | N | R/R/R | R | A |
| `modal_ground_frf` | N | R/R/R | R | A |
| `step_response` | R | R/R/R | R | R |
| `rectangular_pulse_response` | R | R/R/R | R | R |
| `ramp_step_response` | R | R/R/R | R | R |
| `half_sine_pulse_response` | N | R/R/R | R | A |
| `triangular_pulse_response` | N | R/R/R | R | A |
| `response_spectrum` | R | R/R/R | R | R |
| `response_spectrum_total` | N | R/R/R | f64 only | A |
| `ductility_demand` | N | R/R/R | R | A |
| `yield_strength_for_ductility` | N | R/R/R | R | A |
| `constant_ductility_spectrum` | N | R/R/R | R | A |
| `Sdof::new` / `sdof_new` / `NewSdof` | N | A/A/A | I | N |
| `Sdof::from_period` / `sdof_from_period` | R | A/A/A | R | R |
| `Sdof::from_mass_stiffness` / `sdof_from_mass_stiffness` | R | A/A/A | R | R |
| `Sdof::period` / `sdof_period` | R | A/A/A | R | N |
| `Sdof::damped_omega` / `sdof_damped_omega` | R | A/A/A | R | N |

Evidence and limits:

- C: `capi/tests/replay.rs::{replay_scalar_rows,replay_slices_and_account_for_all_named_rows}`
  reads only `cases.tsv` and `cases_f32.tsv`. Its 23 table entries include two
  constructor methods and two Newmark methods. `mks` also calls period and damped
  omega. Slice replay skips five `short_*` rows per precision; C accepts raw pointers
  with implied output lengths, so these Rust slice-length cases cannot be passed
  unchanged. Successful outputs are compared bitwise to core calls, not independently
  to the oracle columns; core oracle tests supply that separate check.
- Wasm: `wasm/tests/replay.mjs` calls all 38 `FUNCTION_NAMES` in both precisions,
  checks END/count, native bits, full code and field, and checks the module has no
  imports. Of the 38 named convenience members, only `freeResponse`, `srss`, and
  `resonancePeak` are also called here. The other 35 convenience members are **not
  replayed as members**, even though their generic `call` operations are replayed.
  `load` is exercised; version/status-name metadata and malformed calls have no
  dedicated assertion in this replay. Raw Wasm protocol exports are exercised by
  the loader/call path; that is not individual invalid-input coverage for each export.
- Python: `python/tests/test_replay.py::{test_fixture_rows_replay,test_every_function_covered}`
  adapts every stream operation to both public twins, including `Sdof`,
  `MdofMatrices`, and `ModalBasis` construction. These are data containers, not
  equivalents of the three validating Rust constructors. No validating constructor
  or system query is exported. Version and library-load failures are not replayed.
- Perl: `perl/t/10-replay.t` with `perl/t/lib/Replay.pm` adapts all 38 operations
  to both public twins; it compares full status, bits and field and requires an
  END count and every function/type pair. Systems/bases/matrices are hashes.
  There are no validating constructor/query wrappers in its public function table.
  `Error::throw` and `Error::from_detail` have no dedicated replay cases.
- W/P/L share the native result stream from `wasm/examples/fixture_results.rs`.
  It uses both base fixtures and all nine `tests/data/` fixture pairs. It explicitly
  skips 156 rows: all `sdof` rows, `short_*` rows, incompatible modal basis shapes,
  and MDOF counts/shapes/buffer extents the protocol cannot express. It adds four
  helper calls at `n=3`. This is transport parity with native execution, not five
  fresh independent oracle points per function (D5.8/D5.15 remain unproved).
- Pure Go: `go/replay_test.go` is the common replay engine, called by
  `system_part2_test.go`, `harmonic_test.go`, `pulse_test.go`, `newmark_test.go`,
  `piecewise_test.go`, `damping_test.go`, `modes_test.go`, `modal_test.go`, and
  `spectrum_test.go`. Extension replays read `tests/data/` directly and compare
  oracle values/errors. `systemValues` returns both query values in constructor
  replays; `NewSdof` is setup. `ModesWorkLen` sizes replay work; explicit helper
  tests cover both work-length helpers. `TestSpectrumTotalFixtureAndUndampedAcceleration`
  evaluates only f64; it merely counts the f32 fixture row. **No f32
  `ResponseSpectrumTotal` value replay is proved.** Fresh Rust/Go cross-checks
  for every function are not supplied (D5.11).
- cgo: `go/cgo/dynamicscgo_test.go::TestFixtureAgreement` covers 22 map entries,
  both precisions, base fixtures, typed error equality and oracle bounds. It checks
  `ModesWorkLen(3)`. Constructor replay's query values come from pure Go methods,
  not `SdofPeriod`/`SdofDampedOmega` C wrappers. Those queries and `NewSdof`
  twins are tested separately by `TestConcurrentCalls`, not fixture replay.
  The 17 extension operations missing from cgo (16 numerical functions and the MDOF work helper) are API parity gaps (D5.12),
  not untested exports. No five fresh points per function are established.

C utilities `rm_dynamics_error_kind`, `rm_dynamics_error_kind_name`, and
`rm_dynamics_version` are not called by `capi/tests/replay.rs`. Neither work-length
C export is called there (the test calls the **core** work-length helper).
They may have separate unit/smoke tests; N in this audit does not mean no test anywhere.

### Error variants and transport codes

| Variant/code | C replay | Wasm replay | Pure Go replay | cgo replay | Python replay | Perl replay |
|---|---|---|---|---|---|---|
| `InvalidInput` (1) | covered | covered | covered | covered | `InvalidInputError` covered | `invalid_input` covered |
| `Unstable` (2) | covered | covered | covered | covered | `UnstableError` covered | `unstable` covered |
| `NotPositiveDefinite` (3) | covered | covered | covered | covered | `NotPositiveDefiniteError` covered | `not_positive_definite` covered |
| `NotConverged` (4) | not covered | not covered | not covered | not covered | `NotConvergedError` not covered | `not_converged` not covered |
| `NullPointer` (5) | not covered | not covered | absent | not covered | `NullPointerError` not covered | `null_pointer` not covered |
| `Panic` (6) | not covered | not covered | absent | not covered | `PanicError` not covered | `panic` not covered |
| `UnknownError` (7) | not covered | not covered | absent | not covered | `UnknownError` not covered | `unknown_error` not covered |
| `BadCall` (100) | absent | not covered | absent | absent | absent | absent |

OK (0) is covered on every route. The two base fixture files each contain 58
InvalidInput, one Unstable, one NotPositiveDefinite, and **zero NotConverged** rows.
None of the extension fixture files contains NotConverged. A match arm or declared
exception class therefore does not prove status 4. `modes` and the two strength-search
functions (`yield_strength_for_ductility`, `constant_ductility_spectrum`) lack that
error in replay. Pure Go's `TestErrors` synthetically checks all four typed errors
and `errors.Is`; `TestDuctilityErrorsAndBuffers` reaches NotConverged separately.
Those are additional tests, not coverage by a replay row. C replay compares the
whole detail against `fault_of` (shared mapping); W/P/L compare only full code and
field, so reason text, pivot/sweep payload and all presence bits are not independently
validated by those replay consumers. D5.3, D5.4 and D5.7 cannot be marked fully proved.

### Surface agreement (D5.1, D5.2, D5.6, D5.9, D5.13, D5.14, D5.17)

The C header declares every numeric operation above in f64 and f32 and both
untyped work helpers. The header and JavaScript STATUS agree on codes 0 through 7;
JavaScript additionally declares BAD_CALL 100. Python defines seven native exception
classes; its public precision convention is a `_f32` suffix, **not a `precision`
parameter** as D5.14 suggests. Python stub coverage is recorded below.
Go pure exports the operations using `Float`, with count-only helpers nongeneric.
Python and Perl export the same 38-operation set, with both twins.

Argument spelling/order intentionally differs by surface. Examples:

| Operation | Rust / Python / Perl | C | JavaScript wire/member | Go / cgo |
|---|---|---|---|---|
| `newmark` | `sys,gamma,beta,dt,p,init,out` | adds `n` after `p`, detail last | `omega,zeta,gamma,beta,dt,u0,v0,p` | same semantic order as Rust |
| `modes` | `k,m,n,omega2,phi,work` | same, detail last | `n,k,m` with managed buffers | same semantic order as Rust |
| `cqc` | `r,omega,zeta` | `r,r_len,omega,omega_len,zeta,out,detail` | `zeta,count,r,omega` | same semantic order as Rust |
| `newmark_mdof` | matrices bundle, `n,dt,p,init,work,out` | unbundled `m,c,k,n,dt,p,p_len,u0,v0,work,out,detail` | `n,dt,m,c,k,u0,v0,p` | pure Go bundles matrices; cgo absent |
| `modal_time_history` | basis bundle, `zeta,ag,dt,dof,work,out` | unbundles basis and adds sample count/detail | `zeta,dt,n,dof,omega2,phi,gamma,ag` | pure Go bundles basis; cgo absent |

Thus literal name/order identity in D5.17 is false; adapters account for these
surface conventions. Histories retain `[u,v,a]`, bilinear histories `[u,v,a,fs]`,
energy histories `[E_K,E_D,E_S,E_I]`; MDOF rows contain component blocks `[u,v,a]`.
No API change is proposed here.

### Public-item documentation gaps (D6)

Read scope: every attached public-item rustdoc in `src/*.rs`, including all 43
public functions/methods, `Sdof`, `ModalBasis`, `MdofMatrices`, `Error` with its
variants/fields, `Float` with its associated items, and `VERSION`. Module/spec
references provide context; they are not counted as an attached per-item citation.
The following is a documentation inventory, not permission to change the formulas
or adopt a rounding rule absent from the repository plan.

**Citation and f32 policy:** all 43 functions named in the binding inventory
(the 38 operations and five Sdof methods) lack an attached source/locator/read
citation and the per-function sentence required by D6.2 distinguishing f64
coefficient evaluation with one rounding from algorithms in the caller's type.
`Sdof::from_period` warns about f32 overflow; `srss` and `cqc` mention scaling
in f32. Those useful warnings do not state D6.2's calculation policy. The other
40 functions do not even mention f32 in their attached docs. The source comments
refer to specs, which truthfully record unread sources; no citation locator was
invented or external source read for this audit.

**Units and ranges:** table entries describe missing or incomplete explicit
per-item information; a dash means no additional unit/range gap identified from
the attached docs, not a numerical guarantee at every finite input.

| Public functions | Missing/incomplete units | Missing/incomplete range |
|---|---|---|
| `Sdof::new`, `from_period`, `from_mass_stiffness`, `period`, `damped_omega` | — | — (queries inherit the system invariant) |
| `free_response` | output velocity/acceleration units not explicitly listed (input length/time supplied) | — |
| `harmonic_response`, `resonance_peak` | — (dimensionless factors/ratios, phase radians) | — |
| `step_response`, `rectangular_pulse_response`, `ramp_step_response`, `half_sine_pulse_response`, `triangular_pulse_response` | normalized velocity unit inverse time not explicitly named; static-deflection normalization and input time units are given | — |
| `newmark`, `central_difference`, `piecewise_exact` | output and initial-state length, length/time, length/time² not explicitly enumerated | — |
| `piecewise_peak` | returned displacement unit not explicitly named | — |
| `response_spectrum` | — (SD, PSV, PSA units explicitly given) | — |
| `response_spectrum_total` | — (SV, SA explicitly given) | numeric domains of `dt`, `zeta`, periods called only "invalid" in Errors; no explicit positive/nonnegative/finite limits |
| `rayleigh_coefficients` | output `a0` inverse time and `a1` time not stated here (stated on `rayleigh_ratio`) | — |
| `rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power` | returned damping ratio not explicitly called dimensionless | — |
| `rayleigh_damping_matrix` | `a0`, `a1`, M, K, C physical units absent | positive/order-overflow limits for `n` not stated; Errors says "Invalid n" |
| `modal_damping_matrix` | matrix and mass-normalized mode units, `omega2` time⁻², dimensionless `zeta` absent | positive/order-overflow limits for `n` not stated |
| `modal_damping_ratios` | C, mode-shape, `omega2` units and dimensionless output absent | positive/order-overflow limits for `n` not stated |
| `modes_work_len` | — (scalar work length and order described) | — (n >= 1 and usize fit described) |
| `modes` | mass-normalized `phi` units not stated | — |
| `participation` | `gamma` inverse mode-shape units, effective mass unit and dimensionless `iota` not stated | — |
| `srss` | — (one quantity in one unit, square-root formula) | — |
| `cqc_correlation` | returned coefficient not explicitly called dimensionless | — |
| `cqc` | result's same unit as modal responses not explicitly stated | — |
| `modal_time_history` | ag acceleration and output displacement units not explicitly specified | — (limits appear in Errors) |
| `modal_force_frf` | forcing-frequency radians/time, modal/input force and complex displacement units absent | — (limits appear in Errors) |
| `modal_ground_frf` | forcing-frequency and output displacement per acceleration units absent | inherited by link to `modal_force_frf`, not stated locally |
| `newmark_bilinear` | output `u,v,a,fs` units not explicitly listed (`fs` force per mass) | — |
| `newmark_mdof_work_len` | — (example explicitly says elements) | intended `n` domain not stated (saturation is stated) |
| `newmark_mdof` | mass, damping, stiffness, load, time, initial state and output physical units absent | checks named without finite-positive `dt`, positive `n`, required buffer formulas or symmetry/domain limits |
| `energy_history` | energy per mass is stated; explicit length²/time² unit absent | — |
| `input_energy_spectrum` | energy per mass stated; equivalent velocity length/time not explicit | — |
| `ductility_demand` | return not explicitly called dimensionless; `ag` acceleration and time-unit relation absent | — (hardening and checks supplied) |
| `yield_strength_for_ductility` | force per mass stated; ag acceleration and time-unit relation absent | hardening, step and record restrictions inherited by link rather than restated |
| `constant_ductility_spectrum` | units of `[fy,fy/omega²,f0/fy]` not named (force/mass, length, dimensionless); ag/time units absent | "invalid mu or hardening" has no numeric bounds here |

The crate-level unit-neutral statement is present: `src/lib.rs:21` names one
consistent unit system, radians and omega in radians per time (D6.7 yes). README's
function index supplies several units missing from individual rustdocs; the table
above deliberately distinguishes that from D6.1's per-item demand.

Other public items, all outside `check_fn_docs.py`'s function-heading check:

- `Sdof`, `Sdof::omega`, `Sdof::zeta`: frequency units and finite-positive /
  finite-nonnegative domains are documented (zeta is a damping ratio). Attached
  citation, f32 calculation policy and item-local examples are absent.
- `ModalBasis`, fields `omega2`, `phi`, `n`, `gamma`: layouts/counts are documented,
  but squared-frequency and mass-normalized shape/participation units are absent.
  `omega2 > 0` is stated, finiteness is not; `n > 0`, finite phi/gamma domains
  are not stated on these fields. No attached citation, f32 policy or local examples.
- `MdofMatrices`, fields `m`, `c`, `k`: matrix names and row-major symmetry are
  documented and m is positive definite. Physical units, per-field finite/shape
  requirements, citation, f32 policy and local examples are absent.
- `Error` and `InvalidInput`, `Unstable`, `NotPositiveDefinite`, `NotConverged`:
  every variant has a raising condition (D6.6 yes). `NotPositiveDefinite` describes
  only the mass matrix of a generalized eigenproblem, omitting MDOF effective
  stiffness failures. `Unstable::limit` lacks an explicit time unit;
  `NotPositiveDefinite::column` is explicitly zero-based; `NotConverged::sweeps`
  is a count. `InvalidInput::{name,reason}` are text, so physical units/f32
  arithmetic are inapplicable. Attached citations, applicable f32 policy and
  per-item examples are absent for the enum, variants and all five fields.
- `Float`: the f32/f64/sealed domain is stated; per-item citation/example absent.
  Constants `ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `TAU`, `NAN`, `INFINITY`, `EPSILON`,
  `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS` each have a short meaning/value doc.
  `TAU` explicitly uses radians and `MANTISSA_DIGITS` states 24/53; type-dependent
  f32 values/rounding policy and examples are not individually documented.
- `Float::{from_f64,from_u32,to_f64,abs,min,max,sqrt,ln,atan2,hypot,exp,sin,cos,is_nan,is_finite}`:
  each has a meaning doc; no attached citation or example. Conversion docs state
  nearest/exact values but no explicit f32 tie/overflow rule. `sqrt`, `ln`,
  `exp` lack explicit mathematical input domains and nonfinite-result behavior;
  `sin`/`cos` omit radians; `atan2` gives `[-pi,pi]` without naming radians or
  zero/nonfinite input behavior; `hypot` omits nonfinite input behavior.
  `abs`, `min`, `max`, `hypot` preserve input units but do not say so; `ln`/`exp`
  do not require dimensionless arguments. Unit/range requirements for bit
  predicates are inapplicable. The module-level libm/caller-type description
  is not a per-method f32 policy.
- `VERSION`: documents its Cargo.toml origin only; no example or value-format
  range. Physical units, numerical citation and f32 arithmetic are inapplicable.

42 of 43 public functions have executable examples; `newmark_mdof_work_len` has
Usage/Examples/See also headings but no Rust code block in Examples. The gate's
44 core doctests are those 42 function examples plus two crate-level examples.
Types, fields, enum variants, Float associated items and VERSION have no attached
item-local example, so D6.3's **each item** claim remains incomplete.

All 20 spec citation blocks were read: method-source locators are `missing` and
`read: none`; oracle locators describe reference values only. No fabricated page,
section or equation locator was found there (D6.4). This does not claim the cited
books/papers were read or validate them externally.

Scope drift (D6.5): the crate summary and README describe linear systems and the
original elastic API. PLAN.md's "Later" still includes MDOF time stepping, modal
history, bilinear/nonlinear SDOF, inelastic/total spectra, energy and bindings,
although these now have public code/specs or binding directories on the base.
README also excludes total-acceleration spectra despite
`spectrum::response_spectrum_total`. This is an existing doc finding; the audit
does not amend the plan.

Binding documentation limits: Python's generated function docstring says only
"Call NAME in f32/f64 precision; buffers are flat", so all 38 functions and their
f32 twins lack units, domains, citations and the D6.2 calculation rule in those
docstrings. Its seven native error class docs name the failure only.
JavaScript's member table and TypeScript signatures describe shape, not per-member
units/domains/citations/f32 calculation policy; that applies to all 38 named
members above. Perl's function table likewise names signatures and result fields;
these tables alone do not meet D6.1. The Rust-item inventory is the per-item D6
audit; no claim is made that binding guide prose repairs those local omissions.

Python `.pyi` gap (D5.14): only 17 of the 38 base names have declarations.
Missing declarations (and their f32 twins) are `free_response`,
`central_difference`, `rayleigh_coefficients`, `rayleigh_ratio`, `zeta_from_decay`,
`zeta_from_half_power`, `rayleigh_damping_matrix`, `modal_damping_matrix`,
`modal_damping_ratios`, `harmonic_response`, `resonance_peak`, `modes_work_len`,
`modes`, `newmark`, `newmark_bilinear`, `newmark_mdof_work_len`, `newmark_mdof`,
`piecewise_exact`, `piecewise_peak`, `energy_history`, `input_energy_spectrum`.
For the 17 declared base functions, parameter names/order match the factory table;
their f32 aliases are present. This is a static comparison, not a type-checker run.

### Validation and remaining D7 limits

The gate is unchanged. Its first invocation passed fixture/spec checks, function
doc headings, formatting, clippy, Rust tests in both modes, 44 core doctests,
rustdoc with warnings denied, embedded builds and 707 C smoke checks, then stopped
at staticcheck because its default cache was read-only. The rerun uses:

```sh
mkdir -p target/sverif-tmp target/sverif-cache
TMPDIR="$PWD/target/sverif-tmp" \
XDG_CACHE_HOME="$PWD/target/sverif-cache" \
GOLANGCI_LINT_CACHE="$PWD/target/sverif-cache/golangci-lint" \
nice -n 10 tools/gate.sh
```

No fixture, numerical implementation, task plan, dependency, lint exception or
binding test was changed. Existing replay tests are the evidence for this read-only
coverage audit; the report does not claim that documenting a gap fixes that gap.

D7.3's global spec-bound comparison and D7.5's complete core per-error matrix
remain outside the binding replay audit. D7.7: committed records
`docs/mutants/1-modes-free.md` and `3-damping-modal.md` justify four equivalent
survivors each (the same four comparisons); their broader sweeps were incomplete.
`2-spectrum.md` still reports 25 previously uncaught, verification pending and
zero identified equivalents: these formula-survivor results remain unresolved.
`capi-1-newmark-mdof.md` records zero missed on rerun and a known `copy_text`
loop timeout. No mutation tool or mutation output log was read or run here.

Additional public binding helpers (coverage refers to the replay files above):

| Public helper | Replay coverage |
|---|---|
| Wasm `rm_dynamics_wasm_args`, `rm_dynamics_wasm_call`, `rm_dynamics_wasm_call_f32`, `rm_dynamics_wasm_result_ptr`, `rm_dynamics_wasm_result_len`, `rm_dynamics_wasm_error_ptr` | called through generic replay; error pointer used on kinds 1–3; not independently boundary-tested there |
| Wasm `rm_dynamics_wasm_function_count`, `rm_dynamics_wasm_function_name` | called by `load`; names/count drive every-function assertions |
| Wasm `rm_dynamics_wasm_version` | called by `load`; version value has no replay assertion |
| Wasm `rm_dynamics_wasm_status_name` | used to construct failure messages; returned text has no replay assertion |
| JavaScript `DynamicsError` constructor | used on replay errors; fullCode/input and class are asserted; code/reason text not asserted |
| Go `UnstableError.Is`, `NotPositiveDefiniteError.Is` | exercised by expected pure Go replay errors through errors.Is |
| Go `InvalidInputError.Is` | replay uses errors.As for InvalidInput, not an assertion of Is; TestErrors separately checks it |
| Go `NotConvergedError.Is` | not reached by an expected replay error; TestErrors separately checks it |
| Go all four typed `Error()` methods | diagnostic formatting can call them, but replay does not assert their strings; TestErrors separately does |
| Python `DynamicsError.__init__` | native errors construct it; status/name asserted, reason/position/numeric payload not asserted |
| Perl `Error::{status,field}` | asserted through replay adapters |
| Perl `Error::{kind,kind_name,reason,position,expected,found,index,expected_value,found_value}` | no dedicated replay assertions |
| Perl `Error::{throw,from_detail}` | used on native error path; no direct helper replay assertions |
| Perl `LibraryNotFound`, Python `LibraryNotFoundError` | loader failures outside the numerical stream; not replayed |

Focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test fn_docs`
passed its one regression test (1.38 s). No new test or test dependency was needed
for the report-only change.

The generated native stream has 7,486 rows (3,743 per precision): 7,242 success,
232 InvalidInput, two Unstable, ten NotPositiveDefinite, and zero other error
kinds. Its END count is 7,486. These counts confirm the error inventory without
assuming that a declared error-handling branch has an input row.

Perl's native subclass names are `Error::InvalidInput`, `Error::Unstable`,
`Error::NotPositiveDefinite`, `Error::NotConverged`, `Error::NullPointer`,
`Error::Panic`, and `Error::UnknownError` under `Math::RiceMath::Dynamics`;
the first three are replayed, the last four are not. `Error::Ok` is a declared
subclass but successful calls do not throw it. Loader `Error::LibraryNotFound`
is outside the numerical replay.

Final gate result: **exit 0; last line `GATE GREEN`**. The successful rerun
includes both Rust modes, 44 core doctests per mode, embedded/C/Wasm builds,
C smoke/examples, Go race tests and cross builds, Wasm transport replay,
99 Python tests (24.32 s), and 807 Perl assertions in six test files. The
function-doc checker also passed again after the audit. Remaining S/partial
entries above describe evidence gaps, not skipped gate prerequisites.

## SVERIF recheck 1

Base: `84dfb4d780337c5b12efa60cf338ceaaeaf6dfa3`. Date: 2026-12-07 (UTC).
The table at the start is the current verdict; the FIX-3 inventory above is retained
as historical evidence, including its explicitly stated omissions. F1 is closed;
F2 stays B; F3 stays C. No numerical implementation was changed in this row.

### Repeated commands and observations

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`:
  **43 passed, zero failed, one ignored**, in 0.04 s. This includes F1 in both
  precisions and every enabled FIX-2 check. All individual tests run below 5 s.
- The same command with `huge_finite_inputs_have_no_nan -- --ignored --exact`:
  **one failed**, in 0.00 s. Diagnostic:
  `harmonic_response, cqc_correlation: [Ok([0.0, 1.5707963267948966, 0.0, 0.0, NaN]), Ok([NaN])]`.
  F3 is the sole ignored test and its reason explicitly names the finding.
- `python3 -I -c 'import mpmath'` fails with `ModuleNotFoundError`.
  The approved fallback interpreter successfully imports mpmath 1.4.1,
  numpy 2.5.5 and scipy 1.18.1. No installation or external-source download was used.
  With that interpreter, run from the repository root:

  ```sh
  python -I tools/sverif/fresh_points.py --upstream-src . --check-existing \
    --out target/sverif-tmp/fresh_points.tsv
  ```

  Output: `oracle rows identical: 45; scipy rows: 14; max gap/scale: 7.70253518e-16`
  and `rows: 45`. The check compares all committed inputs and oracle digits
  against a 60-digit recomputation before writing scratch output. It calls
  installed scipy.linalg.expm without reading library source. The 1e-6 scale
  ceiling is a coarse O/X consistency check, not a replacement for the Rust
  64-epsilon oracle comparison. Both Rust precision tests read the identical
  committed O digits. No generated/fixture file was edited. Synthetic checks of
  the verifier accepted equality and rejected changed digits and NaN upstream data.
- `python3 -I tools/check_specs.py`: `20 specs (20 implemented), 41 items, all consistent`.
  A signature-name scan additionally found no missing public names. The nine
  spec-only filenames all name an existing implementation module.
- `python3 -I tools/check_fixtures.py`: `6 files match tests/fixtures/MANIFEST`.
  Base success-row k values are powers of two in [16,4096]. This does not settle
  the full per-test/spec tolerance audit of D7.3.
- `python3 -I tools/lint/check_fn_docs.py`: `public function docs: OK`.
  Heading success does not close the per-item documentation findings.
- `cargo tree --offline --locked -e normal,dev`: only `libm v0.2.16` below the core.
  Production-source scan finds no Vec/Box/String/alloc tokens before cfg(test).
- Static binding recheck: Python still has 17 base stub declarations and cgo
  still lacks NewmarkMdof. Compared with the FIX-3 head, all binding, other
  numerical and public-doc source files are unchanged; only the already merged
  system omega fix changes src/system.rs and spec/system.yaml. Thus the detailed
  FIX-3 missing-function, convenience-member, error-replay and attached-doc
  inventories remain applicable. The gate reruns those existing tests.
- `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py`:
  `All checks passed!` after correcting exception-message lint failures.

### Remaining evidence and contract limits

Every former S/no entry was retried through the commands, source inventory or
existing test suites above. Missing independent fresh records remain explicit
S/partial entries, even though mpmath/scipy are now available. In particular,
D3.15 has no committed independent extreme-step dataset, and D5.8 has no five
fresh points per binding operation. Neither is closed by fixture transport parity.
Existing extension tests now substantiate several formerly skipped properties;
D4.19/D4.20 are closed at the statement level, while F2 remains open elsewhere.

The literal DoD also has unresolved wording/contract differences: independent
sign flips do not preserve CQC cross terms (D4.11); newmark requires beta > 0
(D4.13); the stiff-system SD limit is zero with PSA tending to PGA (D4.15).
These require honest reconciliation, not changes to formulas to fit a false
property. PLAN and the DoD were not edited. D6.2's stated rounding policy likewise
cannot be introduced by this verification row.

The committed spectrum mutation summary still says verification pending for 25
previously uncaught mutants. Passing regression tests is not a completed mutation
sweep. No mutation log was read and no mutation run was launched.

Core crate: C because F3 is open. C/Wasm crates: B because F2 verification and
public documentation gaps remain; the other binding surfaces also retain F2.
Six R2 follow-up blocks replace the original three, with explicit paths and tests.

### Final recheck validation

The requested run-local gate command, with `nice -n 10` before `bash tools/gate.sh`,
exited **0**, last line **GATE GREEN**. It passed both Rust modes and 44 core
examples per mode, embedded/C/Wasm builds, 707 C smoke checks, Go race tests and
cross builds, binding replays, 99 Python tests and 807 Perl assertions. A final
focused SVERIF run again passed 43 tests with only F3 ignored (0.03 s).
The base comparison confirms no changes in any protected implementation, spec,
fixture, common helper, dependency or plan path. The only extra file is the
required work record. Total changes remain below 400 lines outside generated data.

SVERIF: C 2026-12-07 84dfb4d780337c5b12efa60cf338ceaaeaf6dfa3

## R2-2 core independent evidence

This section supersedes earlier statements that D3.15 has no dataset, T=dt has
no independent replay, and Rust total-spectrum evidence is presence-only.
Implementation, specs, protected fixtures, PLAN and the ignored F3 test are unchanged.

Given generated affine-load histories, when `d3_15_independent_extreme_steps_f32`
and `_f64` run in `tests/sverif.rs`, then every u/v/a sample is finite and is
compared numerically with an independent 60-digit augmented-state exponential.
The nine histories per type use omega=1, dt=1e-8, 0.125 and 1e8, and zeta=
1-2^-24, 1 and 1+2^-23. Inputs are rounded separately to the tested type.
The high-precision particular-solution formula independently agrees with expm
within 1e-35 of the component scale. scipy `signal.lsim` with first-order hold
supplies X values for every component, including acceleration from equilibrium.

Given five nonzero deterministic records (17 to 21 samples), when
`d3_16_independent_endpoint_spectra_f32/f64` and
`independent_total_spectrum_values_f32/f64` run, then SD/PSV/PSA and SV/SA values
are compared to independent expm and scipy references. Each function/type has
45 rows: five records, zeta=0, 0.05 and 1, periods 0.02, 10 and dt=0.01.
The total-spectrum comparisons assert values, vector lengths, finite results,
and bounds; they do not call another crate response as their reference.

The generated file retains 45 legacy rows and adds 198 precision-specific rows,
720 scalar comparisons per route across both types. The seven-column rows carry
inputs, O values, X values, per-component scales, per-component k and precision.
The generator calls installed approved packages for values only, reads no package
source, and does not call the Rust crate. Generation uses mpmath 60 digits;
Python/numpy/scipy versions are recorded in its header. `--check-existing` checks
all core input/reference/scale/k/type fields and legacy O inputs/values before
writing an optional scratch output. The gate consumes committed values and needs
no oracle packages.

Bounds follow the existing fixture rule, not the exploratory k=16 floor:
k is the smallest power of two >=4 times the independently computed numpy
mirror error/(eps*scale), with minimum 16. The initial floor-only replay failed;
no production change or manually typed reference was used to obtain a pass.
Piecewise scales are max absolute component over the record times (1+omega*t_i).
Pseudo-spectrum scales are abs(O)*(1+omega*n*dt). The total-spectrum spec does
not prescribe a scale formula: these rows explicitly use
max(abs(O), natural)*(1+omega*n*dt), natural=PGA/omega for SV and PGA for SA.
This avoids a meaningless relative scale when undamped T=dt gives exactly zero
sampled velocity. That scale is an explicit verification choice, not an added
spec requirement. X uses the existing bound plus abs(X-O); generation also
rejects non-finite X and O/X discrepancies above 1e-6 scale.

| Function | Type | Rows | max error/bound | max k | max error/scale |
| --- | --- | ---: | ---: | ---: | ---: |
| piecewise_exact | f32 | 9 | 0.250 | 33554432 | 1.00 |
| piecewise_exact | f64 | 9 | 0.250 | 2147483648 | 8.00e-8 |
| response_spectrum | f32 | 45 | 0.580 | 16777216 | 0.301 |
| response_spectrum | f64 | 45 | 0.225 | 8388608 | 4.18e-10 |
| response_spectrum_total | f32 | 45 | 0.659 | 4096 | 6.53e-5 |
| response_spectrum_total | f64 | 45 | 0.253 | 4096 | 1.57e-13 |

**Accuracy finding:** satisfying the method-derived bound does not establish
useful relative accuracy in the extreme regime. With f32 omega=1, zeta=1,
dt rounded from 1e-8, initial [0.25,-0.5], and first loads [0.125,-0.75], the
next computed displacement and velocity are both zero, while the independent
values remain near 0.25 and -0.5. Long-period f32 pseudo spectra also lose a
substantial fraction of the response scale. The large k values above disclose
that limitation. A dependent implementation task must address cancellation and
regenerate method bounds under owner control if stronger accuracy is required;
this tests-only row does not repair the method or claim a small fixed-k bound.

### Core function/type/error evidence and limits (D7.3, D7.5, D7.6)

| Function family | Existing numerical proof for both types | Error proof and remaining gap |
| --- | --- | --- |
| Sdof constructors, period, damped_omega | tests/system.rs::sdof_rows_f64_and_f32 | Fixture InvalidInput rows and SVERIF constructor checks; exhaustive derived-overflow/range matrix absent |
| free_response | tests/free.rs::free_response_rows_f64_and_f32, fresh_points_f32/f64 | InvalidInput fixtures; F3 and exhaustive per-scalar/type matrix remain open |
| harmonic_response, resonance_peak | tests/harmonic.rs numerical fixture replays and fresh_points_f32/f64 | undamped_resonance_and_the_peak_limit; F3 remains open |
| step, rectangular pulse, ramp | tests/pulse.rs three named rows_f64_and_f32 tests | inputs_are_checked_in_f32_and_f64; full fresh counts/X gaps below |
| newmark (average/linear) | tests/newmark.rs::replay_average_and_linear_f64_and_f32 | Fixture InvalidInput; new SVERIF both-type empty/short/one-sample checks |
| central_difference | tests/central.rs::central_difference_rows_f64_and_f32 | inputs_are_checked_in_argument_order and stability_limit_is_two_over_omega check InvalidInput/Unstable; new SVERIF edge checks |
| piecewise_exact, piecewise_peak | tests/piecewise.rs numerical replays; new extreme histories for exact | input_errors_name_dt_p_and_out and new SVERIF edge checks; independent fresh peak route still absent |
| response_spectrum | tests/spectrum.rs::response_spectrum_rows_f64_and_f32 and new endpoint tests | input_errors_name_ag_dt_zeta_periods_and_out |
| four damping estimators | tests/damping.rs::replay_rows_f64_and_f32 and fresh_points_f32/f64 | input_errors_and_argument_order; complete both-type per-argument matrix remains unproved |
| modes, modes_work_len | tests/modes.rs::replay_modes_and_shear_building_identities; SVERIF work length | input_errors_and_indefinite_mass, validation_order_and_scalar_output_tails; no modes NotConverged witness or proof of impossibility |
| participation, srss, cqc_correlation, cqc | tests/modal.rs::replay_all_modal_rows | input_errors_and_validation_order; new equal-frequency CQC extreme scaling covers both types; exhaustive overflow matrix remains absent |
| response_spectrum_total | independent_total_spectrum_values_f32/f64 | total_spectrum_errors_preserve_buffers_both_types checks empty/nonfinite ag, dt, zeta, periods, short work/out and unchanged buffers; argument-pair precedence/nonfinite combinations remain open |
| extension functions | Existing tests/{damping_matrix,ductility,elastoplastic,energy,modal_frf,modal_history,newmark_mdof,pulse_shapes}.rs numerical replays | NotPositiveDefinite exercised by MDOF fixture replay and NotConverged by ductility errors; complete per-function/type/error and fresh evidence audit still required |

No function above is counted as numerically verified merely because it returns
Ok. Existing `tests/spectrum_total.rs::includes_fixture_tables` remains a
presence-only test; the new tests supply independent Rust value coverage.
Go's f32 count-only total-spectrum check remains a binding continuation.
Helpers returning counts have length assertions rather than floating oracles.
No claim is made that every error branch of every extension is covered.

D7.3 remains partial: base shared replay enforces each committed row's k/scale;
new core k factors follow its generator policy. Legacy fresh tests use a common
64-epsilon bound, and several property/mutation tests use absolute or relative
tolerances instead of spec-scaled bounds (for example
`tests/mutants_2_spectrum.rs::total_spectrum_matches_exact_history` uses 1e-10).
A dependent tolerance audit must map these assertions to spec scales before a
repository-wide 'yes' is justified. No existing tolerance was widened here.

### Explicit continuation requirements

The unchanged partial/no table rows retain their earlier named property evidence;
they do not become independent numerical evidence by association with this work.
To close the remaining core D2-D4 statements, a dependent verification row needs:

- D2.1-D2.7/D2.11-D2.12: requested fresh constructor/free/harmonic/peak/pulse,
  Newmark, central and damping counts, including free zeta=1e4 and independent
  peak scan, pulse lsim, and five method records per case. Current legacy fresh
  counts remain 14 free, 6 harmonic, 5 peak, 4 step, 4 per damping helper.
- D2.8/D2.13/D2.15-D2.18: five fresh histories at zeta 0,0.05,1,2; fresh scipy
  eigh systems; ten independent participation/SRSS/CQC points; five fresh points
  for every remaining extension operation and per-function/type bound summaries.
- D3.1-D3.4/D3.7/D3.9/D3.12-D3.14: complete both-type range/NaN/argument-order,
  overflow and extension-history error matrices; 1000-system/scipy convergence
  search or a justified non-reachability statement; exact specified critical
  damping offsets (f32 rounds some to 1). Current 300-system search is unchanged.
- D4.3-D4.4/D4.9/D4.15-D4.18/D4.21: independent harmonic/half-power scans,
  independent overshoot/post-pulse comparisons, harmonic-ground spectrum,
  energy-balance discretization bounds, ductility monotonicity, and full
  half-sine superposition. D4.11 sign invariance and the literal beta=0 claim in
  D4.13 still require owner contract reconciliation; no formula is changed here.

### Committed mutant record review (D7.7)

Only committed Markdown summaries were read; no logs or mutant outputs were read,
and no mutation run was launched. `docs/mutants/1-modes-free.md` records 17 caught,
4 justified equivalents of the original 21, while the broader 961-mutant sweep
was interrupted after 36 results. `docs/mutants/3-damping-modal.md` records 4
caught and 4 justified equivalents in its eight-location filter; its broader
909-mutant sweep is incomplete. `docs/mutants/2-spectrum.md` still says 25
previously uncaught and verification pending, with zero equivalent justifications.
These unresolved records require a dependent mutation verification task to
identify each survivor/reason and finish the selected sweeps. Passing numerical
regressions does not close them. F2 and F3 remain open overall.

## R2 C and Wasm boundary evidence

This section supersedes the C/Wasm coverage statements in the historical inventory
above. The numerical implementations, generators, fixtures, gate and ignored F3
test are unchanged. F2 remains open; boundary parity is not an independent oracle.

Given extension calls, when `capi/tests/replay.rs::extension_boundary_f64` and
`extension_boundary_f32` run, then all 16 extension numerical operations below
compare every result component bitwise to a separate native core call and require
a completely cleared success detail:

- `rayleigh_damping_matrix`, `modal_damping_matrix`, `modal_damping_ratios`;
- `newmark_bilinear`, `newmark_mdof`, `energy_history`, `input_energy_spectrum`;
- `modal_time_history`, `modal_force_frf`, `modal_ground_frf`;
- `half_sine_pulse_response`, `triangular_pulse_response`, `response_spectrum_total`;
- `ductility_demand`, `yield_strength_for_ductility`, `constant_ductility_spectrum`.

These are explicit boundary cases, not replays of every extension fixture row.
Matrix/modal cases use one degree of freedom; records include positive and negative
loads; total/energy/constant-ductility spectra use two periods; the bilinear case
yields. Both C work-length exports are compared with their native helpers at
n = 0, 1, 3 and 7. The base replay and its five short-buffer omissions per type
remain unchanged. No extension numerical operation is omitted from these success
comparisons. `sdof_new` still lacks numerical replay; constructor/query fresh O
comparisons remain open. C version and kind-name evidence stays in the unchanged
`capi/tests/smoke.c`, including its null-output checks.

Given zero response and an unattainable target on a nonzero record, when the public
strength-search export runs, then the C tests assert native NotConverged with
respectively 0 and 199 sweeps, status 4, output preservation, and the **whole**
detail against an independently constructed struct. The only presence bit is
FOUND (2), found is the sweep count, and every other numeric/text field is zero.
The null-detail repeat must preserve status and output. Wasm checks the same
reachable cases and all 208 bytes of the exported detail, plus an empty result.
No synthetic public-call result or forced C panic is used. Full extension
InvalidInput/per-argument matrices, constant-spectrum NotConverged/partial writes,
and modes NotConverged remain open. Panic and UnknownError remain unexercised as
public-call failures; Wasm NullPointer is not claimed reachable through its wrapper.

Given all native stream rows, when `wasm/tests/replay.mjs` runs, then each of the
38 convenience members is called in **both precisions**, with at least one success
per member required. Every successful member result has its documented scalar,
Float64Array, or frozen-object shape checked and its bits compared to native
results; its generic call is checked against the same row. Error rows compare
full code and field for both paths. All 7,486 existing rows retain their original
native parity checks. Array arguments are additionally exercised by the strength
search cases. Version and the 38-name count are asserted.

Reachable BadCall evidence covers unknown wrapper names and raw function numbers,
too few/many scalar arguments, negative/fractional/NaN/infinite/over-limit counts,
matrix-size overflow of the protocol limit, and an oversized argument allocation
request. Wrapper errors assert class, status/fullCode 100, `bad_call` and exact
reason. The raw unknown-number call asserts status 100 and empty results.
This does not claim that every malformed call or raw-export failure is tested.

Given independently generated fresh O values, when the C `fresh_oracle_boundary_*`
tests and Wasm replay run, then **free_response (14), harmonic_response (6), and
resonance_peak (5)** meet the existing SVERIF bound in both precisions. Inputs and
oracle digits come directly from `tests/sverif/generated/fresh_points.tsv`, made
by `tools/sverif/fresh_points.py` with mpmath at 60 digits; no value is typed here
or derived from native output. All inputs are exact in f32. The bound is
`64 * eps * scale + min_normal`; scale is the largest absolute oracle component,
except free response uses the three component scales of `spec/free.yaml` already
used by `tests/sverif.rs`. Each test requires at least five points for each of
these three operations; the C test also checks untouched trailing output slots.

D5.8 remains explicitly open for these numerical operations (including existing
fresh datasets with only four rows, which are insufficient):
`central_difference`, `rayleigh_coefficients`, `rayleigh_ratio`, `zeta_from_decay`,
`zeta_from_half_power`, `rayleigh_damping_matrix`, `modal_damping_matrix`,
`modal_damping_ratios`, `modes`, `newmark`, `newmark_bilinear`, `newmark_mdof`,
`piecewise_exact`, `piecewise_peak`, `energy_history`, `input_energy_spectrum`,
`participation`, `srss`, `cqc_correlation`, `cqc`, `modal_time_history`,
`modal_force_frf`, `modal_ground_frf`, `step_response`, `rectangular_pulse_response`,
`ramp_step_response`, `half_sine_pulse_response`, `triangular_pulse_response`,
`response_spectrum`, `response_spectrum_total`, `ductility_demand`,
`yield_strength_for_ductility`, `constant_ductility_spectrum`.
C `sdof_new`, `sdof_from_period`, `sdof_from_mass_stiffness`, `sdof_period`, and
`sdof_damped_omega` likewise have no fresh O comparison in this row; Wasm does not
export them. Work-length helpers have deterministic native comparisons, not O
records. D5.2–D5.8 and D7.5–D7.6 are strengthened only to the extent stated here;
complete fresh/per-error coverage and unrelated binding/documentation gaps remain.

## Owner reconciliation list (public documentation, R2-6)

- PLAN.md "Later" entries for MDOF time stepping, modal history, bilinear SDOF, inelastic/total spectra, energy and bindings are stale against the shipped code. The plan is immutable; owner to reconcile.
- D6.2: the requested per-function calculation-policy sentence is not established by PLAN. No arithmetic policy was adopted to satisfy the wording; owner decision needed.
- D4.11, D4.13, D4.15: contract differences stay open (see the table rows above). No formula changed.
- D5.17: literal name/order differences between surfaces are recorded, not renamed.
- Perl/error-replay and mutation gaps remain until numerical evidence closes them; no ignored test was enabled.
- Unread sources (`read: none`) have no invented locator.

## SVERIF recheck 2

- Command: `cargo test --offline --test sverif`: 52 passed, 0 failed, 0 ignored. No test is ignored now; no finding keeps an ignored test.
- F1 and F3 are closed with the evidence above. F2 stays open at grade B: the statements listed as partial, no or S in the table keep their status; this row added no independent evidence for them and changed no code.
- Tools: mpmath, numpy and scipy were available to the earlier fresh-point generator; no statement marked SKIPPED because of a missing tool was found to change status in this row.
- Open statements are grouped for follow-up rows SVERIF-FIX-R3-1 to R3-4 in docs/sverif/followups.md.

## SVERIF-FIX-R3-1: fresh core points and independent scans

- Generator: `tools/sverif/fresh_points.py` (mpmath 60 digits, fixed seed), run with the
  approved oracle interpreter and `--upstream-src .`. It now writes 170 legacy fresh rows:
  ten per damping ratio for `free_response` (0, 0.05, 1-2^-24, 1, 1+1e-6, 2, 50 and 1e4; 80 rows,
  each with a scipy expm upstream value), and ten each for `harmonic_response`,
  `resonance_peak`, `step_response`, `rectangular_pulse_response`, `ramp_step_response`,
  `rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power` and `rayleigh_coefficients`.
  No row has a fixture input. Times are drawn with omega t in [0.5, 12).
- Replay: `fresh_points_f64` and `fresh_points_f32` replay all 170 rows within the bound
  `64 eps scale + MIN_POSITIVE`; `fresh_points_ten_per_function` checks the counts.
- Independent scans (rows `scan_*`, five columns), no closed-form peak or half-power formula:
  - D4.3: golden-section search of the amplitude `1/sqrt((1-r^2)^2+(2 zeta r)^2)`, ten zeta in
    [0.01, 0.6); `resonance_peak` agrees within `64 eps` relative in both types.
  - D4.4: a 2001-point grid over [0, 4 pi/omega] of the step response, refined by golden
    section, ten underdamped systems; `step_response` at the scanned peak time gives the
    scanned overshoot and zero velocity within the spec/free.yaml scale bound in both types.
  - D4.9: bisection for the two half-power ratios of the scanned peak, ten zeta in
    [0.005, 0.3); `zeta_from_half_power` of the scanned r1, r2 agrees with the value at the
    rounded r1, r2 of each type within `64 eps`, and that value gives back the scanned zeta.
- Command: `cargo test --offline --test sverif`: 55 passed, 0 failed, 0 ignored.
- Status change: D2.2, D2.3, D2.4, D2.11 and D2.12 now have ten fresh points per function;
  D2.5 has ten for step, rectangular pulse and ramp (half-sine and triangular pulses still have
  none). D4.3, D4.4 and D4.9 now have an independent scan. The other statements of F2 in this
  row (D2.1 constructor points, D2.6-D2.8, D2.13-D2.18, D3.x, the other D4.x) keep their status.

## SVERIF-FIX-R3-3: public documentation

- D6.1 (units and range): each of the 43 public functions/methods now has a `# Units and range` section with `Units:` and `Range:` lines; the ranges restate the checks the code makes, in argument order. `MdofMatrices` and `ModalBasis` and their fields state units and finite/shape domains. Proof: `tests/fn_docs.rs::every_public_function_documents_units_range_and_an_example` and `public_types_document_units_range_and_an_example`. Status: partial: `Float` associated items, `VERSION` and attached per-item citations are not changed here.
- D6.3 (examples): `newmark_mdof_work_len` has an executable example; `Sdof`, `Error`, `ModalBasis` and `MdofMatrices` have item examples. `cargo test --doc`: 49 passed. Fields, enum variants, `Float` items and `VERSION` still have no item-local example: partial.
- D6.6: `NotPositiveDefinite` now names the `newmark_mdof` mass and effective-stiffness pivots: yes.
- D6.5 and D1.8: README has the section "Scope: release 0.1 and the shipped extensions". It names each shipped extension function outside the PLAN.md 0.1 scope list, and says the stale PLAN "Later" entries stay for owner reconciliation (PLAN.md is not edited). Proof: `tests/fn_docs.rs::readme_scope_names_the_shipped_extension_api`. Status: partial until the owner reconciles PLAN.md.
- D6.2 (calculation-policy sentence) and D5.17 (surface names/order): unchanged; owner decisions, as listed in the reconciliation list above.
- No formula, fixture or numerical code changed. F2 stays open.

SVERIF: B 2026-12-07 41e2055264c486fc935694af63430a0d0716445f

## R3-4 error, bound and mutant review

Scope: tests/sverif.rs and this report only. No source, fixture, tool or tolerance changed.

### Omega-square overflow (D3.14, D7.5)

Given omega whose square overflows (f32: 1e20, 3e38; f64: 1e160, 1e300) and
`zeta = 0.05`, when `tests/sverif.rs::d3_14_omega_square_overflow_both_types` runs, then:

| Call | f32 1e20 | f32 3e38 | f64 1e160 | f64 1e300 |
| --- | --- | --- | --- | --- |
| `free_response` (t = 0, t = 0.01, zero state) | InvalidInput `t` | InvalidInput `t` | InvalidInput `t` | InvalidInput `t` |
| `newmark` (gamma 1/2, beta 1/4, dt 0.01) | Ok, not finite (F4) | Ok, not finite (F4) | Ok, not finite (F4) | Ok, not finite (F4) |
| `central_difference` dt 0.01 | Unstable | Unstable | Unstable | Unstable |
| `central_difference` dt = 1/(4 omega) | Ok, not finite (F4) | InvalidInput `dt` | Ok, not finite (F4) | Ok, not finite (F4) |
| `piecewise_exact`, `piecewise_peak` | Ok, not finite (F4) | Ok, not finite (F4) | Ok, not finite (F4) | Ok, not finite (F4) |
| `response_spectrum` (period 2 pi / omega) | Ok, not finite (F4) | Ok, not finite (F4) | Ok, not finite (F4) | Ok, not finite (F4) |
| `cqc` (equal frequencies) | Ok, finite | Ok, finite | Ok, finite | Ok, finite |

The test prints this matrix with `--nocapture`. Every error is a documented
variant. The 19 F4 cells fail the D3.14 DoD; `d3_14_omega_square_overflow_strict`
(ignored) fails today and must pass after the source fix. `free_response` names
`t` even at `t = 0`: an error, but its message about the overflow argument is a
documentation gap. D3.12 and D3.13 have no new evidence in this row.

### Surviving spectrum mutants (D7.7)

`docs/mutants/2-spectrum.md` records 25 survivors with no location, mutation or
reason per survivor, and its verification is pending. No mutation log was read and
no mutation run was made, so no single survivor can be tied to one test. Each of
the 25 is in one of these groups:

| Survivor group (spectrum.rs) | Named test | Remaining gap |
| --- | --- | --- |
| `response_spectrum_total` peak and history arithmetic | `tests/mutants_2_spectrum.rs::total_spectrum_matches_exact_history`; `tests/sverif.rs::independent_total_spectrum_values_f32/f64` | 1e-10 absolute bound is not spec-scaled (D7.3) |
| `response_spectrum_total` buffer and length checks | `total_spectrum_buffer_limits`; `total_spectrum_starts_at_rest_and_preserves_buffer_tails`; `tests/sverif.rs::total_spectrum_errors_preserve_buffers_both_types` | none known |
| `yield_strength_for_ductility` search end | `strength_stops_at_width_limit` (f32, f64) | other branches of the bracket search not separately named |
| hardening limits in `constant_ductility_spectrum` | `hardening_limits_in_spectrum` | none known |
| `ductility_demand` / strength argument order | `check_ductility_rules_and_order` | none known |
| elastic spectrum formulas | `elastic_fixture_routes`; `tests/spectrum.rs::response_spectrum_rows_f64_and_f32` | omega-square overflow gives non-finite Ok (F4) |

Explicit remaining gap: a mutation rerun of `src/spectrum.rs` that lists each of
the 25 by location must confirm the group of each survivor, or record it as
equivalent with a reason. Until then D7.7 stays partial.

### Unchanged rows

D4.11 (CQC sign invariance) still needs the owner's contract decision; D7.3 (spec-scaled
tolerances) and D7.6 (Go f32 count-only replay) have no new evidence here. F2 stays open.

## R3-2 binding replay (C, Wasm, Go, Python)

- NotConverged: the public input `yield_strength_for_ductility` with a zero record (sweeps 0), and
  with an unreachable ductility (sweeps 199), is replayed in capi/tests/replay.rs (status and whole
  detail struct), wasm/tests/replay.mjs (status 4, code `not_converged`, 208-byte detail),
  go/cgo/dynamicscgo_test.go::TestExtensionIndependentPointsAndNotConverged (Go and cgo typed errors
  equal) and python/tests/test_replay.py::test_real_not_converged (status, kind and `found`).
- Extensions: Go calls the 16 extension functions through both the Go port and cgo, and the MDOF work
  helper through TestExtensionWorkspaceParity. Python replays the 17 extension twins against the native
  result stream (test_fixture_rows_replay, test_every_function_covered).

## SVERIF recheck 3

Scope: docs/sverif/report.md and docs/sverif/followups.md only. No source, test, tool or
fixture changed. Base: the commit named in the last line (after the R3-1 to R3-4 merges).

- Command: `cargo test --offline --test sverif`: 56 passed, 0 failed, 1 ignored. The
  ignored test is `d3_14_omega_square_overflow_strict` (finding F4).
- Command: `cargo test --offline --test sverif -- --include-ignored`: 56 passed, 1 failed.
  The strict test panics at tests/sverif.rs:1540 with 19 non-finite `Ok` results, the same
  19 cells as the R3-4 matrix. F4 stays open at grade C, and its test stays ignored.
- F2 stays open at grade B. The R3 rows added evidence (R3-1 fresh points and scans, R3-2
  binding replay, R3-3 documentation, R3-4 error matrix and mutant groups), and the table
  rows above show the result. Each statement still marked partial or no keeps that status.
- SKIPPED retry: D5.8 was the only statement marked S. Recheck: wasm/tests/replay.mjs
  replays fresh O rows for three functions in both types, so D5.8 is now partial, not S.
- Oracle retry: the interpreter of this session has mpmath 1.3.0, numpy 2.3.5 and scipy
  1.16.3. `python3 -I tools/sverif/fresh_points.py --check-existing --upstream-src .` stops
  with "regenerated core oracle/X/scales/bounds differ from committed rows" before it writes
  anything. These 7-column rows hold the scipy lsim value and the per-value k derived with
  numpy, so the difference can come from the library versions. A run with the approved oracle
  interpreter (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) was not permitted in this session.
  Status: SKIPPED. The committed rows are unchanged and `fresh_points_f32/f64` pass on them.
  A follow-up row must repeat the check with the approved interpreter.
- Code that is wrong is not fixed in this row (F4 needs a source row).
- Grade: C, the lowest grade of the open findings (F2 B, F4 C). Follow-up rows
  SVERIF-FIX-R4-1 to R4-5 are in docs/sverif/followups.md.

SVERIF: C 2026-12-07 051080c2151a9ce0662d90097842cfe6457a49ac

## SVERIF recheck 4

Scope: the repairs SVERIF-FIX-R4-* and the 39 public names added since 2026-12-07 (43 names at
051080c2151a, 82 at the base of this check, found with `git grep -hoE '^ *pub (const )?fn [a-z0-9_]+'` on
both commits). New definitions: "Scope added since 2026-12-07" in docs/sverif/dod.md (D1.12 to D7.10, 24
statements, written before any function body was read). No line of src/, capi/, wasm/, go/, python/, spec/,
tests/fixtures/, tests/common/ or tools/oracle/ was changed. In the statement table above, every old
"partial" is now "no": a statement that is not fully proved is not a yes (the old reason stays in the row).

- Command: `cargo test --offline --test sverif` -> 69 passed, 0 failed, 0 ignored (0.08 s). The old
  ignored test d3_14_omega_square_overflow_strict is now run and passes.
- Command: `cargo test --offline --doc` -> 89 passed, 0 failed.
- Fresh points: tests/sverif/generated/fresh_points.tsv has 391 data rows (limit 400). The spectrum
  rows of the earlier check were cut from 90 to 60 per function (two periods instead of three) to make room;
  d3_16/independent_total_spectrum tests now expect 30 rows per type. 53 new `unc` rows come from
  tools/sverif/fresh_points.py (`unc_rows`): mpmath at 50 digits, sigma from mpmath derivatives, inputs not
  in the fixtures, f32 exact, k = 64 eps (more for zeta_from_decay, which loses digits as the log of a ratio near 1).
  The six legacy blocks keep their text; they need `--upstream-src` to be generated again.
- The gate was not run in this session (it takes 17 minutes or more). The factory runs it.

### Closed findings, rechecked

- F1 (D3.20): closed. `subnormal_omega_is_rejected` passes; tests/sverif.rs::recheck4_closed_findings_hold_on_other_inputs adds f64 2e-310 and f32 1e-40, both refused naming omega.
- F3 (D3.2): closed. `huge_finite_inputs_have_no_nan` passes; the recheck test adds harmonic_response and cqc_correlation at 1e200 and f64::MAX / 4: no NaN.
- F4 (D3.14): closed. d3_14_omega_square_overflow_strict and _both_types pass (40 outcomes); the recheck test adds f32 omega 1e25 and 2e19 and f64 omega 1e200 and 5e155: each is an error or finite.
- F2 (B) stays open: statements marked no or SKIPPED below and above still lack fresh points, binding and documentation evidence.

### New statements

| ID | Status | Evidence |
|---|---|---|
| D1.12 | no | `git grep` of the 39 names against spec/*.yaml: the ten Sdof forms (`new_u`, `new_propagate`, `from_period_u/_propagate`, `from_mass_stiffness_u/_propagate`, `period_u/_propagate`, `damped_omega_u/_propagate`) are in no spec file; spec/system.yaml has `items: [Sdof]` only (finding F5). The other 29 names are in spec/batch, damping, free, harmonic, modal and pulse files |
| D1.13 | yes | signatures read in src/*.rs: each of the 18 families has `_u` and `_propagate`; the three batch names have none |
| D2.19 | SKIPPED | not checked in this row (constructor forms have no fresh points) |
| D2.20 | yes | tests/sverif.rs::d2_20_propagate_forms_match_mpmath_f64 and _f32: 53 rows, period, damped_omega, rayleigh_ratio, zeta_from_decay, cqc_correlation, zeta_from_half_power, value and sigma within k eps |
| D2.21 | SKIPPED | not checked in this row for `cqc_correlation_batch` values; rayleigh_ratio_batch lanes equal the scalar (d3_23_batch_lanes_equal_scalar_and_bad_lane_is_nan) |
| D2.22 | SKIPPED | not checked in this row for the four pulse forms; free_response and step_response pass in d2_20_* (u, v, a and sigma of each) |
| D2.23 | SKIPPED | not checked in this row for `resonance_peak_*`; harmonic_response_propagate passes d2_20_* (five outputs) |
| D2.24 | SKIPPED | not checked in this row (`rayleigh_coefficients_*`) |
| D3.21 | yes | tests/sverif.rs::d3_21_bad_std_dev_is_refused_by_name: -1, NaN, infinity for period, step_response, cqc_correlation name omega, t, zeta |
| D3.22 | SKIPPED | d3_22_bad_values_give_the_plain_error passes for period, damped_omega, rayleigh_ratio, zeta_from_decay; the other families not checked in this row |
| D3.23 | yes | tests/sverif.rs::d3_23_batch_lanes_equal_scalar_and_bad_lane_is_nan: Length error, NaN bad lane, other lanes finite |
| D3.24 | SKIPPED | d3_24_extreme_inputs_are_errors_or_finite passes for period, rayleigh_ratio, cqc_correlation with f64::MAX, MIN_POSITIVE and 5e-324; the other families not checked in this row |
| D3.25 | SKIPPED | free_response at zeta 1 +- 2^-10: the sigma is wider than first order (0.0214 against 0.0210) with the warning; that is the stated seam rule and passes as `unc-seam` rows. Other families with a seam not checked in this row |
| D3.26 | yes | tests/sverif.rs::d4_23_zero_std_dev_gives_the_plain_value: sigma 0 |
| D4.22 | SKIPPED | d4_22_free_response_zeta_gradient_near_critical_damping passes at zeta 0.999, 1.001, 0.5, 2; other families not checked in this row |
| D4.23 | SKIPPED | bit equality passes for period and zeta_from_decay; other families not checked in this row |
| D4.24 | SKIPPED | d4_24_identity_correlation_and_bad_matrix passes for cqc_correlation (identity, asymmetric, entry 1.5); a diagonal other than 1 and other families not checked in this row |
| D4.25 | yes | tests/sverif.rs::d4_25_period_sigma_is_first_order_in_omega_only |
| D4.26 | SKIPPED | `batch_kernel()` is non-empty (d3_23); the scalar against SIMD comparison not checked in this row |
| D5.18 | SKIPPED | d5_18_u_form_equals_propagate_form passes for cqc_correlation only; other families not checked in this row |
| D5.19 | SKIPPED | not checked in this row; `grep -rl _propagate` finds files in capi (3), wasm (1), go (8), python (2) only |
| D6.8 | SKIPPED | not checked in this row; `cargo test --offline --doc` passes 89 examples, no per-item reading |
| D6.9 | SKIPPED | not checked in this row |
| D7.9 | yes | head of the TSV names generator, date 2026-12-26 and mpmath 1.4.1; 391 data rows; tools/sverif/fresh_points.py `unc_rows` uses mpmath and `mp.diff` only |
| D7.10 | yes | `cargo test --offline --test sverif` ran 69 tests in 0.08 s |

### Findings

- F5, OPEN, grade B, D1.12: spec/system.yaml lists `Sdof` only; its ten uncertainty methods (`new_u`, `new_propagate`, `from_period_u`, `from_period_propagate`, `from_mass_stiffness_u`, `from_mass_stiffness_propagate`, `period_u`, `period_propagate`, `damped_omega_u`, `damped_omega_propagate`) are in no spec file. Expected: each public name in `items` of its spec. Found: 10 of 39 new names missing.
- F2, OPEN, grade B: as above.
- No finding of grade C or worse. The wider sigma of free_response near zeta = 1 is the documented seam rule, not a finding. Two oracle mistakes of this row (period as damped period; zeta_from_decay bound near a ratio of 1) were mistakes of the generator, not of the crate; the crate gradients were checked against a central difference (d4_22).
- Grade: B, the lowest grade of the open findings (F2 B, F5 B). D2 and D3 statements marked SKIPPED mean that A is not given.

SVERIF: B 2026-12-26 f1318067005b46e70f41f4c4a14af008f7cc7a6d

## Open-finding repair evidence (2026-12-31)

The appended ledger in docs/sverif/followups.md accounts for every table statement
marked no or SKIPPED in this historical report. It separates repaired findings
from remaining proof and owner contract constraints. No new grade is assigned.

F5 is repaired: spec/system.yaml includes all ten uncertainty methods with signatures.
The checker now includes public impl methods, preventing the same omission.
Both tests/fn_docs.rs regressions failed on the original files and pass after repair.
`python3 -I tools/check_specs.py`: 21 implemented specs, 90 items, all consistent.

The fresh file keeps all 391 old rows and adds nine generated points, covering all
18 uncertainty families without exceeding 400. Both precision replays pass. The
new shape references use Duhamel quadrature; sigma comes from mpmath derivatives.
The supplemental header states the actual interpreter/library versions.
`--extend-uncertainty --check-existing` verifies those nine rows only, independently
of the historical full oracle/X regeneration requirement, which remains open.

The shared family contract tests compare every gradient against two central
differences, all zero-sigma value bits, measured/array output equality, identity
correlation, three invalid correlation shapes, each bad-deviation slot, each
plain-rejected value slot, and three finite extremes per slot in both types.
The derivative bound combines eight times the step-halving difference and
64 eps times the sampled value scale / h; it is not a fixed absolute allowance.

These tests exposed a covariance defect: multiplying gradients before scaling
by their deviations could overflow even when the final sigma is finite. The
implementation now scales first. For period at omega=1e-100, s_omega=1e-210,
identity correlation now returns the same finite sigma as no matrix; previously
it returned Unavailable. The regression was run against both multiplication orders.

Focused validation: 73 SVERIF tests, 2 system tests and 3 new repository-document checks, 17 existing uncertainty tests,
21 library tests in each of std/no_std mode, and 90 doctests pass. SIMD batch
validation passes all 8 tests including forced scalar and SIMD bit comparisons.
Clippy with warnings denied, Ruff on both modified Python tools, spec consistency
and the unchanged fixture MANIFEST pass. Full gate remains a factory check.

## Supplemental core and documentation repair evidence

The updated ledger names each repair and remaining gap; no grade is assigned.
The supplement contains 1150 independent cases, including 1000 scipy systems.
Both Rust precisions pass with spec scales and mirror-derived bounds.
New checks cover extension buffer edges, post-pulse propagation and harmonic PSA.
Total-spectrum tables now replay values in both types; fixed absolute property
bounds were replaced with epsilon-scaled response/history bounds.

All 82 functions state their existing arithmetic policy. The regression failed
before repair. Uncertainty docs also state first-order sigma, warnings and
unavailable-output semantics. Units, range, references and examples are checked.
The supplied mutation result records 177 mutations: 166 caught, 11 unviable,
zero missed. No mutation run or logfile read was performed. The boundary panic
unit test passes. The full gate remains a factory check; open gaps remain in the ledger.

## SVERIF recheck 5

Scope: the open findings F2 and F5 and the repairs that the ledger in docs/sverif/followups.md calls
repaired. A word `repaired` is not taken as proof: each command below was run in this recheck, on the
base commit named in the last line. No line of code was changed. The full gate was not run here (the
factory runs it). Each statement that the table above marks `no` or `SKIPPED` keeps its row there; this
section gives the fresh result for the ones that the ledger calls repaired.

### Commands run and results

| Check | Result |
|---|---|
| `cargo test --offline --test sverif` | 77 passed, 0 failed, 0 ignored; this includes closure_points_f32/f64, fresh_points_*, independent_scans_*, every_uncertainty_family_contract_*, d2_20_*, d3_14_* and identity_correlation_scales_large_gradients_before_products |
| `cargo test --offline --test fn_docs --test batch --test mutants_2_spectrum --test system` | 9, 5, 7 and 2 passed, 0 failed |
| `cargo test --offline --doc` | 90 passed |
| `cargo test --offline --locked --features simd --test batch -- --test-threads=1` | 8 passed (scalar and SIMD bits) |
| `cargo test --offline --locked -p ricemath-dynamics-capi --lib` | passes, including `panic_detail` |
| `python3 -I tools/check_specs.py` | 21 specs, 90 items, all consistent |
| `tools/sverif/fresh_points.py --extend-uncertainty --check-existing` | 9 rows identical, with the default interpreter (mpmath 1.3.0) and with the approved oracle interpreter (mpmath 1.4.1) |
| `tools/sverif/closure_points.py --check` | FAILS with both interpreters: "supplemental independent points differ" |
| `tools/sverif/closure_points.py` (write mode, then the file was set back) | 1150 rows made; 715 of the 1150 lines differ from the committed file: 714 `modes` rows and 1 `piecewise_exact` row. The other rows are identical |

### Statements: result of this recheck

| ID | Result | Evidence |
|---|---|---|
| D1.12 | confirmed | tests/fn_docs.rs passes 9 tests; `check_specs.py` 90 items |
| D2.1 to D2.8, D2.11 to D2.13, D2.15, D2.16 | confirmed for the replay | closure_points_f32/f64 and fresh_points_* pass on the committed files; the committed closure file is not reproduced by its generator here (F6) |
| D2.19, D2.21 to D2.24 | confirmed | d2_20_* pass; tests/batch.rs passes |
| D3.9, D3.12, D3.13, D3.14 | confirmed | tests/sverif.rs passes (77 tests) |
| D3.22, D3.24, D4.22 to D4.24, D5.18 | confirmed | every_uncertainty_family_contract_f32/f64 pass |
| D4.3, D4.4, D4.9, D4.15, D4.16 | confirmed | independent_scans_* and post_pulse_* pass |
| D4.26 | confirmed | simd batch test: 8 passed |
| D5.4 | confirmed | capi `panic_detail` passes |
| D6.2, D6.6, D6.8, D6.9 | confirmed by test | tests/fn_docs.rs and 90 doctests pass; no per-item reading was done again |
| D7.7 | confirmed from the committed record | tests/mutants_2_spectrum.rs passes 7 tests; no mutation run was made |
| D1.5, D1.8, D2.17, D2.18, D3.1, D3.3, D3.7, D3.25, D4.1 to D4.21 (not listed above), D5.2, D5.5 to D5.8, D5.11, D5.14, D5.15, D5.17, D5.19, D6.1, D6.3, D6.5, D7.3, D7.5, D7.6 | open | not closed: the ledger names the proof still to write or the owner decision; no new evidence in this recheck |
| D4.11, D5.14, D5.17, D1.8, D6.5 | limit | each needs an owner decision or a change of PLAN.md that this check may not make; the grade stays |
| D5.x bindings (Wasm, Go, Python) | not run | these test runs need their toolchains and belong to the factory gate; the ledger claims stay unverified here |

### Findings

- F5: closed. Evidence: tests/fn_docs.rs::system_spec_lists_uncertainty_methods and ::spec_checker_includes_public_methods pass; `check_specs.py` gives 90 items.
- F2, OPEN, grade B: many statements still lack fresh points, binding replay, or owner decisions (see the open rows above and docs/sverif/followups.md).
- F6, OPEN, grade B: the ledger says that `closure_points.py --check` reproduces all 1150 cases byte for byte. Here it does not, with either interpreter: 714 `modes` rows and 1 `piecewise_exact` row differ. The Rust replay of the committed file passes, so the bounds hold for the committed values; but the values of the generated file cannot be re-made from the generator in this environment. Cause not determined (the eigenvector routine of scipy is the likely source, the `modes` rows come from `scipy.linalg.eigh`). The claim of byte reproduction is not confirmed.
- Grade: B, the lowest grade of the open findings (F2 B, F6 B). No finding of grade C or worse was found.

SVERIF: B 2027-01-01 0f642e76fab06ec7a57b77be4b3ad3f1c588397b
