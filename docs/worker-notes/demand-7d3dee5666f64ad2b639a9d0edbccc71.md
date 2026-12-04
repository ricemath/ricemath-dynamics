Fix replay post-check findings without expanding the task plan.
Inspect replay helpers and package exports; preserve runtime fixture coverage.
Run focused lint and Python replay, then tools/gate.sh.
Record results and remaining limits here; launcher handles commits.
Confirmed dynamic package exports are missing from partial stubs; use getattr for runtime exports and explicit failure branches for Optional narrowing. CodeGraph index has no symbols, so direct repository reads were needed.
Ruff rejected constant getattr calls; added a named dynamic resolver. Ruff and Pyright now pass. Python suite found 76 status-code mismatches, so inspect error argument aliases before the gate.
