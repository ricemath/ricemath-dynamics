I will inspect the retained C number forms implementation and the wasm/Perl coverage failures.
I will preserve the existing API and fixtures, and change only the coverage integration needed by this task.
I will run focused number forms, fixture, language, generator and lint checks; the factory runs the full gate.
Inspected the retained implementation: wasm already records the new batch names; Perl coverage still treats them as required wrappers. Reproducing the Perl failure before editing.
Added explicit Perl batch-name exceptions and assertions that each exception names a current header export without a Perl wrapper. Focused reproduction is still preparing its test environment.
The mw-test Perl invocation collected zero Rust tests, so it is not usable for Perl. Using the gate’s direct prove command for that test; corrected PERL5LIB for the installed lint tools.
Reproduced the base Perl coverage failure: exactly six new batch exports were missing. The corrected test now runs against the built C library; checking C edge tests and clippy next.
Base Perl regression reproduced and fixed: prove passes 10 tests; perlcritic and perltidy pass. C clippy, cargo fmt, shared language-name check and C generators pass. Running C example/edge/replay tests and checking retained wasm fix.
All 17 focused C tests passed: index coverage, both batch examples in every form, integer/ratio precision refusal, f32 range, unchanged fixture replay and compiled page examples. Fixture manifest matches. Header generators present in this checkout pass; the example gen_fortran.py and gen_excel.py paths do not exist here.
Retained wasm coverage fix passes: 50 header functions, 8 current exceptions. Perl regression is repaired and all focused C acceptance tests pass. Final workspace lint and API-name regression checks remain; the full gate is reserved for the factory.
Final lint checks pass: workspace clippy with -D warnings, cargo fmt, Perl critic/tidy, Python ruff, lint baseline, joined-file checks. Full tools/gate.sh was deliberately not run under the session rules; the factory must confirm exit 0 and GATE GREEN.
mw-test also collected zero tests for tests/api_names.rs, so its result is recorded as a runner failure, not test evidence. Running that Rust test directly with cargo, as for the successful C tests.
Finished: direct API-name regression passes 2 tests; Perl passes 10 assertions; C forms/replay/page pass 17 tests; wasm coverage and required focused lints pass. Changes complete; factory full-gate verification remains.
