# Number forms for the dynamics modules

The functions in the per-module lists already accept `f64` and `f32` through `Float`.
The ratio forms are disabled under task step 3: the generator emits a bare `Error`,
but this crate requires `Error<T>`. The initial `cargo test --lib` failed with E0107.
No generated wrapper is exported. The generator and existing functions are unchanged.
The examples are exercised by `tests/number_forms_1.rs`.

`rayleigh_ratio` is omitted by the generator because it mistakes this plain function
for a form of the internal `rayleigh` kernel. Its existing generic API supports
`f64` and `f32`, and `rayleigh_ratio_u` supports measured inputs. Its exact formula is
`a0 / (2 * omega) + a1 * omega / 2`; its example is `0.2, 0.01, 2.0`.
The ratio and integer wrappers are unavailable for the same generic error reason.
The generator is left unchanged as required by the task.

Functions whose ratio forms could not compile:

- `central_difference`
- `rayleigh_coefficients`
- `zeta_from_decay`
- `zeta_from_half_power`
- `rayleigh_damping_matrix`
- `modal_damping_matrix`
- `modal_damping_ratios`
- `free_response`
- `harmonic_response`
- `resonance_peak`
- `participation`
- `srss`
- `cqc_correlation`
- `cqc`
- `modal_time_history`
- `modal_force_frf`
- `modal_ground_frf`
- `modes`
- `newmark`
- `newmark_bilinear`
- `newmark_mdof`
- `piecewise_exact`
- `piecewise_peak`
- `energy_history`
- `input_energy_spectrum`
- `step_response`
- `rectangular_pulse_response`
- `ramp_step_response`
- `half_sine_pulse_response`
- `triangular_pulse_response`
- `response_spectrum`
- `response_spectrum_total`
- `ductility_demand`
- `yield_strength_for_ductility`
- `constant_ductility_spectrum`
