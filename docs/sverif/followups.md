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
