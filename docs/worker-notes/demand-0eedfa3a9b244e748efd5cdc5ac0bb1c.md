Plan: read src/uncertain.rs API and capi/src; add uncertain C header + _u/_propagate exports; tests in capi/tests.
- 2026-12-23T17:19:09Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-0eedfa3a9b244e748efd5cdc5ac0bb1c.md.
- 2026-12-23T17:20:09Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-0eedfa3a9b244e748efd5cdc5ac0bb1c.md.
Added capi/src/uncertain.rs (13 fns, _u and _propagate, both precisions); next: build, header, tests, gate.sh names check, docs.
Done: C layer, header, C/C++ tests (capi/tests/uncertain_c.rs), docs, gate.sh, release workflow. Left: 5 Sdof _u (no Rust _u exists), jump test (no jump function in scope).
