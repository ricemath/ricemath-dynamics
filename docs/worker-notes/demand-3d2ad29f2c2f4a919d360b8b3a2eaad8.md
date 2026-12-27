I inspected the task base and found the builder already handles all three licence files.
The wheels workflow already calls the builder, and the focused gate checks its archive and restoration.
The reported failure is a missing Ruff baseline entry for the new workflow checker.
I will inspect nearby baseline and test conventions, then add the smallest fix and run focused checks.
Added the exact missing Ruff baseline pair for tools/check_sdist_workflows.py (D103).
Next I will run the standard-library lint check, Ruff parity, workflow checker, and source-package gate block.
The real maturin build passed with python/ copies present; archive held each root licence once and trap restored copies.
Lint standard, Ruff baseline, workflow checker, shell syntax, and builder checks passed.
I removed only temporary archive and copied licence files; final check will confirm workspace state and criteria evidence.
Final cleanup found python/ licence files are tracked base files; I restored exact base contents after the test.
Task change is one Ruff baseline entry; requested behavior already existed on the supplied base.
Restored python/NOTICE from current HEAD because supplied base predates that file; all original package copies are back.
