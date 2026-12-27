Fix the reported Ruff import ordering in the source distribution workflow checker.
Inspected the checker and confirmed Ruff reports I001 for its import block.
Next reorder imports, then run Ruff and the workflow checker as focused checks.
Ruff auto-fixed import order; Ruff check and workflow checker both pass.
Final review confirms only intended import ordering changed; full gate skipped by session budget.
