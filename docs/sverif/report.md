# SVERIF report: recheck 1 against docs/sverif/dod.md

Fresh oracle points: tests/sverif/generated/fresh_points.tsv (made by tools/sverif/fresh_points.py, mpmath).
Tests: tests/sverif.rs. `cargo test --offline --test sverif`: 43 passed, 1 ignored (F3); recheck evidence below.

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
| D1.5 | partial | T recheck: fresh eval compiles eight functions for f32/f64; gate fixture suites cover other APIs, but total-spectrum f32 value evidence is incomplete (F2) |
| D1.6 | yes | G recheck: src/lib.rs root exports include every PLAN release-0.1 function; extension items are public through their declared modules |
| D1.7 | yes | G: `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.8 | no | G recheck: extension specs and public functions exist, but PLAN Later still lists them; same scope drift as D6.5 (F2) |
| D1.9 | yes | G recheck: formulas.py free_s/piecewise_s correspond to expm; modes to eigh; piecewise/spectrum to lsim; transient ODEs to solve_ivp; PLAN route X describes these references |
| D1.10 | yes | G recheck: cargo tree --offline --locked -e normal,dev shows only libm 0.2.16; Cargo.toml and src/lib.rs confirm std default, no_std switch, licence and forbid(unsafe_code) |
| D1.11 | yes | G recheck: scanning production source before cfg(test) finds no Vec, Box, String or alloc:: tokens |
| D2.1 | partial | T recheck: SVERIF constructor checks pass; tests/system.rs fixture replay covers both constructors and queries in f32/f64; requested ten fresh constructor points not supplied (F2) |
| D2.2 | partial | T recheck: 14 fresh free-response rows pass both types and scipy parity; requested ten points per damping ratio, including zeta=1e4, not supplied (F2) |
| D2.3 | partial | T recheck: six fresh harmonic rows pass both types; requested ten points not supplied (F2) |
| D2.4 | partial | T recheck: five fresh resonance rows pass both types; requested ten points and independent maximum scan not supplied (F2) |
| D2.5 | partial | T recheck: pulse superposition tests pass; fresh generator covers step only, not ten independent points per pulse (F2) |
| D2.6 | partial | T recheck: d2_6_newmark_equals_its_recurrence passes; five fresh independent route-O records still absent (F2) |
| D2.7 | partial | T recheck: d2_7_central_difference_start_value_and_recurrence passes; five fresh independent route-O records still absent (F2) |
| D2.8 | partial | T recheck: closed-form linear-load tests pass; existing tests/piecewise.rs replays O/X fixtures, but fresh lsim records not supplied (F2) |
| D2.9 | yes | T: d2_9_piecewise_peak_is_the_maximum_of_exact_u (value only) |
| D2.10 | partial | T recheck: spectrum identity test passes; existing spectrum fixture replay passes, but five fresh independent route-O records absent (F2) |
| D2.11 | partial | T recheck: four fresh rows for each Rayleigh helper pass both types; requested ten points per function not supplied (F2) |
| D2.12 | partial | T recheck: four fresh rows per damping estimator pass both types; requested ten points per function not supplied (F2) |
| D2.13 | partial | T recheck: 24 fresh-system residual/normalization checks pass; independent fresh scipy eigh comparison absent (F2) |
| D2.14 | yes | T: d2_14_modes_work_length (3 n n accepted, one less gives InvalidInput `work`) |
| D2.15 | partial | T recheck: participation/completeness passes; requested ten fresh route-O points absent (F2) |
| D2.16 | partial | T recheck: formula/property checks pass; requested ten fresh route-O points per function absent (F2) |
| D2.17 | partial | T recheck: 45 rows/eight functions replay in both types; regenerated oracle digits identical, scipy free-response gap/scale <= 7.70253518e-16; full fresh per-function/spec-bound audit absent (F2) |
| D2.18 | partial | T recheck: extension replay tests run in gate; tests/spectrum_total.rs only checks fixture presence plus one f64 property; full fresh-point audit absent (F2) |
| D3.1 | partial | T recheck: both SVERIF range-end tests pass; full 20-spec range matrix not supplied (F2) |
| D3.2 | no | T: d3_2_special_values_never_panic_or_give_nan (0, -1, NaN, inf, -inf, subnormal, f64::MAX in each slot of 9 scalar functions). F3: `harmonic_response(f64::MAX, 0.5)` and `cqc_correlation(f64::MAX, 0.5)` return Ok with NaN; test huge_finite_inputs_have_no_nan (ignored) |
| D3.3 | partial | T recheck: both NaN tests pass for their named functions; this is not a complete public-API input matrix (F2) |
| D3.4 | yes | T: first_bad_argument_is_named |
| D3.5 | yes | T: central_difference_stability_boundary |
| D3.6 | yes | T: d3_6_modes_names_the_first_bad_column (column 0, 1, n-1; zero and negative pivot) |
| D3.7 | partial | T recheck: 300 random systems converge; requested 1000-system/scipy count not supplied; no modes NotConverged witness (F2) |
| D3.8 | yes | T: d3_8_each_error_variant_is_reachable (InvalidInput, Unstable, NotPositiveDefinite from `modes`, NotConverged from `spectrum::yield_strength_for_ductility` with a zero record) |
| D3.9 | partial | T recheck: critical-damping neighbour property passes; independent fresh O comparison at specified offsets remains absent (F2) |
| D3.10 | yes | T: time_zero_returns_initial_state_exactly |
| D3.11 | yes | T: zero_damping_resonance_is_an_error |
| D3.12 | partial | T recheck: SVERIF tests newmark; piecewise.rs also tests one sample; complete time-history API matrix remains absent (F2) |
| D3.13 | partial | T recheck: SVERIF tests newmark bad-out/empty-p preservation; complete time-history API error/write matrix remains absent (F2) |
| D3.14 | partial | T recheck: f32 SRSS extreme scaling passes; corresponding extreme CQC result not checked here (F2) |
| D3.15 | S | SKIPPED after recheck: existing piecewise replay/property tests do not supply independent O points at omega dt = 1e-8 and 1e8 near critical damping (F2) |
| D3.16 | partial | T recheck: tests/spectrum.rs fixture replay covers endpoint periods; independent fresh O at T=dt not supplied (F2) |
| D3.17 | yes | T: d3_17_modes_n1_and_repeated_frequencies |
| D3.18 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities (sign rule in every mode) |
| D3.19 | yes | T: damping_helpers_reject_bad_inputs |
| D3.20 | yes | F1 closed: subnormal_omega_is_rejected (f64/f32); constructors_at_the_ends passes |
| D4.1 to D4.21 | partial | Individual rows below distinguish proven properties from remaining F2 gaps |
| D4.1 | yes | T: d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped |
| D4.2 | yes | T: d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped |
| D4.3 | partial | T recheck: harmonic limit and peak-location property passes; independent route-O scan remains absent (F2) |
| D4.4 | partial | T recheck: step overshoot/limit property passes; independent fresh route-O comparison remains absent (F2) |
| D4.5 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities |
| D4.6 | yes | T: d4_6_mass_and_stiffness_scaling |
| D4.7 | yes | T: d2_15_d4_7_participation_and_completeness |
| D4.8 | yes | T: d4_8_damping_round_trips |
| D4.9 | partial | T recheck: half-power property passes via crate calls; requested independent route-X scan remains absent (F2) |
| D4.10 | yes | T: d2_16_d4_10_d4_11_srss_cqc_correlation |
| D4.11 | no | G/T recheck: order/scaling tests pass, but independent sign flips change CQC cross terms in the specified quadratic form; the literal DoD sign-invariance claim is false (F2, owner clarification needed) |
| D4.12 | yes | T: d4_12_linearity_of_the_time_history_functions (newmark, piecewise_exact, central_difference: scale and superposition) |
| D4.13 | yes | T: d4_13_methods_agree_and_newmark_is_second_order (error ratio 3.5 to 4.5; the gap of newmark and piecewise_exact falls; "central difference = newmark with beta = 0" not checked, newmark rejects beta = 0) |
| D4.14 | yes | T: d4_14_newmark_average_acceleration_is_stable_and_central_difference_is_not (central difference gives Unstable) |
| D4.15 | partial | T recheck: tests/spectrum.rs::short_period_psa_near_peak_ground_acceleration passes; harmonic-record comparison absent (F2); SD tends to zero as stiffness grows |
| D4.16 | partial | T recheck: negated-record/peak tests in spectrum.rs and piecewise.rs pass; independent post-pulse/free-state comparison absent (F2) |
| D4.17 | partial | T recheck: tests/energy.rs::replay_all_rows and balance_error_shrinks_about_four_times_when_dt_halves pass; balance converges with dt, not exact at each time (F2) |
| D4.18 | partial | T recheck: tests/ductility.rs::oracle_rows_f64_and_f32 replays O values and inverse-demand checks; full strength-monotonicity property absent (F2) |
| D4.19 | yes | T recheck: tests/elastoplastic.rs::elastic_limits_match_linear_newmark and reversed_cycles_dissipate_and_obey_equilibrium pass |
| D4.20 | yes | T recheck: tests/newmark_mdof.rs::scalar_equivalence, rayleigh_modal_history and tests/damping_matrix.rs::oracle_rows_and_properties pass |
| D4.21 | partial | T recheck: tests/spectrum_total.rs::undamped_total_acceleration_matches_pseudo_acceleration and tests/pulse_shapes.rs::properties pass; full half-sine superposition remains unproved (F2) |
| D5.1 | yes | follow-up: C header contains numeric twins and both count helpers; binding inventory below |
| D5.2 | partial | T recheck: C smoke checks names for kinds 0-7 and encoded null-pointer; replay still covers actual errors only 1-3, not public-call reachability of all codes (F2) |
| D5.3 | partial | follow-up: replay checks codes/details for kinds 1–3; no NotConverged replay |
| D5.4 | partial | T recheck: C smoke/thread tests check null pointers; panic capture visible at boundary but no forced-panic replay (F2) |
| D5.5 | partial | follow-up: original C API replays core bits; extension C exports not in C replay; five short rows/type skipped |
| D5.6 | partial | follow-up: 38 operations exposed for both types; generic call replayed, only three convenience members replayed |
| D5.7 | partial | follow-up: STATUS matches required constants; only OK and native kinds 1–3 replayed |
| D5.8 | S | follow-up: fixture transport parity checked; five fresh oracle points/function not supplied |
| D5.9 | yes | follow-up: pure Go API/replay adapters cover f32/f64 operations; helpers are counts |
| D5.10 | yes | follow-up: go/errors.go and go/dynamics_test.go::TestErrors cover four typed errors and errors.Is; NotConverged is synthetic there |
| D5.11 | partial | follow-up: Go fixture replays read; total-spectrum f32 value replay and fresh comparisons missing |
| D5.12 | no | follow-up: cgo exposes original API only; 17 extension operations absent (16 numerical functions and the MDOF work helper); original fixtures replay both types |
| D5.13 | yes | follow-up: 38 Python numerical operations have public twins; seven native exception classes exported |
| D5.14 | no | follow-up: 21 base functions lack .pyi declarations; actual precision uses _f32 suffix, not precision keyword |
| D5.15 | partial | follow-up: 38 public Python twins replay native bits; fresh independent points not supplied |
| D5.16 | yes | follow-up: six surfaces present, including Perl; absent surfaces not counted as findings |
| D5.17 | no | follow-up: names/order differ across public surfaces; adapter examples and preserved layouts below |
| D6.1 | no | follow-up: heading checker passes; per-item units/ranges/citations/f32 gaps inventoried below |
| D6.2 | no | follow-up: all 43 public functions/methods lack the specified calculation-policy sentence |
| D6.3 | no | follow-up: 42 function examples plus two crate examples pass; newmark_mdof_work_len has prose only; other items lack examples |
| D6.4 | yes | G recheck: all spec citation blocks retain read:none with missing or reference-value-only locators; no fabricated page/equation locator found |
| D6.5 | no | follow-up: existing scope drift: extension APIs and bindings remain in Later or omitted from scope summaries |
| D6.6 | partial | follow-up: all four error conditions documented; NotPositiveDefinite omits effective-stiffness failures |
| D6.7 | yes | follow-up: src/lib.rs:21 states consistent units, radians and omega in radians per time |
| D7.1 | yes | G recheck: base fixture headers name oracle generator/mpmath; formulas.py imports only mpmath, mirror.py only numpy; MANIFEST matches, no crate-produced fixture route |
| D7.2 | yes | follow-up: python3 -I tools/check_fixtures.py: six files match MANIFEST |
| D7.3 | partial | G recheck: base fixture success-row k values are powers of two from 16 to 4096; complete test/spec bound audit remains absent (F2) |
| D7.4 | yes | the only `#[ignore]` of tests/sverif.rs has a reason string; no `#[allow]` was added |
| D7.5 | partial | follow-up: binding function/type/error gaps mapped below; global core per-error audit remains open |
| D7.6 | partial | follow-up: binding replay closures compare values/errors, not success alone; total-spectrum Go f32 only counts rows |
| D7.7 | partial | G recheck: docs/mutants/2-spectrum.md still says 25 uncaught, verified killed pending, zero equivalents; other committed summaries retain incomplete sweeps (F2) |
| D7.8 | yes | follow-up: unchanged tools/gate.sh exited 0; final line GATE GREEN; run-local temp/cache paths below |

## Findings

- F1, CLOSED (was grade C), D3.20: `subnormal_omega_is_rejected` passes for f64 and f32; `constructors_at_the_ends` passes. `Sdof::new` now returns `InvalidInput` naming `omega` for subnormal omega. The regression was already enabled by the fix row.
- F2, OPEN, grade B: all remaining S, partial and no entries other than D3.2 in the table. FIX-2 added useful property checks; FIX-3 inventoried binding/doc gaps. Neither supplies the complete independent fresh-point, binding/error, documentation or mutation evidence of the DoD. Recheck commands and the surviving limits are below. Follow-ups R2-2 through R2-6 divide this work.
- F3, OPEN, grade C, D3.2: `huge_finite_inputs_have_no_nan` still fails when explicitly run with `--ignored --exact`. Its diagnostic now shows both results: harmonic `[0, pi/2, 0, 0, NaN]` and correlation `[NaN]`. The test keeps its ignore reason naming F3; numerical code is unchanged. Follow-up R2-1.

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
