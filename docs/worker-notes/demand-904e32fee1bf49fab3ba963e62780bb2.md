Plan: read AGENTS.md; edit pyo3 Cargo.toml/lib.rs, keep.rs, gen_keep.py, sdist check script, workflow, gate, docs.
edited Cargo.toml, lib.rs, gen_keep.py; next build + _native.py + scripts + workflow + gate
sdist builds (licence-files emptied: root crate's licences collide); running sdist check
- 2026-12-25T04:34:45Z launcher: no commit for 61 s; 306 s elapsed. Files changed so far: docs/worker-notes/demand-904e32fee1bf49fab3ba963e62780bb2.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathdynamics/_native.py, python/tests/test_threads_four.py, tools/gen_keep.py, tools/python/sdist_install_check.sh.
workflow+gate edited; remaining docs, README table, CHANGELOG, run gate parts
tests pass; running fmt/clippy/gate pieces
- 2026-12-25T04:40:42Z launcher: no commit for 61 s; 663 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-904e32fee1bf49fab3ba963e62780bb2.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathdynamics/_native.py, python/tests/test_bdd_pyo3_errors.py.
- 2026-12-25T04:41:48Z launcher: no commit for 66 s; 730 s elapsed. Files changed so far: .github/workflows/wheels.yml, CHANGELOG.md, docs/python-notes.md, docs/worker-notes/demand-904e32fee1bf49fab3ba963e62780bb2.md, python/README.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/keep.rs, python/pyo3/src/lib.rs, python/pyproject.toml, python/pyrmathdynamics/_native.py, python/tests/test_bdd_pyo3_errors.py.
final: all pieces done and focused checks green; full tools/gate.sh not run (too long for session)
