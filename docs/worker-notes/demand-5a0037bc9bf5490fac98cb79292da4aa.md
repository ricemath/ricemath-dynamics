Will read the repository rules and local function documentation before writing the plain-language page.
Will add the supplied checker unchanged and integrate it through the gate parts folder.
Will run focused checks for the page and checker; the factory runs the full gate.
Read the group specs and gate structure; added the supplied checker first to expose the missing texts before writing them.
The initial checker run found exactly the 17 named missing groups. Wrote their distinct plain-language texts and the gate part; now checking wording and lint behavior.
The supplied checker and its regression self-tests pass for all 21 page names; Ruff passes without changing the supplied script. Running the page checks, gate part, and text-shape assertions next.
Focused checks passed: checker self-tests and repository scan, page self-test and scan, installation-text scan, Ruff, shell syntax, gate-part execution, and assertions for all 17 sections and their word/sentence limits.
The mw-test wrapper interpreted the Python checker path as a Rust filter and exited 1 for zero collected tests; direct python3 -I execution passed and is the gate command for this checker.
Finished all requested edits; functions.md and library code are unchanged. Full-gate validation remains with the factory as required by the session rules.
