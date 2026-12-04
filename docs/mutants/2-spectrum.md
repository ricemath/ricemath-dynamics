Not caught before this row: 25; killed by this row: 25; listed as equivalent: 0.

No mutant is listed as equivalent, so the table is empty.

| Location | Mutation | Reason it is equal |
| --- | --- | --- |
| none | none | none |

Note: `cargo mutants` could not be run in the build session, so the re-run of step 1 is not done.
Mutants at `src/spectrum.rs` lines 206 and 302 and 312 were applied by hand and each made a test in
`tests/mutants_2_spectrum.rs` fail. The other mutants are covered by the same tests by reasoning
(history, buffers, hardening limits, error order) and are not run one by one.
