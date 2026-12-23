# Uncertainty scope of the public functions

This page is written by `tools/oracle/gen_uncertainty_scope.py`. Do not edit it by hand.
It says which functions of the library can take numbers with an uncertainty, which cannot,
and where the result of an in-scope function changes its formula (a seam).

In scope: a function that takes real numbers (f64 or f32) and returns a number or a small
record of numbers. Not in scope: exact and integer functions, functions that take arrays or
callbacks, batch and SIMD functions, and helpers.

## Every public function

| Function | Source | Scope | Input limits, or the reason it is not in scope |
|---|---|---|---|
| `batch_kernel` | `src/batch.rs` | not in scope | helper that reports a count, a size or a name, not a measured value |
| `rayleigh_ratio_batch` | `src/batch.rs` | not in scope | batch function (arrays in and out) |
| `cqc_correlation_batch` | `src/batch.rs` | not in scope | batch function (arrays in and out) |
| `central_difference` | `src/central.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `rayleigh_coefficients` | `src/damping.rs` | in scope | omega_i, omega_j finite, > 0 and different; zeta_i, zeta_j finite, >= 0 |
| `rayleigh_ratio` | `src/damping.rs` | in scope | a0, a1 finite; omega finite, > 0 |
| `zeta_from_decay` | `src/damping.rs` | in scope | u_first, u_last finite, > 0, u_last <= u_first; cycles >= 1 (integer, exact input) |
| `zeta_from_half_power` | `src/damping.rs` | in scope | f1, f2 finite, > 0, f1 < f2 |
| `rayleigh_damping_matrix` | `src/damping.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `modal_damping_matrix` | `src/damping.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `modal_damping_ratios` | `src/damping.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `free_response` | `src/free.rs` | in scope | sys; u0, v0 finite; t finite, >= 0 |
| `harmonic_response` | `src/harmonic.rs` | in scope | zeta, r finite, >= 0; not (zeta = 0 and r = 1) |
| `resonance_peak` | `src/harmonic.rs` | in scope | zeta finite, > 0 |
| `participation` | `src/modal.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `srss` | `src/modal.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `cqc_correlation` | `src/modal.rs` | in scope | beta, zeta finite, > 0 |
| `cqc` | `src/modal.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `modal_time_history` | `src/modal.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `modal_force_frf` | `src/modal.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `modal_ground_frf` | `src/modal.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `modes_work_len` | `src/modes.rs` | not in scope | exact or integer function |
| `modes` | `src/modes.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `newmark` | `src/newmark.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `newmark_bilinear` | `src/newmark.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `newmark_mdof_work_len` | `src/newmark.rs` | not in scope | exact or integer function |
| `newmark_mdof` | `src/newmark.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `piecewise_exact` | `src/piecewise.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `piecewise_peak` | `src/piecewise.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `energy_history` | `src/piecewise.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `input_energy_spectrum` | `src/piecewise.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `step_response` | `src/pulse.rs` | in scope | sys; t finite, >= 0 |
| `rectangular_pulse_response` | `src/pulse.rs` | in scope | sys; td finite, > 0; t finite, >= 0 |
| `ramp_step_response` | `src/pulse.rs` | in scope | sys; tr finite, > 0; t finite, >= 0 |
| `half_sine_pulse_response` | `src/pulse.rs` | in scope | sys; td finite, > 0; t finite, >= 0 |
| `triangular_pulse_response` | `src/pulse.rs` | in scope | sys; td finite, > 0; t finite, >= 0 |
| `response_spectrum` | `src/spectrum.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `response_spectrum_total` | `src/spectrum.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `ductility_demand` | `src/spectrum.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `yield_strength_for_ductility` | `src/spectrum.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `constant_ductility_spectrum` | `src/spectrum.rs` | not in scope | takes arrays or a callback; the result is an array or a time history |
| `Sdof::new` | `src/system.rs` | in scope | omega finite, normal, > 0; zeta finite, >= 0 |
| `Sdof::from_period` | `src/system.rs` | in scope | period finite, > 0 (omega = 2 pi / period); zeta finite, >= 0 |
| `Sdof::from_mass_stiffness` | `src/system.rs` | in scope | m, k finite, > 0; c finite, >= 0; zeta = c / (2 sqrt(k m)) |
| `Sdof::period` | `src/system.rs` | in scope | any Sdof; result 2 pi / omega |
| `Sdof::damped_omega` | `src/system.rs` | in scope | any Sdof; result in [0, omega] |

## Seams of the in-scope functions

A seam is a place where the formula, a table row, a clamp or a regime changes. The functions
not listed here have only input limits (an error outside them) and no seam: `Sdof::new`,
`Sdof::from_period`, `Sdof::from_mass_stiffness`, `Sdof::period`, `rayleigh_coefficients`,
`rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power`, `harmonic_response` and
`step_response`. `cqc_correlation` switches to a rescaled form of the same formula when an
intermediate value overflows; that is far outside any physical input and the step is a
rounding error.

Step and slopes are calculated with mpmath at 50 digits, with the formula of each side of the
seam, for omega = 6, zeta = 0.05 and a shape parameter of 1. Rule: corner when the step is at
most 1 % of the std_dev that the caller can expect. Here the typical std_dev is 0.001
for an input and for a response value (dimensionless, per unit static deflection), so a
step of at most 1.0e-5 is a corner. Slopes are per unit of the named variable, on the
side below the seam and the side above it. A slope marked as large grows without bound at
the seam (square-root singularity).

| Function | Seam | Value | Variable | Step | Slope below | Slope above | Result |
|---|---|---|---|---:|---:|---:|---|
| `rectangular_pulse_response` | t = td | u | t | 0.0 | -1.27557 | -1.27557 | corner |
| `rectangular_pulse_response` | t = td | v | t | 0.0 | 25.9332 | -10.0668 | corner |
| `rectangular_pulse_response` | td = t | u | td | 0.0 | 0.0 | -1.8e-19 | corner |
| `rectangular_pulse_response` | td = t | v | td | 0.0 | 0.0 | 36.0 | corner |
| `ramp_step_response` | t = tr | u | t | 0.0 | 0.300892 | 0.300892 | corner |
| `ramp_step_response` | t = tr | v | t | 0.0 | -1.27557 | -1.27557 | corner |
| `ramp_step_response` | tr = t | u | tr | 0.0 | -1.03042 | -1.03042 | corner |
| `ramp_step_response` | tr = t | v | tr | 0.0 | -0.300892 | -0.300892 | corner |
| `half_sine_pulse_response` | t = td | u | t | 0.0 | -7.28142 | -7.28142 | corner |
| `half_sine_pulse_response` | t = td | v | t | 0.0 | -7.17103 | -7.17103 | corner |
| `triangular_pulse_response` | t = td / 2 | u | t | 0.0 | 3.69078 | 3.69078 | corner |
| `triangular_pulse_response` | t = td / 2 | v | t | 0.0 | 1.49779 | 1.49779 | corner |
| `triangular_pulse_response` | t = td | u | t | 0.0 | -6.77978 | -6.77978 | corner |
| `triangular_pulse_response` | t = td | v | t | 0.0 | -5.54671 | -5.54671 | corner |
| `Sdof::damped_omega` | zeta = 1 | omega_d | zeta | 0.0 | -3.51472e+10 | 0.0 | corner |
| `resonance_peak` | zeta = 1/sqrt(2) | ratio | zeta | 5.16988e-26 | -6.96621e+9 | 0.0 | corner |
| `resonance_peak` | zeta = 1/sqrt(2) | amplification | zeta | 0.0 | -1.2e-19 | 0.0 | corner |
| `free_response` | b2 t^2 = 1/16 (zeta < 1) | C factor | t | 1.09874e-23 | -1.75119 | -1.75119 | corner |
| `free_response` | b2 t^2 = 1/16 (zeta < 1) | S factor | t | 2.69643e-26 | 0.94463 | 0.94463 | corner |

Reading the table: the step is the gap of the value at the seam, so a corner is a continuous
value with a change of slope. The free-vibration rows are a change of formula for the same
function; the step is the truncation of the 7-term series (`C_SERIES`, `S_SERIES` of
`src/free.rs`) and is far below the limit. `harmonic_response` has a pole at zeta = 0 and
r = 1; it is an input error, not a seam.
