I inspected the task base and found the builder already handles all three licence files.
The wheels workflow already calls the builder, and the focused gate checks its archive and restoration.
The reported failure is a missing Ruff baseline entry for the new workflow checker.
I will inspect nearby baseline and test conventions, then add the smallest fix and run focused checks.
Added the exact missing Ruff baseline pair for tools/check_sdist_workflows.py (D103).
Next I will run the standard-library lint check, Ruff parity, workflow checker, and source-package gate block.
