start: verify state of COBOL functions, gate steps, fortran page; run focused checks.
plan: extend cobol/tests/replay.cob with 7 matrix/modal functions (damping_matrix, modal_frf, modal_history, newmark_mdof tsv), add to run_tests.sh
added 7 WHENs + data files to replay.cob/run_tests.sh; building capi release to run
cobol run_tests.sh all green incl. 4 new data files; committing; next check_pages + fpm test + CHANGELOG
changelog updated; done
