# MATLAB and Octave

## Status

The MATLAB and Octave functions are not published: there is no File Exchange upload and no package
index entry. Build them from the source tree. The gate builds and tests the Octave form only.

## Build with Octave

From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-dynamics-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
    target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm \
    -o target/matlab/ricemath_dynamics_mex.mex
```

Then use the functions from the tree:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Or build the package and install it. `build_pkg` writes `ricemath-dynamics-<version>.tar.gz` into the
folder that you give and writes nothing into the tree:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempname(), 'target/matlab/ricemath_dynamics_mex.mex');
pkg('install', '-local', tarball);
pkg load ricemath-dynamics
```

## Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_dynamics_capi.a -output ricemath_dynamics_mex
```

The gate does not run this step: it needs a MATLAB licence. Running `checkcode` on the files is an
owner step (D54).

## API

Every function is `ricemath.dynamics.<name>`. Elementwise functions accept real double or single
arrays of equal shape and broadcast scalars. Buffer functions accept flat row or column vectors;
matrices use C row-major order and counts are inferred except for explicit `n` and `dof`.
Here h is the sample count, q is the period count, and n is the matrix order. Buffer results are
column vectors in C order; work buffers are allocated internally and omitted from results.
A single input calls the single export of the C library and gives a single result; otherwise
the double export is used. The C exports in the table use the suffix `_f32` for single.
Every number comes from the C library. With one output a C status throws the identifier `ricemath:dynamics:<kind name>`. With two outputs,
`[result, err] = ...` never throws for a C status: `result` is `[]` and `err` is a struct with the
fields `status`, `kind_name`, `message` and the set fields of the detail. On success `err` is `[]`.

| Name | C export | MATLAB call | Arguments | Result |
| --- | --- | --- | --- | --- |
| `newmark` | `rm_dynamics_newmark` | `ricemath.dynamics.newmark(sys, gamma, beta, dt, p, init)` | `sys, gamma, beta, dt, p, init` | 3h values: interleaved displacement u, velocity v, acceleration a |
| `central_difference` | `rm_dynamics_central_difference` | `ricemath.dynamics.central_difference(sys, dt, p, init)` | `sys, dt, p, init` | 3h values: interleaved u, v, a |
| `piecewise_exact` | `rm_dynamics_piecewise_exact` | `ricemath.dynamics.piecewise_exact(sys, dt, p, init)` | `sys, dt, p, init` | 3h values: interleaved u, v, a |
| `piecewise_peak` | `rm_dynamics_piecewise_peak` | `ricemath.dynamics.piecewise_peak(sys, dt, p)` | `sys, dt, p` | one sampled absolute displacement peak |
| `response_spectrum` | `rm_dynamics_response_spectrum` | `ricemath.dynamics.response_spectrum(ag, dt, zeta, periods)` | `ag, dt, zeta, periods` | 3q values: interleaved SD, PSV, PSA |
| `modes` | `rm_dynamics_modes` | `ricemath.dynamics.modes(k, m, n)` | `k, m, n` | n omega2 values followed by n*n phi values |
| `participation` | `rm_dynamics_participation` | `ricemath.dynamics.participation(m, n, phi, iota)` | `m, n, phi, iota` | 2 values: participation factor gamma, effective mass |
| `srss` | `rm_dynamics_srss` | `ricemath.dynamics.srss(r)` | `r` | one combined peak |
| `cqc` | `rm_dynamics_cqc` | `ricemath.dynamics.cqc(r, omega, zeta)` | `r, omega, zeta` | one combined peak |
| `sdof_new` | `rm_dynamics_sdof_new` | `ricemath.dynamics.sdof_new(omega, zeta)` | `omega, zeta` | a struct with the fields omega and zeta |
| `sdof_from_period` | `rm_dynamics_sdof_from_period` | `ricemath.dynamics.sdof_from_period(period, zeta)` | `period, zeta` | a struct with the fields omega and zeta |
| `sdof_from_mass_stiffness` | `rm_dynamics_sdof_from_mass_stiffness` | `ricemath.dynamics.sdof_from_mass_stiffness(m, k, c)` | `m, k, c` | a struct with the fields omega and zeta |
| `harmonic_response` | `rm_dynamics_harmonic_response` | `ricemath.dynamics.harmonic_response(zeta, r)` | `zeta, r` | rd, phase, rv, ra, tr along the last dimension |
| `resonance_peak` | `rm_dynamics_resonance_peak` | `ricemath.dynamics.resonance_peak(zeta)` | `zeta` | r_peak, rd_peak along the last dimension |
| `rayleigh_coefficients` | `rm_dynamics_rayleigh_coefficients` | `ricemath.dynamics.rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)` | `omega_i, omega_j, zeta_i, zeta_j` | a0, a1 along the last dimension |
| `rayleigh_ratio` | `rm_dynamics_rayleigh_ratio` | `ricemath.dynamics.rayleigh_ratio(a0, a1, omega)` | `a0, a1, omega` | a real array with the shape of the inputs |
| `zeta_from_decay` | `rm_dynamics_zeta_from_decay` | `ricemath.dynamics.zeta_from_decay(u_first, u_last, cycles)` | `u_first, u_last, cycles` | a real array with the shape of the inputs |
| `zeta_from_half_power` | `rm_dynamics_zeta_from_half_power` | `ricemath.dynamics.zeta_from_half_power(f1, f2)` | `f1, f2` | a real array with the shape of the inputs |
| `cqc_correlation` | `rm_dynamics_cqc_correlation` | `ricemath.dynamics.cqc_correlation(beta, zeta)` | `beta, zeta` | a real array with the shape of the inputs |
| `sdof_period` | `rm_dynamics_sdof_period` | `ricemath.dynamics.sdof_period(sys)` | `sys` | a real array with the shape of the inputs |
| `sdof_damped_omega` | `rm_dynamics_sdof_damped_omega` | `ricemath.dynamics.sdof_damped_omega(sys)` | `sys` | a real array with the shape of the inputs |
| `free_response` | `rm_dynamics_free_response` | `ricemath.dynamics.free_response(sys, u0, v0, t)` | `sys, u0, v0, t` | u, v, a along the last dimension |
| `step_response` | `rm_dynamics_step_response` | `ricemath.dynamics.step_response(sys, t)` | `sys, t` | normalized displacement u, velocity v along the last dimension |
| `rectangular_pulse_response` | `rm_dynamics_rectangular_pulse_response` | `ricemath.dynamics.rectangular_pulse_response(sys, td, t)` | `sys, td, t` | normalized displacement u, velocity v along the last dimension |
| `ramp_step_response` | `rm_dynamics_ramp_step_response` | `ricemath.dynamics.ramp_step_response(sys, tr, t)` | `sys, tr, t` | normalized displacement u, velocity v along the last dimension |
| `rayleigh_damping_matrix` | `rm_dynamics_rayleigh_damping_matrix` | `ricemath.dynamics.rayleigh_damping_matrix(a0, a1, m, k, n)` | `a0, a1, m, k, n` | n*n values of the damping matrix c |
| `modal_damping_matrix` | `rm_dynamics_modal_damping_matrix` | `ricemath.dynamics.modal_damping_matrix(m, phi, omega2, zeta, n)` | `m, phi, omega2, zeta, n` | n*n values of the damping matrix c |
| `modal_damping_ratios` | `rm_dynamics_modal_damping_ratios` | `ricemath.dynamics.modal_damping_ratios(c, phi, omega2, n)` | `c, phi, omega2, n` | n modal damping ratios zeta |
| `newmark_bilinear` | `rm_dynamics_newmark_bilinear` | `ricemath.dynamics.newmark_bilinear(sys, yield_force, hardening, dt, p)` | `sys, yield_force, hardening, dt, p` | 4h values: interleaved u, v, a, restoring force |
| `newmark_mdof` | `rm_dynamics_newmark_mdof` | `ricemath.dynamics.newmark_mdof(m, c, k, n, dt, p, u0, v0)` | `m, c, k, n, dt, p, u0, v0` | 3 scalars per scalar load: interleaved u, v, a |
| `energy_history` | `rm_dynamics_energy_history` | `ricemath.dynamics.energy_history(sys, dt, ag)` | `sys, dt, ag` | 4h values: kinetic, damping, strain, input energy |
| `input_energy_spectrum` | `rm_dynamics_input_energy_spectrum` | `ricemath.dynamics.input_energy_spectrum(ag, dt, zeta, periods)` | `ag, dt, zeta, periods` | 2q values: maximum input energy, equivalent velocity |
| `modal_time_history` | `rm_dynamics_modal_time_history` | `ricemath.dynamics.modal_time_history(omega2, phi, gamma, zeta, ag, dt, dof)` | `omega2, phi, gamma, zeta, ag, dt, dof` | h displacement values at zero-based dof |
| `modal_force_frf` | `rm_dynamics_modal_force_frf` | `ricemath.dynamics.modal_force_frf(omega2, phi, zeta, force, w)` | `omega2, phi, zeta, force, w` | 2n values: interleaved real, imaginary response at each DOF |
| `modal_ground_frf` | `rm_dynamics_modal_ground_frf` | `ricemath.dynamics.modal_ground_frf(omega2, phi, gamma, zeta, w)` | `omega2, phi, gamma, zeta, w` | 2n values: interleaved real, imaginary response at each DOF |
| `response_spectrum_total` | `rm_dynamics_response_spectrum_total` | `ricemath.dynamics.response_spectrum_total(ag, dt, zeta, periods)` | `ag, dt, zeta, periods` | 2q values: relative velocity SV, absolute acceleration SA |
| `ductility_demand` | `rm_dynamics_ductility_demand` | `ricemath.dynamics.ductility_demand(sys, yield_force, hardening, dt, ag)` | `sys, yield_force, hardening, dt, ag` | one ductility demand |
| `yield_strength_for_ductility` | `rm_dynamics_yield_strength_for_ductility` | `ricemath.dynamics.yield_strength_for_ductility(sys, mu, hardening, dt, ag)` | `sys, mu, hardening, dt, ag` | one yield strength |
| `constant_ductility_spectrum` | `rm_dynamics_constant_ductility_spectrum` | `ricemath.dynamics.constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)` | `ag, dt, zeta, mu, hardening, periods` | 3q values: interleaved yield strength fy, yield displacement fy/omega², reduction factor f0/fy |
| `half_sine_pulse_response` | `rm_dynamics_half_sine_pulse_response` | `ricemath.dynamics.half_sine_pulse_response(sys, td, t)` | `sys, td, t` | normalized displacement u, velocity v along the last dimension |
| `triangular_pulse_response` | `rm_dynamics_triangular_pulse_response` | `ricemath.dynamics.triangular_pulse_response(sys, td, t)` | `sys, td, t` | normalized displacement u, velocity v along the last dimension |

| `version` | `rm_dynamics_version` | `ricemath.dynamics.version()` | none | version string |

Invalid MATLAB argument shapes or types throw `ricemath:dynamics:invalid_argument` in either output
form. C error kinds include `invalid_input`, `unstable`, `not_positive_definite`, `not_converged`,
`null_pointer`, and `panic`. The full C status retains the argument ordinal in its high bits;
`err.field` retains the core field name. Optional detail fields are `field`, `reason`, `expected`,
`found`, `index`, `expected_value`, and `found_value`, present only when set by C.

## Bits

Each result has the bits of the Rust result in the same precision. The tests compare bits
(`typecast` to `uint64` for double and `uint32` for single), not a tolerance.

## Lint and tests

- `mh_style`, `mh_lint` and `mh_metric --ci` (MISS_HIT) run on `matlab/`. An exception is
  `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`; one without a
  reason fails the gate.
- The gateway `matlab/src/mex_core.c` passes the C lint of the gate.
- `python3 -I tools/matlab/gen_mex.py --check` finds a hand edit of `matlab/generated/`.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m`, including the replay of every fixture
  row against the Rust results.

## Example

```matlab
% EXAMPLE Typical calls of ricemath.dynamics and one error in the two-output form.
%   Run with the MEX file and matlab/src, matlab/generated on the path.
%
%   Copyright (c) 2026 Kevin J. Rice
sys = ricemath.dynamics.sdof_new(2, 0.05);
fprintf('omega = %.12g, zeta = %.12g\n', sys.omega, sys.zeta);
free = ricemath.dynamics.free_response(sys, 1, 0, 0.7);
fprintf('free response: %.12g %.12g %.12g\n', free);
peak = ricemath.dynamics.resonance_peak(0.1);
fprintf('resonance peak: %.12g %.12g\n', peak);
fprintf('zeta from decay: %.12g\n', ricemath.dynamics.zeta_from_decay(1, 0.5, 2));
fprintf('cqc correlation: %.12g\n', ricemath.dynamics.cqc_correlation(1, 0.3));
[value, err] = ricemath.dynamics.sdof_new(-1, 0.1);
fprintf('value is empty: %d\n', isempty(value));
fprintf('status %d, kind %s\n', err.status, err.kind_name);
```

<!-- expected output of matlab/examples/example.m -->
```text
omega = 2, zeta = 0.05
free response: 0.206069956984 -1.83939733028 -0.456400361878
resonance peak: 0.989949493661 5.0251890763
zeta from decay: 0.0550751804337
cqc correlation: 1
value is empty: 1
status 257, kind invalid_input
```
