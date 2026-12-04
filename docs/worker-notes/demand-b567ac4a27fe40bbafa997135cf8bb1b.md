Implement the 17 remaining Perl modal, pulse, and spectrum bindings within the four named Perl files.
Read the plan, C ABI, and existing Perl conventions before writing failing tests.
Capture expected values from a Rust core run, then verify both precisions and structured errors.
Run the focused Perl tests and the declared gate; preserve the existing branch and fixture files.
Read the C ABI and existing table-driven wrappers; the native Rust result emitter already covers the remaining functions.
Found an existing exact export-list assertion that needs owner approval for a one-line scope extension; implementation work can proceed independently.
Wrote part-3 replay tests before wrappers and ran prove on the base; it fails as required because the requested functions are absent.
All wrappers are written. First focused run matched every result but found only one distinct total-spectrum input in the existing Rust stream; added generated bits from a separate direct Rust core run for a second input.
Focused checks match Rust values and error fields; generating the supplementary Rust row required locating the build output in Cargo artifact directories.
The 17 functions now have two distinct inputs per precision; part-3 tests pass. The gate is running; the prior part-2 export-table assertion is the known remaining scope conflict.
Added edge coverage for FRF short outputs and preserved tails, CQC unequal slice lengths, pulse null systems, and all new exports. Focused suite passes 308 assertions in under one second of CPU time.
Perlcritic and perltidy are clean for changed Perl files. Full gate passed fixture/spec/lint checks and is compiling the workspace tests; waiting for its complete result.
Full Perl prove run confirms the protected part-2 test still fails its exact export assertion; part-3 remains green. Full gate has passed the standard Rust workspace tests and is running no_std checks.
The all-Perl run caught a scalar/array name collision for omega in the shared size calculation; fixed it by counting only array references. Re-running all existing Perl tests to verify prior bindings.
All Perl tests now complete: 622 of 623 assertions pass; the only failure is the unchanged protected export-list assertion. Waiting for full gate completion and the requested owner decision.
Full gate continues through platform builds; no new implementation changes are needed. Owner approval is still required to update the old exact export-table expectation.
Gate stopped at Go staticcheck because its default cache is read-only. Re-running the unchanged gate with XDG_CACHE_HOME in /tmp; this changes only transient build cache placement.
Prepared NEEDS_OWNER.json with the minimal scope extension and an alternative that preserves scope. The four authorized Perl files contain the complete requested implementation and focused tests.
Cache-adjusted gate is running. Focused part-3 results remain green; waiting to confirm the final gate failure is limited to the protected assertion.
Go staticcheck and golangci-lint pass with the temporary cache. Gate continues through race tests and remaining language checks; no protected test has been changed.
Waiting for the Go race-test stage of the unchanged gate; all requested Perl code, documentation, and tests are on disk, with the scope question recorded for the owner.
Go race tests and benchmarks passed. The gate is checking cross builds; the only known functional failure remains the protected export assertion.
Final handoff: all 17 bindings and both precisions are implemented; 308 focused assertions pass, with POD, perlcritic, and perltidy clean. The full gate reaches Perl tests; the unchanged part-2 exact export assertion requires the owner scope decision in NEEDS_OWNER.json.
