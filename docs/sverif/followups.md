KEY_TAIL: SVERIF-FIX-1-SDOF-SUBNORMAL-OMEGA
TITLE: Dynamics SVERIF fix 1: decide and fix the subnormal omega of Sdof::new
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md (statement D3.20). Sdof::new accepts a subnormal omega; docs/sverif/dod.md says it returns InvalidInput naming omega, and spec/system.yaml says omega is finite and > 0. Make the spec, the code and the dod agree, then turn on the ignored test subnormal_omega_is_rejected in tests/sverif.rs. Files it may change: src/system.rs, spec/system.yaml, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given omega = f64::MIN_POSITIVE / 2 and zeta = 0.1, when Sdof::new runs, then it returns InvalidInput naming omega.
2. Given omega = 2 and zeta = 0 or 1e4, when Sdof::new runs, then it returns Ok.
3. Given the head, when `cargo test --offline --test sverif -- --ignored` runs, then no test is ignored for F1 and all sverif tests pass.

KEY_TAIL: SVERIF-FIX-2-SKIPPED-CHECKS
TITLE: Dynamics SVERIF fix 2: write the checks that SVERIF-2 skipped
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. The statements marked SKIPPED (D2.5 to D2.10, D2.13 to D2.16, D3.1 to D3.3, D3.6 to D3.9, D4.1 to D4.14) had no test. Add tests for them in tests/sverif.rs and update the table in docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pulse, piecewise, spectrum and modes functions, when the fresh points are replayed, then each is within the route bound.
2. Given each Error variant, when a public call raises it, then a test names the variant.
3. Given the energy, decay and linearity properties of D4, when they are tested, then each test checks a value.

KEY_TAIL: SVERIF-FIX-3-BINDINGS-AND-DOCS
TITLE: Dynamics SVERIF fix 3: check the binding surfaces and the docs of the base
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md (statements D5.1 to D5.17, D6.1 to D6.7, D7.1 to D7.8 are SKIPPED). Read each replay test of the binding surfaces present on the base, run `python3 -I tools/lint/check_fn_docs.py`, and name any function or error variant a replay test does not cover. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding surface on the base, when its replay test is read, then each function and error variant is named as covered or not.
2. Given the public items, when their docs are read, then each missing unit, range, citation or f32 rule is listed.
