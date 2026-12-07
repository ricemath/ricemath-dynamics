KEY_TAIL: SVERIF-FIX-R3-1-CORE-FRESH-POINTS
TITLE: Dynamics SVERIF R3: add fresh independent core points
SIZE: m
DEPENDS_ON: none
TEXT: F2, partial statements D2.1-D2.18, D3.1, D3.3, D3.7, D3.9, D4.3-D4.21. No ignored test is open. Add ten fresh independent points per function in both precisions and independent scans.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given ten fresh oracle points per core function, when tests/sverif.rs replays them in f32 and f64, then each value is within its spec bound.
2. Given the D4.3, D4.4 and D4.9 scans, when tests/sverif.rs runs, then an independent scan agrees with the crate call.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-REPLAY
TITLE: Dynamics SVERIF R3: complete C, Wasm, Go and Python replay
SIZE: m
DEPENDS_ON: none
TEXT: F2, D5.2-D5.8, D5.11, D5.12, D5.14, D5.15. Replay extension calls, NotConverged detail, fresh points and missing declarations.
Files it may change: capi/tests/, wasm/tests/replay.mjs, go/, python/, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a public NotConverged input, when each binding replay runs, then the code and detail match the Rust error.
2. Given the 17 extension operations, when the Go and Python tests run, then each is called and compared with the native bits.

KEY_TAIL: SVERIF-FIX-R3-3-PUBLIC-DOCS
TITLE: Dynamics SVERIF R3: finish public documentation items
SIZE: m
DEPENDS_ON: none
TEXT: F2, D1.8, D5.17, D6.1-D6.3, D6.5, D6.6. Add units, ranges, examples and the scope text for the extension API.
Files it may change: src/ rustdoc comments only, README.md, docs/, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the public-item gap inventory, when cargo test --doc and tests/fn_docs.rs run, then each item has units, range and example.
2. Given the shipped extension API, when README.md and PLAN scope text are compared, then they agree.

KEY_TAIL: SVERIF-FIX-R3-4-ERROR-AND-BOUNDS
TITLE: Dynamics SVERIF R3: close error, bound and mutant gaps
SIZE: m
DEPENDS_ON: none
TEXT: F2, D3.12-D3.14, D4.11, D7.3, D7.5-D7.7. Add omega-square overflow cases, per-error evidence and review of the surviving spectrum mutants.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given omega values whose square overflows, when tests/sverif.rs runs in both precisions, then the result is a documented Error or a finite value.
2. Given the surviving mutants, when the report is read, then each has a named test or an explicit remaining gap.
