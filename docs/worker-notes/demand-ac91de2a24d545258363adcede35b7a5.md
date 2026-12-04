Read the repository plan and rules before changing the Python documentation row.
Fix the reported static typing findings within the authorized example and test files.
Keep runtime behavior and documented output intact; run focused checks and the project gate.
Reproduced all 12 Pyright findings; resolved dynamic public exports through vars and narrowed the optional regex match explicitly. Ruff and formatting checks pass; type and Python runtime checks are running.
Validation complete: Pyright reports zero errors; Ruff and formatting pass; all 99 Python tests pass in 23.56 s, including concurrent replay and example checks; all 12 Rust documentation tests pass. The full gate was attempted and stops at prerequisites because thumbv7em-none-eabihf is not installed; no protected configuration was changed.
Finished the requested post-check fixes; only the full gate remains blocked by the environment prerequisite.
