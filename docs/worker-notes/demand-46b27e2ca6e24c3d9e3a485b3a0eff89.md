Resolve the README merge conflict while preserving the documentation intent of both branches.
Read the repository plan and provenance before making the focused documentation edit.
Run focused documentation checks and the project gate, investigating any concrete failure.
Leave the resolved working tree for the launcher; do not write Git metadata.
The resumed tree already contains the README resolution, preserving Perl installation and Excel XLL links; no conflict markers or unmerged entries remain. The full gate is running to check the reported timeout.
Focused Perl documentation checks passed all 225 assertions across 20-docs.t, 22-pod.t and 22-page-examples.t; diff whitespace and unmerged-index checks are clean. Gate has passed page/spec/fixture checks, formatting and Rust/C lint checks; continuing validation without unnecessary source edits.
README resolution assertions confirm both documentation links and existing destination files. Rust README examples and workspace tests passed; the gate is proceeding through additional feature configurations, with no failing test reported.
The gate stopped at staticcheck because its home-directory cache is read-only, after passing Rust feature tests, docs, no_std builds and the 707-check C smoke test. Retry with a writable temporary XDG cache; no gate or lint weakening is needed.
- 2026-12-15T03:54:28Z launcher: no commit for 60 s; 213 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, Cargo.toml, README.md, capi/tests/user_page.rs, docs/c-api.md, docs/worker-notes/demand-46b27e2ca6e24c3d9e3a485b3a0eff89.md, excel-xll/tests/runtime.mjs, src/batch.rs, src/batch/kernel.rs, src/lib.rs, src/simd/mod.rs.
The gate retry with a writable XDG cache passed prerequisite regression tests and repeated documentation/integrity checks. Waiting for the full validation result; no repository code has required a change.
Retry again passed all Rust feature configurations, doctests, warning-free cargo docs and C checks; now validating Go with the temporary cache. No conflict-resolution changes are outstanding.
Go staticcheck and golangci-lint now pass with zero issues using the writable cache. The gate is running Go race tests; no source failure has surfaced.
The gate passed the previous timeout location: WebAssembly replay verified 7,486 fixture rows with equal bits and all documentation examples passed. Python binding validation is now running.
Python binding compilation and lint passed; Python tests against the release C library are still advancing without a failure. Keeping the already-correct README unchanged.
All 146 Python binding tests passed and the abi3 wheel built successfully. The gate is validating the installed wheel before the remaining Perl/Excel checks.
Installed-wheel tests passed all 19 cases. Perl passed syntax/POD/lint/format checks, all 969 repository assertions and all 126 standalone-tarball assertions; the gate is now validating Excel.
Excel TypeScript/lint/format and all 13 Node tests passed, including 3,743 equal-bit replay rows. MATLAB generated-file and style/lint checks passed; remaining gateway and XLL checks are running.
MATLAB/Octave tests and Ada proof/AUnit checks passed. XLL cross-build and C lint passed; Wine runtime path regression tests passed both short and long checkout cases, and the actual XLL harness is starting.
The full gate reached the final Wine harness, then stopped because /run/user/1000/wine cannot create a lock on the read-only filesystem. Retry with a writable XDG runtime directory as well as the writable cache; all code checks to this point passed.
Inspection of the final gate command shows it already overrides XDG_RUNTIME_DIR, so an outer runtime setting cannot resolve Wine's read-only /run/user/1000 lock failure. Stopped the redundant retry; the remaining Wine harness requires an environment with writable Wine server-lock storage, not a repository change.
