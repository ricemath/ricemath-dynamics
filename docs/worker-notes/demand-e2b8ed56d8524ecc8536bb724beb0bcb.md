Resolve the README merge conflict while preserving both branches' documentation intent.
Read PLAN.md, AGENTS.md and provenance rules before editing project content.
Keep the authorized branch and leave all git metadata writes to the launcher.
Run focused documentation checks and the declared project gate; record outcomes here.
Initial inspection found a clean index and no README conflict markers; comparing branch versions to find any lost CPAN documentation before running checks.
Both branch intents are already present: Go installation and the CPAN entry. Clarified the CPAN entry with its documented C-library prerequisite; full gate is running.
Focused Perl distribution/workflow and documentation checks passed (119 tests). The full gate passed workflow checks, documentation checks, formatting and linting and reached Rust tests.
Rust standard-feature tests and README examples passed; the gate is now testing no_std. No conflict markers or unmerged index entries were present on arrival.
Standard and no_std Rust test suites passed. Waiting for the unchanged gate to finish cross-target and language binding checks; no test or gate settings changed.
Gate stopped at Go staticcheck: its default cache is read-only. Rust, no_std, rustdoc and 707 C smoke checks passed. Rerunning the unchanged gate with a writable temporary XDG cache.
The gate rerun uses only a temporary cache override; all repository gate and lint settings remain unchanged.
Writable temporary cache resolved the staticcheck failure; Go linting reports zero issues. The full gate has advanced to Go race tests.
Go race tests, benchmarks, cross builds and isolated module tests passed. The gate reached WebAssembly fixture replay, the stage shown in the earlier timeout report.
WebAssembly replay passed all 7,486 rows with equal native bits and documentation examples passed. The earlier timeout stage completed; Python checks are next.
Python native extension formatting, linting and release build passed; Python tests are progressing without a reported failure.
Python tests passed: 146 tests in 46.29 seconds. The gate is building and testing the local wheel; no upload or publishing command was run.
Installed-wheel tests passed (19); the gate reached Perl syntax, POD and lint checks after all 146 main Python tests passed.
Perl syntax, POD, perlcritic and perltidy passed. The full Perl test suite is now running; distribution/workflow tests passed again.
Full Perl suite passed (874 tests), and standalone CPAN tarball smoke tests passed (31 tests). Gate continues through Excel and remaining bindings.
Excel type, lint, formatting and all 13 Node binding tests passed; MATLAB generation, style and lint checks passed, with Octave tests running.
MATLAB/Octave passed all nine tests; XLL cross build passed and final lint checks are running.
Gate reached the final Wine harness and stopped because /run/user/1000/wine is read-only. All prior checks passed. Preparing temporary Wine runtime paths without changing the gate.
Final verification: README retains both Go and CPAN installation entries, with the C-library prerequisite clarified. Focused Perl checks passed (119 tests); full Perl suite passed (874) and standalone tarball tests passed (31). Full gate passed through XLL build/lint but cannot reach GATE GREEN because Wine tries to create /run/user/1000/wine on a read-only filesystem, despite the existing writable runtime/prefix settings. Reproduced with the exact harness invocation; no gate weakening or git writes performed.
