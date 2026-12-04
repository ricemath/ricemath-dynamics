Read the repository plan and rules before changing the Python documentation row.
Fix the reported static typing findings within the authorized example and test files.
Keep runtime behavior and documented output intact; run focused checks and the project gate.
Reproduced all 12 Pyright findings; resolved dynamic public exports through vars and narrowed the optional regex match explicitly. Ruff and formatting checks pass; type and Python runtime checks are running.
