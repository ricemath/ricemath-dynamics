Will inspect the existing C API work against the packet and repository plan.
Will repair only the authorized C API files and preserve the core implementation.
Will run focused C API tests, the required no_std build, and the project gate.
Confirmed the failing package/layout tests; added the workspace, manifest, exception sentence and delegating C boundary.
- 2026-12-02T09:03:58Z launcher: no commit for 60 s; 559 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-25e1de2ed6264d3fbf9695c0d1ec93bb.md.
Added both-precision bit comparisons for all 16 functions, argument/null error checks and layout/version checks; running focused tests.
Firmware no_std staticlib build passed; fixed Clippy documentation and constant-float test comparisons without lint exceptions.
Verified the scoped diff: only the requested manifest/lock/AGENTS changes, C API files and mandatory notes; all 16 export rows present, no new lint exceptions.
- 2026-12-02T09:07:37Z launcher: no commit for 60 s; 778 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-25e1de2ed6264d3fbf9695c0d1ec93bb.md.
- 2026-12-02T09:08:37Z launcher: no commit for 60 s; 838 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-25e1de2ed6264d3fbf9695c0d1ec93bb.md.
- 2026-12-02T09:09:45Z launcher: no commit for 60 s; 906 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-25e1de2ed6264d3fbf9695c0d1ec93bb.md.
- 2026-12-02T09:10:46Z launcher: no commit for 60 s; 967 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-25e1de2ed6264d3fbf9695c0d1ec93bb.md.
- 2026-12-02T09:11:48Z launcher: no commit for 61 s; 1029 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, capi/Cargo.toml, capi/src/lib.rs, docs/worker-notes/demand-25e1de2ed6264d3fbf9695c0d1ec93bb.md.
Finished: seven C API tests pass, firmware no_std staticlib passes with -D warnings, and tools/gate.sh exits 0 with final line GATE GREEN; no lint exceptions or core signature changes.
