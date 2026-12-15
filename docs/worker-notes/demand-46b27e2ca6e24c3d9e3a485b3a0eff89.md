Resolve the README merge conflict while preserving the documentation intent of both branches.
Read the repository plan and provenance before making the focused documentation edit.
Run focused documentation checks and the project gate, investigating any concrete failure.
Leave the resolved working tree for the launcher; do not write Git metadata.
The resumed tree already contains the README resolution, preserving Perl installation and Excel XLL links; no conflict markers or unmerged entries remain. The full gate is running to check the reported timeout.
Focused Perl documentation checks passed all 225 assertions across 20-docs.t, 22-pod.t and 22-page-examples.t; diff whitespace and unmerged-index checks are clean. Gate has passed page/spec/fixture checks, formatting and Rust/C lint checks; continuing validation without unnecessary source edits.
