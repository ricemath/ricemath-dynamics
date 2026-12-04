Fix replay post-check findings without expanding the task plan.
Inspect replay helpers and package exports; preserve runtime fixture coverage.
Run focused lint and Python replay, then tools/gate.sh.
Record results and remaining limits here; launcher handles commits.
Confirmed dynamic package exports are missing from partial stubs; use getattr for runtime exports and explicit failure branches for Optional narrowing. CodeGraph index has no symbols, so direct repository reads were needed.
Ruff rejected constant getattr calls; added a named dynamic resolver. Ruff and Pyright now pass. Python suite found 76 status-code mismatches, so inspect error argument aliases before the gate.
Fresh native build and regenerated stream still show status-position differences. Existing test_part2.py explicitly requires C positions; full replay requires core positions. Check the gate before choosing a protected-file escalation.
Whole-package Pyright and Ruff pass. Gate passed Rust and C checks, then failed because staticcheck cache is read-only; retry with writable XDG_CACHE_HOME and GOCACHE.
All 7,486 rows replayed: 76 status-position differences; 95 Python tests passed, one failed in 16.82 seconds (17.182 seconds wall time). Product remapping conflicts with protected test_part2.py, so NEEDS_OWNER.json records two concrete scope/behavior options.
Waiting for gate retry with writable caches. No product or protected test changes made; replay type fixes are complete and owner scope decision remains pending.
- 2026-12-04T16:04:03Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-7d3dee5666f64ad2b639a9d0edbccc71.md, perl/MANIFEST, perl/lib/Math/RiceMath/Dynamics.pm, perl/lib/Math/RiceMath/Dynamics/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t, python/ricemath_dynamics/_functions.py, python/tests/test_replay.py.
Gate retry passed Go lint, race tests, and benchmarks; cross-build checks are in progress. Full Python static analysis is green; C-versus-core status expectations still require the owner decision recorded in NEEDS_OWNER.json.
- 2026-12-04T16:05:04Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: docs/worker-notes/demand-7d3dee5666f64ad2b639a9d0edbccc71.md, perl/MANIFEST, perl/lib/Math/RiceMath/Dynamics.pm, perl/lib/Math/RiceMath/Dynamics/FFI.pm, perl/t/02-part2.t, perl/t/03-part3.t, python/ricemath_dynamics/_functions.py, python/tests/test_replay.py.
