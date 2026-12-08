# Worker notes: demand-0b4dce2c77f049bfb14940d1d617bfa8

- Task: fix post-check lint findings after the pyrm to pyrmath rename (ruff I001 in __init__.py; pyright ERRORS/__all__ attribute errors in tests; refurb report unavailable).
- Plan: fix import order in python/pyrmathdynamics/__init__.py; declare ERRORS and __all__ in python/pyrmathdynamics/__init__.pyi; check that tools/gate.sh still passes.
- Log: starting inspection of stub and gate lint steps.
