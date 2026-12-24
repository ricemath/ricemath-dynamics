Plan: add the 16 missing C functions to r/ (.Call wrappers, R functions, NAMESPACE, man, tests), docs, CHANGELOG. Reuse the fixture replay in r/tests/testthat/test-fixtures.R.
- 2026-12-24T19:30:05Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-d58bb899bead46d7bde09f7176a8b87b.md.
turn ~12: wrote C wrappers, R functions, NAMESPACE; next: build (cargo release capi) and write tests
- 2026-12-24T19:31:38Z launcher: no commit for 60 s; 184 s elapsed. Files changed so far: docs/worker-notes/demand-d58bb899bead46d7bde09f7176a8b87b.md, r/NAMESPACE, r/R/dynamics.R, r/R/uncertain.R, r/src/dynamics.c.
tests pass except records header; docs next
docs, man, changelog written; running gate
- 2026-12-24T19:37:41Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/worker-notes/demand-d58bb899bead46d7bde09f7176a8b87b.md, r/NAMESPACE, r/R/dynamics.R, r/R/uncertain.R, r/README.md, r/man/ricemathdynamics.Rd, r/src/dynamics.c, r/tests/testthat/test-new-functions.R.
- 2026-12-24T19:38:42Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/worker-notes/demand-d58bb899bead46d7bde09f7176a8b87b.md, r/NAMESPACE, r/R/dynamics.R, r/R/uncertain.R, r/README.md, r/man/ricemathdynamics.Rd, r/src/dynamics.c, r/tests/testthat/test-new-functions.R.
- 2026-12-24T19:39:43Z launcher: no commit for 60 s; 669 s elapsed. Files changed so far: CHANGELOG.md, docs/pages/functions.md, docs/worker-notes/demand-d58bb899bead46d7bde09f7176a8b87b.md, r/NAMESPACE, r/R/dynamics.R, r/R/uncertain.R, r/README.md, r/man/ricemathdynamics.Rd, r/src/dynamics.c, r/tests/testthat/test-new-functions.R.
