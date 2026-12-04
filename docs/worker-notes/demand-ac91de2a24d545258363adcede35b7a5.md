Implement the Python thread checks, executable example, and public documentation.
Reuse the fixture replay helpers to compare concurrent results with serial bits and errors.
Keep changes within the named task files and this required progress note.
Run focused Python lint/tests and the declared project gate; leave git writes to the launcher.
Read the plan, native wrapper, replay helpers and C example; added tests first and started the release C library build.
The example runs with output identical to the C document; initial test collection exposed package-relative helper imports, corrected before the documentation checks.
Added the Python guide and API tables plus the three requested index entries; recorded example output from an actual run, and resolved strict lint import, subprocess and script-layout findings.
Strict Python lint and formatting now pass. The full gate stops before tests because thumbv7em-none-eabihf is not installed; continue focused checks without changing gate prerequisites.
Verified numerical output layouts against Rust docs and corrected energy/spectrum descriptions. All Python checks except the still-running thread test have completed successfully so far; Rust documentation examples are also being checked.
All 98 other Python tests and all 12 Rust document tests passed. Concurrent results matched, but eager large-row diagnostics and per-value bit packing exceeded 20 seconds; replaced these with concise diagnostics and a single bulk pack, then reran the thread test.
The reduced-overhead thread test is running; strict lint, formatting and whitespace checks pass. Measuring fixture parsing separately to identify the remaining runtime cost without reducing thread coverage.
Bulk packing reduced the thread test to 29.8 s; parsing alone takes 7.2 s. Fixture component rows repeat identical complete calls, so group by precision/function/argument bits and run every distinct call four times while preserving all input coverage.
The three requested tests pass in 9.81 s, including all distinct fixture argument bits in eight threads, four times. Strengthened API coverage to exact table-name equality and started the final complete Python suite.
Final lint, formatting and whitespace checks pass. Repeated full-gate invocation confirms its prerequisite blocker: missing thumbv7em-none-eabihf; no project gate files or protected source paths were changed.
Finished: all 99 Python tests pass in 23.38 s; all 12 Rust document-example tests pass; strict Ruff checks pass. All requested code/docs are written. Full gate cannot reach GATE GREEN because the required embedded Rust target is absent; launcher handles commits.
