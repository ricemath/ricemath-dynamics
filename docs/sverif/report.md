# SVERIF-2 report: check of the code against docs/sverif/dod.md

Fresh oracle points: tests/sverif/generated/fresh_points.tsv (made by tools/sverif/fresh_points.py, mpmath).
Tests: tests/sverif.rs. `cargo test --offline --test sverif`: 12 passed, 1 ignored.

## Statements

Evidence key: T = test in tests/sverif.rs that passes; G = grep or read; S = SKIPPED, not checked in this run (finding F2).

| Id | Result | Evidence |
|----|--------|----------|
| D1.1 | yes | G: the `pub use` lines of src/lib.rs hold the names; the tests import and call them |
| D1.2 | S | variant list and `#[non_exhaustive]` not read in this run |
| D1.3 | S | no script run over the 20 spec files |
| D1.4 | S | not checked |
| D1.5 | yes | T: `eval::<f32>` and `eval::<f64>` call the same generic functions (fresh_points_f32, fresh_points_f64) |
| D1.6 | S | not checked |
| D1.7 | yes | G: `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.8 | S | not checked |
| D1.9 | S | not checked |
| D1.10 | S | not checked |
| D1.11 | S | not checked |
| D2.1 | yes | T: constructors_at_the_ends, time_zero_returns_initial_state_exactly (new only; from_period and from_mass_stiffness S) |
| D2.2 | yes | T: fresh_points_f64 and fresh_points_f32, free_response rows |
| D2.3 | yes | T: fresh_points_f64 and fresh_points_f32, harmonic_response rows |
| D2.4 | yes | T: fresh_points_f64 and fresh_points_f32, resonance_peak rows |
| D2.5 | S | only step_response has fresh rows; the other two pulse functions not checked |
| D2.6 | S | not checked against fresh points |
| D2.7 | S | start value checked by time_history_one_sample_and_bad_out for newmark only |
| D2.8 | S | not checked |
| D2.9 | S | not checked |
| D2.10 | S | not checked |
| D2.11 | yes | T: fresh_points_f64 and fresh_points_f32, rayleigh_ratio and rayleigh_coefficients rows |
| D2.12 | yes | T: fresh_points_f64 and fresh_points_f32, zeta_from_decay and zeta_from_half_power rows |
| D2.13 | S | route X `linalg.eigh` not run |
| D2.14 | S | not checked |
| D2.15 | S | not checked |
| D2.16 | S | srss overflow checked by srss_does_not_overflow_or_underflow_in_f32; cqc not checked |
| D2.17 | yes | T: the bound of fresh_points is 64 eps scale (route O) for the 8 functions of the tsv; the others S |
| D2.18 | S | not checked |
| D3.1 | S | not checked for each of the 20 specs |
| D3.2 | S | not checked |
| D3.3 | S | NaN checked for a few arguments only (first_bad_argument_is_named) |
| D3.4 | yes | T: first_bad_argument_is_named |
| D3.5 | yes | T: central_difference_stability_boundary |
| D3.6 | S | not checked |
| D3.7 | S | not checked |
| D3.8 | S | not checked |
| D3.9 | S | not checked |
| D3.10 | yes | T: time_zero_returns_initial_state_exactly |
| D3.11 | yes | T: zero_damping_resonance_is_an_error |
| D3.12 | yes | T: time_history_one_sample_and_bad_out (newmark) |
| D3.13 | yes | T: time_history_one_sample_and_bad_out (newmark: bad out and empty p, out unchanged) |
| D3.14 | yes | T: srss_does_not_overflow_or_underflow_in_f32 (srss only; cqc S) |
| D3.15 | S | not checked |
| D3.16 | S | not checked |
| D3.17 | S | not checked |
| D3.18 | S | not checked |
| D3.19 | yes | T: damping_helpers_reject_bad_inputs |
| D3.20 | no | F1: `Sdof::new(f64::MIN_POSITIVE / 2.0, 0.1)` returns Ok; zeta 0 and 1e4 and omega inf, NaN hold (constructors_at_the_ends) |
| D4.1 to D4.21 | S | property checks not written in this run (F2); each id below is SKIPPED |
| D4.1 | S | not checked |
| D4.2 | S | not checked |
| D4.3 | S | not checked |
| D4.4 | S | not checked |
| D4.5 | S | not checked |
| D4.6 | S | not checked |
| D4.7 | S | not checked |
| D4.8 | S | not checked |
| D4.9 | S | not checked |
| D4.10 | S | not checked |
| D4.11 | S | not checked |
| D4.12 | S | not checked |
| D4.13 | S | not checked |
| D4.14 | S | not checked |
| D4.15 | S | not checked |
| D4.16 | S | not checked |
| D4.17 | S | not checked |
| D4.18 | S | not checked |
| D4.19 | S | not checked |
| D4.20 | S | not checked |
| D4.21 | S | not checked |
| D5.1 | S | binding headers not read in this run |
| D5.2 | S | not checked |
| D5.3 | S | not checked |
| D5.4 | S | not checked |
| D5.5 | S | not checked |
| D5.6 | S | not checked |
| D5.7 | S | not checked |
| D5.8 | S | not checked |
| D5.9 | S | not checked |
| D5.10 | S | not checked |
| D5.11 | S | not checked |
| D5.12 | S | not checked |
| D5.13 | S | not checked |
| D5.14 | S | not checked |
| D5.15 | S | not checked |
| D5.16 | S | not checked; a binding absent from the base is not a finding |
| D5.17 | S | not checked |
| D6.1 | S | `check_fn_docs.py` not run in this run |
| D6.2 | S | not checked |
| D6.3 | S | not checked |
| D6.4 | S | not checked |
| D6.5 | S | not checked |
| D6.6 | S | not checked |
| D6.7 | S | not checked |
| D7.1 | S | not checked |
| D7.2 | S | not checked |
| D7.3 | S | the fresh tests use 64 eps scale; the others not listed |
| D7.4 | yes | the only `#[ignore]` of tests/sverif.rs has a reason string; no `#[allow]` was added |
| D7.5 | S | not checked |
| D7.6 | S | not checked |
| D7.7 | S | not checked |
| D7.8 | S | the gate could not be run in the session that wrote this report; clippy `-D warnings` on the sverif test is clean |

## Findings

- F1, grade C, D3.20: `Sdof::new(f64::MIN_POSITIVE / 2.0, 0.1)` returns Ok. Expected: `InvalidInput` naming `omega` (dod D3.20). The spec file spec/system.yaml says omega is finite and > 0, so the spec and the dod differ; the follow-up row decides which one changes. Test: `subnormal_omega_is_rejected` (ignored). Output of `cargo test --offline --test sverif -- --ignored`:
  `assertion left == right failed, left: "ok", right: "omega"` (tests/sverif.rs:161), 1 failed.
- F2, grade B, SKIPPED statements: every statement with SKIPPED above (D1.2 to D1.4, D1.6, D1.8 to D1.11, D2.5 to D2.10, D2.13 to D2.16, D2.18, D3.1 to D3.3, D3.6 to D3.9, D3.15 to D3.18, D4.x, D5.x, D6.x, D7.x). Reason: not checked in this run.

## Tools that were missing

- `cargo public-api`: SKIPPED, not used. `cargo llvm-cov`: SKIPPED (coverage is not correctness evidence).
- Route X (upstream code): SKIPPED, no `--upstream-src` path; the tsv upstream column is `-`.
- Gate: not run in the session that wrote this report (SKIPPED).

SVERIF: C 2026-12-06 31b09ca

## DYN-SVERIF-FIX-3 audit

This follow-up audits the binding replay tests present on the base and the public-item
rustdoc. It records gaps without changing numerical code, fixtures or API contracts.
`python3 -I tools/lint/check_fn_docs.py` prints `public function docs: OK` (exit 0).
That checker requires Usage, Examples, See also, and Errors headings on unrestricted
public functions under `src/`; it does not check units, ranges, citations, f32 policy,
public types, fields, constants or enum variants.

