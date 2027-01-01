This attempt addresses the two reported plain-words checker lint findings.
Read the repository plan and instructions before changing the checker.
Keep the page text and gate integration intact; verify them with focused checks.
The full project gate is reserved for the factory, as required by this packet.
Replaced the loop's temporary list with a tuple and the empty-list comparison with a truth test; refurb and Ruff pass.
The plain-words checker and joined-file check pass. mw-test interpreted the Python script as a Rust filter and collected zero tests; use the script's built-in self-tests directly.
