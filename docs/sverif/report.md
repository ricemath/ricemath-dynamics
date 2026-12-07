# SVERIF-2 report: check of the code against docs/sverif/dod.md

Fresh oracle points: tests/sverif/generated/fresh_points.tsv (made by tools/sverif/fresh_points.py, mpmath).
Tests: tests/sverif.rs. `cargo test --offline --test sverif`: 42 passed, 2 ignored (F1, F3).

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
| D2.5 | yes | T: d2_5_pulse_functions_match_step_superposition (rectangular pulse = step difference, zeta 0, 0.05, 1, 2), d2_5_d2_8_ramp_equals_exact_piecewise_run_for_a_linear_load; route P, not the 10 fresh points of route O |
| D2.6 | yes | T: d2_6_newmark_equals_its_recurrence (gamma, beta = (1/2, 1/4), (1/2, 1/6), (0.6, 0.3); recurrence written in the test, route P) |
| D2.7 | yes | T: d2_7_central_difference_start_value_and_recurrence |
| D2.8 | yes | T: d2_8_piecewise_exact_undamped_linear_load_closed_form, d2_5_d2_8_ramp_equals_exact_piecewise_run_for_a_linear_load; route X `signal.lsim` not run |
| D2.9 | yes | T: d2_9_piecewise_peak_is_the_maximum_of_exact_u (value only) |
| D2.10 | yes | T: d2_10_response_spectrum_identities (SD = piecewise_peak, PSV and PSA by identity; route O not run) |
| D2.11 | yes | T: fresh_points_f64 and fresh_points_f32, rayleigh_ratio and rayleigh_coefficients rows |
| D2.12 | yes | T: fresh_points_f64 and fresh_points_f32, zeta_from_decay and zeta_from_half_power rows |
| D2.13 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities (omega2 rising, M-orthonormal, residual, n = 1 to 6, 24 systems); route X `linalg.eigh` not run |
| D2.14 | yes | T: d2_14_modes_work_length (3 n n accepted, one less gives InvalidInput `work`) |
| D2.15 | yes | T: d2_15_d4_7_participation_and_completeness (spec form recomputed in the test, route P) |
| D2.16 | yes | T: d2_16_d4_10_d4_11_srss_cqc_correlation (srss, cqc_correlation formula, cqc; route P) |
| D2.17 | yes | T: the bound of fresh_points is 64 eps scale (route O) for the 8 functions of the tsv; the others S |
| D2.18 | S | not checked |
| D3.1 | yes | T: d3_1_each_range_end_is_accepted_and_just_outside_is_rejected and d3_1_each_range_end_of_the_time_functions_is_checked: both ends for the functions of the closed-form and recurrence group; not one pair for each of the 20 specs |
| D3.2 | no | T: d3_2_special_values_never_panic_or_give_nan (0, -1, NaN, inf, -inf, subnormal, f64::MAX in each slot of 9 scalar functions). F3: `harmonic_response(f64::MAX, 0.5)` and `cqc_correlation(f64::MAX, 0.5)` return Ok with NaN; test huge_finite_inputs_have_no_nan (ignored) |
| D3.3 | yes | T: d3_3_nan_in_any_scalar_input_is_invalid_input, d3_3_nan_in_the_time_history_inputs_is_invalid_input |
| D3.4 | yes | T: first_bad_argument_is_named |
| D3.5 | yes | T: central_difference_stability_boundary |
| D3.6 | yes | T: d3_6_modes_names_the_first_bad_column (column 0, 1, n-1; zero and negative pivot) |
| D3.7 | yes | T: d3_7_modes_converges_on_random_systems: 300 systems, n up to 6, none needs 30 sweeps, so no input for `NotConverged` was found (route X count not run) |
| D3.8 | yes | T: d3_8_each_error_variant_is_reachable (InvalidInput, Unstable, NotPositiveDefinite from `modes`, NotConverged from `spectrum::yield_strength_for_ductility` with a zero record) |
| D3.9 | yes | T: d3_9_free_response_is_continuous_across_critical_damping (1 - 2^-40, 1, 1 + 1e-9; neighbours agree within 1e-6, route P) |
| D3.10 | yes | T: time_zero_returns_initial_state_exactly |
| D3.11 | yes | T: zero_damping_resonance_is_an_error |
| D3.12 | yes | T: time_history_one_sample_and_bad_out (newmark) |
| D3.13 | yes | T: time_history_one_sample_and_bad_out (newmark: bad out and empty p, out unchanged) |
| D3.14 | yes | T: srss_does_not_overflow_or_underflow_in_f32 (srss only; cqc S) |
| D3.15 | S | not checked |
| D3.16 | S | not checked |
| D3.17 | yes | T: d3_17_modes_n1_and_repeated_frequencies |
| D3.18 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities (sign rule in every mode) |
| D3.19 | yes | T: damping_helpers_reject_bad_inputs |
| D3.20 | no | F1: `Sdof::new(f64::MIN_POSITIVE / 2.0, 0.1)` returns Ok; zeta 0 and 1e4 and omega inf, NaN hold (constructors_at_the_ends) |
| D4.1 to D4.21 | S | D4.1 to D4.14 are checked (rows below); D4.15 to D4.21 are still SKIPPED |
| D4.1 | yes | T: d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped |
| D4.2 | yes | T: d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped |
| D4.3 | yes | T: d4_3_harmonic_limits_and_peak_location |
| D4.4 | yes | T: d4_4_step_response_overshoot_and_limit |
| D4.5 | yes | T: d2_13_d3_17_d3_18_d4_5_modes_identities |
| D4.6 | yes | T: d4_6_mass_and_stiffness_scaling |
| D4.7 | yes | T: d2_15_d4_7_participation_and_completeness |
| D4.8 | yes | T: d4_8_damping_round_trips |
| D4.9 | yes | T: d4_9_half_power_bandwidth_gives_zeta |
| D4.10 | yes | T: d2_16_d4_10_d4_11_srss_cqc_correlation |
| D4.11 | yes | T: d2_16_d4_10_d4_11_srss_cqc_correlation (order and scale; no sign check for cqc, whose cross terms depend on the signs) |
| D4.12 | yes | T: d4_12_linearity_of_the_time_history_functions (newmark, piecewise_exact, central_difference: scale and superposition) |
| D4.13 | yes | T: d4_13_methods_agree_and_newmark_is_second_order (error ratio 3.5 to 4.5; the gap of newmark and piecewise_exact falls; "central difference = newmark with beta = 0" not checked, newmark rejects beta = 0) |
| D4.14 | yes | T: d4_14_newmark_average_acceleration_is_stable_and_central_difference_is_not (central difference gives Unstable) |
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
- F2, grade B, SKIPPED statements: every statement with SKIPPED above (D1.2 to D1.4, D1.6, D1.8 to D1.11, D2.18, D3.15, D3.16, D4.15 to D4.21, D5.x, D6.x, D7.x). The row DYN-SVERIF-FIX-2 checked D2.5 to D2.10, D2.13 to D2.16, D3.1 to D3.3, D3.6 to D3.9, D3.17, D3.18 and D4.1 to D4.14 in tests/sverif.rs (route P; routes O and X were not run).
- F3, grade C, D3.2: `harmonic_response(f64::MAX, 0.5)` and `cqc_correlation(f64::MAX, 0.5)` return Ok with a NaN value (transmissibility, correlation). Test: `huge_finite_inputs_have_no_nan` (ignored). A fix row decides the guard. Reason: not checked in this run.

## Tools that were missing

- `cargo public-api`: SKIPPED, not used. `cargo llvm-cov`: SKIPPED (coverage is not correctness evidence).
- Route X (upstream code): SKIPPED, no `--upstream-src` path; the tsv upstream column is `-`.
- Gate: not run in the session that wrote this report (SKIPPED).

SVERIF: C 2026-12-06 31b09ca
