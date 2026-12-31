KEY_TAIL: SVERIF-FIX-R4-2-CORE-FRESH-POINTS
TITLE: Dynamics SVERIF R4: remaining core fresh points and oracle replay
SIZE: m
DEPENDS_ON: none
TEXT: F2, D2.1, D2.5 (half-sine and triangular pulses), D2.6-D2.8, D2.13-D2.18, D3.1, D3.3, D3.7, D3.9, D4.15-D4.18, D4.21. No ignored test. Add ten fresh independent points per remaining function in both precisions, and run `tools/sverif/fresh_points.py --check-existing --upstream-src .` with the approved oracle interpreter; record the result.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given ten fresh oracle points per remaining core function, when tests/sverif.rs replays them in f32 and f64, then each value is within its spec bound.
2. Given the approved oracle interpreter, when fresh_points.py runs with --check-existing, then it exits 0.
3. Given 1000 random systems, when tests/sverif.rs runs modes and compares with scipy eigh values, then each converges and agrees within its bound.

KEY_TAIL: SVERIF-FIX-R4-3-BINDING-EVIDENCE
TITLE: Dynamics SVERIF R4: binding error codes and fresh points
SIZE: m
DEPENDS_ON: none
TEXT: F2, D5.2, D5.4-D5.8, D5.11, D5.15. No ignored test. Replay every public error code through each binding, a forced-panic capture, the generic and convenience Wasm calls, and five fresh points per function in C, Wasm, Go and Python.
Files it may change: capi/tests/, wasm/tests/replay.mjs, go/, python/tests/, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public error kind, when the C, Wasm, Go and Python replays run, then each reaches the code from a public call and matches the Rust error.
2. Given five fresh oracle points per function, when each binding replay runs in f32 and f64, then each value is within its bound.

KEY_TAIL: SVERIF-FIX-R4-4-BOUNDS-AND-MUTANTS
TITLE: Dynamics SVERIF R4: spec-scaled bounds, edges and spectrum mutants
SIZE: m
DEPENDS_ON: none
TEXT: F2, D1.5, D3.12, D3.13, D7.3, D7.5-D7.7. No ignored test. Add the extension edge matrix, spec-scaled bounds in place of fixed absolute bounds, a Go f32 value replay, and a mutation rerun of src/spectrum.rs that names each of the 25 survivors.
Files it may change: tests/sverif.rs, tests/mutants_2_spectrum.rs, docs/mutants/2-spectrum.md, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each extension time-history function, when tests/sverif.rs runs one-sample, empty and short-output cases in both types, then the result and buffers match the spec.
2. Given the 25 spectrum survivors, when docs/mutants/2-spectrum.md is read, then each has a location and a killing test or an equivalence reason.
3. Given the total spectrum tests, when their bounds are read, then each bound is scaled from the spec.

KEY_TAIL: SVERIF-FIX-R4-5-OWNER-CONTRACT-DOCS
TITLE: Dynamics SVERIF R4: owner contract decisions and documentation
SIZE: m
DEPENDS_ON: none
TEXT: F2, D1.8, D4.11, D5.14, D5.17, D6.1-D6.3, D6.5. No ignored test. Apply the owner decisions on PLAN scope, CQC sign invariance, the Python precision keyword, surface names and the calculation-policy sentence; add the missing item examples and citations.
Files it may change: src/ rustdoc comments only, README.md, docs/, tests/fn_docs.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the owner reconciliation list, when docs/sverif/report.md is read, then each item has a decision and its evidence.
2. Given each public function, when tests/fn_docs.rs runs, then each has the calculation-policy sentence and an example.

KEY_TAIL: SVERIF-FIX-R5-1-SDOF-UNCERTAIN-SPEC
TITLE: Dynamics SVERIF R5: spec items for the ten Sdof uncertainty methods
SIZE: m
DEPENDS_ON: none
TEXT: F5, D1.12. Add `new_u`, `new_propagate`, `from_period_u`, `from_period_propagate`, `from_mass_stiffness_u`, `from_mass_stiffness_propagate`, `period_u`, `period_propagate`, `damped_omega_u` and `damped_omega_propagate` to `items` of spec/system.yaml with their signatures, as spec/damping.yaml does. No ignored test turns on this finding.
Files it may change: spec/system.yaml, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given spec/system.yaml, when each of the ten method names is searched, then each is in `items` with its signature.
2. Given the head, when `python3 tools/check_specs.py` runs, then it exits 0.

KEY_TAIL: SVERIF-FIX-R5-2-NEW-FAMILY-CHECKS
TITLE: Dynamics SVERIF R5: fresh points and edges of the remaining uncertainty forms
SIZE: m
DEPENDS_ON: none
TEXT: D2.19, D2.21 to D2.24, D3.22, D3.24, D3.25, D4.22 to D4.24, D4.26, D5.18, D5.19, D6.8, D6.9 (SKIPPED in recheck 4, no ignored test). Add fresh points to tools/sverif/fresh_points.py `unc_rows` and replay tests in tests/sverif.rs for the Sdof constructors, the four pulse forms, resonance_peak, rayleigh_coefficients and cqc_correlation_batch; test the gradient, zero std_dev, correlation, bad value and extreme input edges for every family; check the bindings and the docs of the 39 names. The file may hold at most 400 data rows.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh mpmath points for each remaining family, when tests/sverif.rs replays them in f32 and f64, then each value and sigma is within its bound.
2. Given each family, when a bad std_dev, a bad value and the largest finite value are passed, then the call gives the stated error or a non-NaN result.
3. Given each `_propagate` form, when its gradient is compared with a central difference of the plain function, then they agree.
4. Given the 39 names, when the C, Wasm, Go and Python export lists are compared, then each name is exported or the spec says why not.

## Open-finding repair ledger (2026-12-31)

This ledger supersedes historical status claims only for the evidence stated here. It does not assign a grade. Planned follow-up definitions above are unchanged. F5 is repaired; F2 remains open for the rows labelled open below. F1, F3 and F4 were already repaired on the input head. No ignored test remains.

New numerical repair: covariance scales each gradient by its standard deviation before pair products. The old identity-correlation route could overflow despite a finite sigma. `tests/sverif.rs::identity_correlation_scales_large_gradients_before_products` fails with the old expression and passes with the repair.

| Finding / statement | Disposition | Proof or remaining requirement |
|---|---|---|
| F5 | repaired | Ten uncertainty methods and all five plain methods are listed in spec/system.yaml. The checker now scans indented impl methods; both system regression tests failed before these repairs. |
| F2 | open | The individual statements below distinguish repaired evidence gaps, owner constraints and proof still to write. No overall closure is claimed. |
| D1.5 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: independent_total_spectrum_values_f32/f64 now assert numerical values; remaining API-wide precision audit is recorded below. |
| D1.8 | open | Cannot change immutable PLAN.md in this task. The shipped extension scope and historical Later list require owner reconciliation; do not remove working APIs to match stale prose. |
| D2.1 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: SVERIF constructor checks pass; tests/system.rs fixture replay covers both constructors and queries in f32/f64; requested ten fresh constructor points not supplied (F2) |
| D2.2 | open | Ten points per existing damping group pass, including 1e4, but the exact DoD offsets 1-2^-40 and 1+1e-9 still need precision-specific independent rows. Existing f32-exact neighbours are different inputs. |
| D2.3 | repaired | tests/sverif.rs::fresh_points_ten_per_function, ::fresh_points_f32 and ::fresh_points_f64 pass; ten harmonic rows already exist on the input head. |
| D2.4 | repaired | tests/sverif.rs::fresh_points_ten_per_function and ::independent_scans_f32/f64 pass; ten peak points and an independent scan already exist on the input head. |
| D2.5 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: pulse superposition tests pass; fresh generator covers step only, not ten independent points per pulse (F2) |
| D2.6 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: d2_6_newmark_equals_its_recurrence passes; five fresh independent route-O records still absent (F2) |
| D2.7 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: d2_7_central_difference_start_value_and_recurrence passes; five fresh independent route-O records still absent (F2) |
| D2.8 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: closed-form linear-load tests pass; existing tests/piecewise.rs replays O/X fixtures, but fresh lsim records not supplied (F2) |
| D2.11 | repaired | tests/sverif.rs::fresh_points_ten_per_function and ::fresh_points_f32/f64 pass; ten points per Rayleigh helper already exist on the input head. |
| D2.12 | repaired | tests/sverif.rs::fresh_points_ten_per_function and ::fresh_points_f32/f64 pass; ten points per estimator already exist on the input head. |
| D2.13 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: 24 fresh-system residual/normalization checks pass; independent fresh scipy eigh comparison absent (F2) |
| D2.15 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: participation/completeness passes; requested ten fresh route-O points absent (F2) |
| D2.16 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: formula/property checks pass; requested ten fresh route-O points per function absent (F2) |
| D2.17 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: 198 new precision-specific core rows pass independent O/X replay with measured per-function bound ratios below; remaining fresh-count and bound gaps are enumerated below. |
| D2.18 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: independent_total_spectrum_values_f32/f64 replay 45 numerical rows each; remaining extension fresh-point gaps are explicit below. |
| D3.1 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: both SVERIF range-end tests pass; full 20-spec range matrix not supplied (F2) |
| D3.3 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: both NaN tests pass for their named functions; this is not a complete public-API input matrix (F2) |
| D3.7 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: 300 random systems converge; requested 1000-system/scipy count not supplied; no modes NotConverged witness (F2) |
| D3.9 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: critical-damping neighbour property passes; independent fresh O comparison at specified offsets remains absent (F2) |
| D3.12 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: d3_12_d3_14_history_edges_and_cqc_both_types checks one-sample u/v/a and spare output for all three base time-history methods; extension matrix remains open. |
| D3.13 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: d3_12_d3_14_history_edges_and_cqc_both_types checks empty and short-output errors and unchanged buffers for all three base methods, both types; extensions remain open. |
| D3.14 | repaired | tests/sverif.rs::d3_14_omega_square_overflow_strict and ::d3_14_omega_square_overflow_both_types pass without ignore; already repaired on the input head, confirmed again here. |
| D4.1 to D4.21 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); Individual rows below distinguish proven properties from remaining F2 gaps |
| D4.3 | repaired | tests/sverif.rs::independent_scans_f32/f64 pass; an independent golden-section peak scan already exists on the input head. |
| D4.4 | repaired | tests/sverif.rs::independent_scans_f32/f64 pass; an independent grid/refined step-peak scan already exists on the input head. |
| D4.9 | repaired | tests/sverif.rs::independent_scans_f32/f64 pass; independent half-power bisection rows already exist on the input head. |
| D4.11 | open | Cannot make independent sign flips invariant while retaining the specified signed CQC quadratic form: cross terms change sign. Existing order/scaling checks remain valid; a contract decision is required before changing behavior or the criterion. |
| D4.15 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: tests/spectrum.rs::short_period_psa_near_peak_ground_acceleration passes; harmonic-record comparison absent (F2); SD tends to zero as stiffness grows |
| D4.16 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: negated-record/peak tests in spectrum.rs and piecewise.rs pass; independent post-pulse/free-state comparison absent (F2) |
| D4.17 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: tests/energy.rs::replay_all_rows and balance_error_shrinks_about_four_times_when_dt_halves pass; balance converges with dt, not exact at each time (F2) |
| D4.18 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: tests/ductility.rs::oracle_rows_f64_and_f32 replays O values and inverse-demand checks; full strength-monotonicity property absent (F2) |
| D4.21 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: tests/spectrum_total.rs::undamped_total_acceleration_matches_pseudo_acceleration and tests/pulse_shapes.rs::properties pass; full half-sine superposition remains unproved (F2) |
| D5.2 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: C smoke checks names for kinds 0-7 and encoded null-pointer; replay still covers actual errors only 1-3, not public-call reachability of all codes (F2) |
| D5.4 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); T recheck: C smoke/thread tests check null pointers; panic capture visible at boundary but no forced-panic replay (F2) |
| D5.5 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R3-2 recheck: capi/tests/replay.rs::extension_boundary_f64/_f32 compare the 16 extension C exports with core bits; five short rows/type still skipped (F2) |
| D5.6 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); follow-up: 38 operations exposed for both types; generic call replayed, only three convenience members replayed |
| D5.7 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); follow-up: STATUS matches required constants; only OK and native kinds 1–3 replayed |
| D5.8 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); Recheck 3 (was S): wasm/tests/replay.mjs replays at least five fresh O rows of tests/sverif/generated/fresh_points.tsv for free_response, harmonic_response and resonance_peak in f64 and f32 (bound 64 eps scale + min normal); the other Wasm functions have no fresh points (F2) |
| D5.11 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R3-2 recheck: go/cgo TestExtensionFixtureAgreement replays spectrum_total in f32 and f64; TestExtensionIndependentPointsAndNotConverged adds fresh FRF and step points; ten fresh points per function still absent (F2) |
| D5.14 | open | The shipped Python API selects precision by the _f32 suffix. Replacing or extending that public contract to satisfy an audit keyword requires an owner contract decision; do not claim a precision keyword exists. |
| D5.15 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); follow-up: 38 public Python twins replay native bits; fresh independent points not supplied |
| D5.17 | open | Existing bindings use distinct naming conventions. No rename is authorized; output-layout evidence does not prove literal argument-name equality. |
| D6.1 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: follow-up: heading checker passes; per-item units/ranges/citations/f32 gaps inventoried below |
| D6.2 | open | No adopted per-function calculation-policy decision is supplied. Do not introduce arithmetic-policy promises merely to satisfy the audit wording. |
| D6.3 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: follow-up: 42 function examples plus two crate examples pass; newmark_mdof_work_len has prose only; other items lack examples |
| D6.5 | open | Cannot change immutable PLAN.md in this task. Scope reconciliation remains an owner action; docs must not claim the historical plan agrees. |
| D6.6 | repaired | src/error.rs already documents both the mass matrix and the effective stiffness K + 2C/dt + 4M/dt² for NotPositiveDefinite. cargo test --offline --locked -j 2 --doc: 90 passed. |
| D7.3 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: new core rows use per-value powers-of-two k >=16 derived from numpy mirror by the existing 4x rule; other test/spec tolerance gaps remain explicit below. |
| D7.5 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R3-4: per-error outcome of each omega-square overflow call is listed in the R3-4 section. R2-2: core function/type/error evidence map and remaining per-error/precision gaps below; total-spectrum InvalidInput names and buffer preservation now tested in both types. |
| D7.6 | open | Proof still to write in this repository; this run does not close this statement. Retained requirement: recheck 4: was partial, so not fully proved (F2); R2-2: total spectra now have independent numerical assertions in both Rust types; existing presence-only test and Go f32 count-only replay remain identified gaps. |
| D7.7 | open | Cannot identify the 25 historical spectrum survivors from a count alone. A cargo-mutants run producing indexed outcomes is needed; no logfile is read and no equivalent survivor is invented. |
| D1.12 | repaired | tests/system.rs::system_spec_lists_uncertainty_methods and ::spec_checker_includes_public_methods; python3 -I tools/check_specs.py: 21 implemented specs, 90 items. Both regression tests failed before the repair. |
| D2.19 | repaired | tests/sverif.rs::d2_20_propagate_forms_match_mpmath_f32/f64 now include all three constructors; one new independent point per constructor, value and sigma of both outputs. |
| D2.21 | repaired | tests/batch.rs::fixture_rows_match_scalar and ::lane_counts_and_bad_lane_f32/f64 compare numerical values in both types, including CQC, not just counts. |
| D2.22 | repaired | tests/sverif.rs::d2_20_propagate_forms_match_mpmath_f32/f64 now include all four pulse forms; shape oracles use Duhamel quadrature and mp.diff, independently of the Rust closed forms. One added point per missing family; broader branch coverage is in tests/uncertain_pulse.rs. |
| D2.23 | repaired | tests/sverif.rs::d2_20_propagate_forms_match_mpmath_f32/f64 now include resonance_peak value and sigma of both outputs, plus existing harmonic rows. |
| D2.24 | repaired | tests/sverif.rs::d2_20_propagate_forms_match_mpmath_f32/f64 now include rayleigh_coefficients value and sigma of both outputs. |
| D3.22 | repaired | tests/sverif.rs::every_uncertainty_family_contract_f32/f64 check NaN, infinity, negative and zero inputs in every slot where the plain call rejects them, and compare the exact Plain error. |
| D3.24 | repaired | tests/sverif.rs::every_uncertainty_family_contract_f32/f64 check largest finite, smallest normal and smallest subnormal values in each input slot: errors or non-NaN available outputs. |
| D3.25 | open | Existing free-response, pulse and resonance seam tests pass, but the full family/seam inventory is not independently compared here. Continue with damped_omega and every documented corner/unavailable branch, retaining conservative sigma and warnings. |
| D4.22 | repaired | tests/sverif.rs::every_uncertainty_family_contract_f32/f64 check every gradient of all 18 families against central differences at h and h/2. Bound: eight times their truncation estimate plus 64 eps times sampled value scale / h. |
| D4.23 | repaired | tests/sverif.rs::every_uncertainty_family_contract_f32/f64 compare plain-value bits and zero sigma for every output of all 18 families. |
| D4.24 | repaired | tests/sverif.rs::every_uncertainty_family_contract_f32/f64 compare identity and omitted correlation, and reject a non-unit diagonal, asymmetry and entries outside [-1,1] (latter two where dimension exceeds one). identity_correlation_scales_large_gradients_before_products fails with the original covariance multiplication order. |
| D4.26 | repaired | cargo test --offline --locked -j 2 --features simd --test batch -- --test-threads=1: 8 passed, including both::simd_has_the_bits_of_scalar, both::forced_scalar_passes_the_cases and both::edge_values_match_scalar. |
| D5.18 | repaired | tests/sverif.rs::every_uncertainty_family_contract_f32/f64 compare the entire measured and propagated outputs, including value/sigma bits and warnings, for all 18 families. |
| D5.19 | open | The system spec now records the existing binding convention, but an exhaustive checked mapping of all 39 names across C, Wasm, Go and Python remains unwritten. Do not equate a text search with an export test. |
| D6.8 | open | The 90 doctests pass; units/range/citation/f32 policy have not been checked per new item. A passing example count alone does not close this documentation audit. |
| D6.9 | open | Shared uncertainty docs state first-order covariance, warnings and unavailable outputs; an exhaustive per-function wording audit remains unwritten. |

Oracle reproduction: `python3 -I tools/sverif/fresh_points.py --extend-uncertainty --check-existing` passes (nine identical supplemental rows). It retains all 391 original rows byte for byte and generates nine new rows, reaching the 400-row cap. The supplemental header records Python 3.14.2, mpmath 1.3.0 and 60 digits; the actual Python version in that header is authoritative. Each previously missing family has one fresh point; no claim of ten points per missing core function is made.

The full `--check-existing --upstream-src .` check remains a separate requirement. The available mpmath/numpy/scipy versions are 1.3.0/2.3.5/1.16.3, different from the historical approved 1.4.1/2.5.5/1.18.1. Do not rewrite old rows or weaken equality to hide that difference. The supplemental-only check does not close the full regeneration requirement.

Continuation boundary: retain all source acceptance criteria above. Finish the remaining core/extension point counts and 1000-system scipy comparison; complete binding fresh/error/convenience replays and extension history-buffer cases; replace remaining unscaled bounds; audit all new docs/exports; consume structured spectrum mutation outcomes and map every survivor to a test or justified equivalence. Contract conflicts above require owner reconciliation, not invented decisions.

Full gate: deliberately not run in this session under the work-packet runtime rule. The factory must run tools/gate.sh and confirm exit 0 with GATE GREEN on its last line.
