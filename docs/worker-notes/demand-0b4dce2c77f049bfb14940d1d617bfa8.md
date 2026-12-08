# Worker notes: DYN-PYPI-NAME-PYRMATH

- Plan: run the owner's rename script as a perl helper (no xargs, no shell loops over computed paths), which does the git mv and the in-place text rewrite.
- Then add the gate step `Python: package name prefix is pyrmath` to tools/gate.sh before the first Python step, written with split literals.
- Then run tools/gate.sh and confirm the last line is GATE GREEN and the wheel step is not SKIPPED.
- 2026-12-08T14:15:05Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-0b4dce2c77f049bfb14940d1d617bfa8.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyproject.toml.
- 2026-12-08T14:16:05Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .github/workflows/wheels.yml, README.md, docs/python.md, docs/worker-notes/demand-0b4dce2c77f049bfb14940d1d617bfa8.md, python/.gitignore, python/README.md, python/examples/example.py, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/functions.rs, python/pyo3/src/lib.rs, python/pyproject.toml.
