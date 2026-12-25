Start: fix gate failures: ruff baseline for gen_uncertain_ada.py, 'bash: command not found', missing-tool Ada regression tests.
Moved Ada uncertain gate step after XLL first step (outside node test section). Now ruff on gen_uncertain_ada.py.
Node regression tests pass; check_lints ok. Committing.
