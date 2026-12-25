Plan: check COBOL missing functions, add gate steps for fortran/cobol, write fortran/README.md user page. Start by reading AGENTS.md and cobol layout.
gate steps added; next fortran README + check_pages
- 2026-12-25T19:30:23Z launcher: no commit for 61 s; 131 s elapsed. Files changed so far: cobol/run_tests.sh, docs/worker-notes/demand-de5a2e4db32d4bd8a892c064eda4dace.md, fortran/example/first_call.f90, tools/gate.sh.
cobol run_tests rc=95 after replay_u; fpm 0.8 rejects implicit-typing key; investigating
committed gate+cobol fix; testing fpm 0.14
fortran test replay.f90 had rank mismatches (never compiled in gate); fixing; fpm.toml moved implicit-* to [fortran]
fortran tests green (fpm). now example + README + check_pages
languages line updated everywhere; under-construction fortran removed; generating fortran/README.md
readme committed; changelog next; COBOL 20 fns remain PARTIAL (README documents direct C calls, tests only cover replay subset)
final: Fortran done; COBOL per-function reference tests for the 20 functions not written (PARTIAL)
