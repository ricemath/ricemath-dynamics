KEY_TAIL: SVERIF-FIX-R2-1-HARMONIC-MODAL
TITLE: Dynamics SVERIF R2: keep huge harmonic and correlation inputs finite
SIZE: m
DEPENDS_ON: none
TEXT: F3, grade C, D3.2. Both harmonic_response(f64::MAX, 0.5) and cqc_correlation(f64::MAX, 0.5) still return NaN. Enable huge_finite_inputs_have_no_nan in tests/sverif.rs after fixing the numerical guard or stable evaluation. Preserve valid finite results and argument-order errors.
Files it may change: src/harmonic.rs, src/modal.rs, spec/harmonic.yaml, spec/modal.yaml, tests/sverif.rs, tests/harmonic.rs, tests/modal.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the two F3 inputs, when huge_finite_inputs_have_no_nan in tests/sverif.rs runs without ignore, then both calls return finite values or a documented Error, never Ok with NaN.
2. Given huge finite inputs in both precisions and ordinary resonance/correlation cases, when tests/harmonic.rs and tests/modal.rs run, then guards name the correct argument and oracle rows retain their bounds.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-EVIDENCE
TITLE: Dynamics SVERIF R2: complete independent core and extension verification
SIZE: m
DEPENDS_ON: none
TEXT: F2 core part: remaining partial/S entries in D2, D3 and D4, plus D7.3 and core D7.5-D7.7. Start with D3.15, D3.16 and the missing numerical spectrum_total replay. Add independent O/X evidence, not only comparisons between crate calls; report uncovered functions/types/errors and unresolved mutation records truthfully. No current ignored test belongs to this tests-only row; F3 stays with R2-1. Keep new tests below five seconds. If writing exceeds 40 minutes, stop at a useful boundary and request a dependent continuation with the exact remaining statements.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given small/large omega dt near critical damping and periods 0.02, 10 and dt, when tests/sverif.rs replays generated independent values, then D3.15/D3.16 report measured error against each spec bound for both types.
2. Given both total-spectrum precisions, when numerical generated rows run in tests/sverif.rs, then assertions compare output values to independent references rather than fixture presence.
3. Given remaining partial D2-D4 checks and D7 bounds/errors/mutants, when docs/sverif/report.md is updated after tests/sverif.rs runs, then each claim has named numerical evidence or an explicit remaining gap and continuation requirement; no missing route is called yes.

KEY_TAIL: SVERIF-FIX-R2-3-C-WASM-REPLAY
TITLE: Dynamics SVERIF R2: extend C and Wasm boundary evidence
SIZE: m
DEPENDS_ON: none
TEXT: F2 binding part D5.2-D5.8 and D7.5-D7.6: C extension replay, real NotConverged detail, Wasm convenience members, fresh independent values and reachable transport errors remain incomplete. The C smoke test already checks all kind names and null outputs; retain that evidence. No ignored SVERIF test is enabled here. Do not force an unsafe panic from C or manufacture an unreachable status as if it were a public-call result.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given extension calls and a public strength-search NotConverged input, when capi/tests/replay.rs runs, then both precisions compare numerical values and complete error detail, with every omitted operation listed.
2. Given the 38 Wasm convenience members, when wasm/tests/replay.mjs runs, then each member is called and checked against its generic/native result; reachable malformed-call codes are asserted.
3. Given independent fresh O values, when the C/Wasm replay tests run, then five points per covered numerical operation meet the documented bound and missing operations remain explicitly open.

KEY_TAIL: SVERIF-FIX-R2-4-GO-PARITY
TITLE: Dynamics SVERIF R2: cover Go total spectrum and extend cgo parity
SIZE: m
DEPENDS_ON: none
TEXT: F2, D5.11-D5.12 and Go D7.5-D7.6. Pure Go counts the total-spectrum f32 fixture without evaluating it; cgo lacks 16 extension numerical operations and the MDOF workspace helper. Add value checks and the absent C adapters without changing the pure-Go formulas. No ignored SVERIF test is enabled here. Stop at a useful adapter boundary with specific dependent continuation requirements if writing exceeds 40 minutes.
Files it may change: go/.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given total-spectrum f32 fixture rows, when go/spectrum_test.go runs, then ResponseSpectrumTotal[float32] values are evaluated and compared to their route bounds.
2. Given the extension API inventory, when go/cgo/dynamicscgo_test.go runs, then all 17 missing adapters exist and both numerical precisions compare to core/C references with matching error fields.
3. Given fresh independent points and NotConverged inputs, when the Go replay tests run, then numerical bounds and typed errors are asserted; no require or go.sum is introduced.

KEY_TAIL: SVERIF-FIX-R2-5-PYTHON-TYPES
TITLE: Dynamics SVERIF R2: complete Python declarations and independent replay
SIZE: m
DEPENDS_ON: none
TEXT: F2, D5.14-D5.15 and Python D7.5-D7.6. The stub declares 17 of 38 base functions; 21 declarations and their f32 aliases are absent. Retain the actual _f32 convention and flat buffers. No ignored SVERIF test is enabled here.
Files it may change: python/.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public factory-table operation, when python/tests/test_replay.py and a declaration inventory run, then base/f32 names, argument order and return layouts match __init__.pyi without missing declarations.
2. Given independent fresh values and a real NotConverged input, when python/tests/test_replay.py runs, then both precisions meet their bounds and exception payloads identify the native error.

KEY_TAIL: SVERIF-FIX-R2-6-PUBLIC-DOCS
TITLE: Dynamics SVERIF R2: reconcile public documentation and verification limits
SIZE: m
DEPENDS_ON: none
TEXT: F2 documentation part D1.8, D5.17, D6.1-D6.3, D6.5-D6.6. Follow the existing per-item inventory, document adapter conventions and keep unread citations honest. D6.2 requests a calculation policy not established by PLAN; do not adopt a different arithmetic policy to satisfy wording. The task plan is immutable: record its stale Later entries for owner reconciliation. Preserve the Perl/error-replay and mutation gaps in the report until numerical evidence closes them. No ignored test is enabled here.
Files it may change: src/ rustdoc comments only, README.md, docs/sverif/report.md, docs/c-api.md, docs/wasm.md, docs/go.md, docs/python.md, docs/perl.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public-item gap inventory, when cargo test --doc and tests/fn_docs.rs run, then added units/ranges/examples compile and unread sources have no invented locator; numerical code is unchanged.
2. Given existing adapter names/order, when binding guides and docs/sverif/report.md are read, then layouts and conventions are accurate and literal D5.17 differences are recorded rather than silently renamed.
3. Given the shipped extension API and immutable plan, when README.md and crate docs are compared with public signatures, then actual scope is stated and the remaining owner decisions on PLAN/D6.2 and the D4.11/D4.13/D4.15 contract differences are explicit.
