# Excel XLL add-in

## Install

The XLL is for 64-bit Excel for Windows only. It is not signed and it is not published. It has 51 user defined functions (UDFs) over the C library (see [the C API](c-api.md)); the XLL has no numerical formulas of its own.

The build makes `target/xll/ricemath_dynamics.xll`. Do these steps by hand on your computer. The add-in has no signing step and no certificate placeholder.

1. Copy `ricemath_dynamics.xll` to a trusted folder (a folder that you have set as a trusted location in Excel).
2. The add-in is never code-signed. Windows marks a downloaded file. Right-click the file, choose Properties, tick Unblock, then choose OK.
3. In Excel choose File > Options > Add-ins. In Manage choose Excel Add-ins, then Go, then Browse, and pick the file.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. If you trust the file, accept the warning.

## Which route

- The Office.js add-in works where Office.js exists: Excel on the web, on Mac and on Windows.
- The XLL works in Excel for Windows desktop only. It needs no web server and it is faster on large sheets.
- Both use the same names `DYNAMICS.<ID>`. Load only one of them at a time.

## Functions

Each function returns a number, or a column or row block of numbers. A range argument is read row by row. Units must be consistent (for example kg, m, s, N). Matrix inputs have n*n values in row order; mode j has component i at phi[j*n+i]. For mass-normalized modes, phi has units mass^-1/2 and the corresponding participation factor gamma has units mass^1/2. Scalars such as n, cycles, dof and periods_len are counts or indices, with no physical units.

| Excel name | Arguments | Units | C function |
|---|---|---|---|
| `DYNAMICS.FREE` | `omega,zeta,u0,v0,t` | Free vibration: omega rad/s, zeta dimensionless, u0 length, v0 length/s, t s; returns u,v,a. | `rm_dynamics_free_response` |
| `DYNAMICS.CENTRAL` | `omega,zeta,dt,u0,v0,p` | Central difference: omega rad/s, dt s, p force/mass row by row; returns u,v,a in a column. | `rm_dynamics_central_difference` |
| `DYNAMICS.RAYLEIGH_COEFFICIENTS` | `omegaI,omegaJ,zetaI,zetaJ` | Rayleigh coefficients: frequencies rad/s, damping ratios dimensionless; returns a0 1/s, a1 s. | `rm_dynamics_rayleigh_coefficients` |
| `DYNAMICS.RAYLEIGH_RATIO` | `a0,a1,omega` | Rayleigh ratio: a0 1/s, a1 s, omega rad/s; returns dimensionless damping ratio. | `rm_dynamics_rayleigh_ratio` |
| `DYNAMICS.ZETA_FROM_DECAY` | `u_first,u_last,cycles` | u_first,u_last: positive decay peaks in length units; cycles: uint32 integer; returns damping ratio. | `rm_dynamics_zeta_from_decay` |
| `DYNAMICS.ZETA_FROM_HALF_POWER` | `f1,f2` | f1,f2: half-power frequencies in matching frequency units; returns damping ratio. | `rm_dynamics_zeta_from_half_power` |
| `DYNAMICS.RAYLEIGH_DAMPING_MATRIX` | `a0,a1,n,m,k` | Matrices row by row: mass, stiffness mass/time^2, damping mass/time; omega2: rad^2/time^2; zeta: ratio. | `rm_dynamics_rayleigh_damping_matrix` |
| `DYNAMICS.MODAL_DAMPING_MATRIX` | `n,m,phi,omega2,zeta` | Matrices row by row: mass, stiffness mass/time^2, damping mass/time; omega2: rad^2/time^2; zeta: ratio. | `rm_dynamics_modal_damping_matrix` |
| `DYNAMICS.MODAL_DAMPING_RATIOS` | `n,c,phi,omega2` | Matrices row by row: mass, stiffness mass/time^2, damping mass/time; omega2: rad^2/time^2; zeta: ratio. | `rm_dynamics_modal_damping_ratios` |
| `DYNAMICS.HARMONIC_RESPONSE` | `zeta,r` | zeta: damping ratio; r or beta: frequency ratio; phase in radians; amplification dimensionless. | `rm_dynamics_harmonic_response` |
| `DYNAMICS.RESONANCE_PEAK` | `zeta` | zeta: damping ratio; r or beta: frequency ratio; phase in radians; amplification dimensionless. | `rm_dynamics_resonance_peak` |
| `DYNAMICS.MODES_WORK_LEN` | `n` | n: nonnegative integer order; returns workspace count in double elements. | `rm_dynamics_modes_work_len` |
| `DYNAMICS.MODES` | `n,k,m` | n: integer order; k: mass/time^2; m: mass; returns squared frequencies rad^2/time^2 then mass-normalized modes. | `rm_dynamics_modes` |
| `DYNAMICS.NEWMARK` | `omega,zeta,gamma,beta,dt,u0,v0,p` | omega rad/time; zeta, gamma, beta dimensionless; dt time; u0 length; v0 length/time; p force/mass. | `rm_dynamics_newmark` |
| `DYNAMICS.NEWMARK_BILINEAR` | `omega,zeta,yield_force,hardening,dt,p` | omega rad/time; zeta and hardening dimensionless; yield_force and p force/mass; dt time. Starts from rest. | `rm_dynamics_newmark_bilinear` |
| `DYNAMICS.NEWMARK_MDOF_WORK_LEN` | `n` | n: nonnegative integer order; returns workspace count in double elements. | `rm_dynamics_newmark_mdof_work_len` |
| `DYNAMICS.NEWMARK_MDOF` | `n,dt,m,c,k,u0,v0,p` | n integer order; dt time; m mass, c mass/time, k mass/time^2; u0 length; v0 length/time; p force (sample-major). | `rm_dynamics_newmark_mdof` |
| `DYNAMICS.PIECEWISE_EXACT` | `omega,zeta,dt,u0,v0,p` | omega rad/time; zeta dimensionless; dt time; u0 length; v0 length/time; p force/mass. | `rm_dynamics_piecewise_exact` |
| `DYNAMICS.PIECEWISE_PEAK` | `omega,zeta,dt,p` | omega rad/time; zeta dimensionless; dt time; p force/mass; returns peak displacement in length units. | `rm_dynamics_piecewise_peak` |
| `DYNAMICS.ENERGY_HISTORY` | `omega,zeta,dt,ag` | omega rad/time; zeta dimensionless; dt time; ag length/time^2; returns energies per mass in length^2/time^2. | `rm_dynamics_energy_history` |
| `DYNAMICS.INPUT_ENERGY_SPECTRUM` | `dt,zeta,periods_len,periods,ag` | dt and periods time; zeta dimensionless; periods_len integer count; ag length/time^2; returns energy/mass and equivalent velocity. | `rm_dynamics_input_energy_spectrum` |
| `DYNAMICS.PARTICIPATION` | `n,m,phi,iota` | n integer order; m mass; phi one mode; iota dimensionless influence vector; returns participation factor and effective mass. | `rm_dynamics_participation` |
| `DYNAMICS.SRSS` | `r` | r: modal responses in consistent units; returns combined response in the same units. | `rm_dynamics_srss` |
| `DYNAMICS.CQC_CORRELATION` | `beta,zeta` | zeta: damping ratio; r or beta: frequency ratio; phase in radians; amplification dimensionless. | `rm_dynamics_cqc_correlation` |
| `DYNAMICS.CQC` | `zeta,n,r,omega` | zeta dimensionless; n integer count; r consistent modal response units; omega rad/time; returns response in the units of r. | `rm_dynamics_cqc` |
| `DYNAMICS.MODAL_TIME_HISTORY` | `zeta,dt,n,dof,omega2,phi,gamma,ag` | zeta dimensionless; dt time; n integer order; dof zero-based integer; omega2 rad^2/time^2; phi mass-normalized modes; gamma participation factors; ag length/time^2; returns displacement. | `rm_dynamics_modal_time_history` |
| `DYNAMICS.MODAL_FORCE_FRF` | `zeta,w,n,omega2,phi,force` | zeta dimensionless; w rad/time; n integer order; omega2 rad^2/time^2; phi mass-normalized modes; force force units; returns complex displacement in length units. | `rm_dynamics_modal_force_frf` |
| `DYNAMICS.MODAL_GROUND_FRF` | `zeta,w,n,omega2,phi,gamma` | zeta dimensionless; w rad/time; n integer order; omega2 rad^2/time^2; phi mass-normalized modes; gamma participation factors; returns complex displacement per ground acceleration (time^2). | `rm_dynamics_modal_ground_frf` |
| `DYNAMICS.STEP_RESPONSE` | `omega,zeta,t` | omega: rad/time; zeta: damping ratio; td,tr,t: time; returns normalized displacement and velocity. | `rm_dynamics_step_response` |
| `DYNAMICS.RECTANGULAR_PULSE_RESPONSE` | `omega,zeta,td,t` | omega: rad/time; zeta: damping ratio; td,tr,t: time; returns normalized displacement and velocity. | `rm_dynamics_rectangular_pulse_response` |
| `DYNAMICS.RAMP_STEP_RESPONSE` | `omega,zeta,tr,t` | omega: rad/time; zeta: damping ratio; td,tr,t: time; returns normalized displacement and velocity. | `rm_dynamics_ramp_step_response` |
| `DYNAMICS.HALF_SINE_PULSE_RESPONSE` | `omega,zeta,td,t` | omega: rad/time; zeta: damping ratio; td,tr,t: time; returns normalized displacement and velocity. | `rm_dynamics_half_sine_pulse_response` |
| `DYNAMICS.TRIANGULAR_PULSE_RESPONSE` | `omega,zeta,td,t` | omega: rad/time; zeta: damping ratio; td,tr,t: time; returns normalized displacement and velocity. | `rm_dynamics_triangular_pulse_response` |
| `DYNAMICS.RESPONSE_SPECTRUM` | `dt,zeta,periods_len,periods,ag` | dt and periods time; zeta dimensionless; periods_len integer count; ag length/time^2; returns SD length, PSV length/time, PSA length/time^2. | `rm_dynamics_response_spectrum` |
| `DYNAMICS.RESPONSE_SPECTRUM_TOTAL` | `dt,zeta,periods_len,periods,ag` | dt and periods time; zeta dimensionless; periods_len integer count; ag length/time^2; returns relative velocity and total acceleration peaks. | `rm_dynamics_response_spectrum_total` |
| `DYNAMICS.DUCTILITY_DEMAND` | `omega,zeta,yield_force,hardening,dt,ag` | omega rad/time; zeta and hardening dimensionless; yield_force force/mass; dt time; ag length/time^2; returns dimensionless ductility. | `rm_dynamics_ductility_demand` |
| `DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY` | `omega,zeta,mu,hardening,dt,ag` | omega rad/time; zeta, mu and hardening dimensionless; dt time; ag length/time^2; returns yield force per mass. | `rm_dynamics_yield_strength_for_ductility` |
| `DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM` | `dt,zeta,mu,hardening,periods_len,periods,ag` | dt and periods time; zeta, mu and hardening dimensionless; periods_len integer count; ag length/time^2; returns yield force/mass, yield displacement and strength reduction ratio. | `rm_dynamics_constant_ductility_spectrum` |
| `DYNAMICS.SDOF_FROM_PERIOD` | `period,zeta` | period s, zeta dimensionless; returns omega rad/s and zeta. | `rm_dynamics_sdof_from_period` |
| `DYNAMICS.SDOF_FROM_MASS_STIFFNESS` | `m,k,c` | m mass, k force/length, c force*time/length; returns omega rad/s and zeta. | `rm_dynamics_sdof_from_mass_stiffness` |
| `DYNAMICS.SDOF_PERIOD` | `omega,zeta` | omega rad/s, zeta dimensionless; returns the natural period in s. | `rm_dynamics_sdof_period` |
| `DYNAMICS.SDOF_DAMPED_OMEGA` | `omega,zeta` | omega rad/s, zeta dimensionless; returns the damped frequency in rad/s, 0 at zeta 1 or more. | `rm_dynamics_sdof_damped_omega` |

Outputs spill as a row, except CENTRAL, which spills as a column. Histories flatten each sample in time order: [u,v,a], or [u,v,a,fs] for NEWMARK_BILINEAR. NEWMARK_MDOF returns all n displacements, then all n velocities, then all n accelerations within each sample. MODES returns omega2 followed by phi in mode order; complex results use [real,imaginary] per DOF. The C API document describes the other output layouts.

Enum numbers used by the XLL: the result types are `xltypeNum` 1, `xltypeStr` 2, `xltypeBool` 4, `xltypeErr` 16, `xltypeMulti` 64 and `xltypeInt` 2048. The error codes are `xlerrValue` 15 and `xlerrNum` 36. An integer argument must be a whole number; a value above 2^53 gives `#NUM!`.

The function `Sdof::new` (`sdof_new`) has no formula: each formula takes `omega` and `zeta` as two arguments, so the pair is the system.

## Numbers with an uncertainty

The functions below end in `_U`. They take the inputs of the plain function in the same order, then one standard deviation for each measured input in the same order. The existing formulas do not change: the same name, the same arguments and the same result. A cell holds one number, so the same name cannot give a value with its standard deviation. An empty standard deviation cell counts as 0.

| Excel name | Arguments | Result | C function |
|---|---|---|---|
| `DYNAMICS.FREE_U` | `omega,zeta,u0,v0,t,sd_omega,sd_zeta,sd_u0,sd_v0,sd_t` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows u, v, a). | `rm_dynamics_free_response_u` |
| `DYNAMICS.RAYLEIGH_COEFFICIENTS_U` | `omegaI,omegaJ,zetaI,zetaJ,sd_omegaI,sd_omegaJ,sd_zetaI,sd_zetaJ` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows a0, a1). | `rm_dynamics_rayleigh_coefficients_u` |
| `DYNAMICS.RAYLEIGH_RATIO_U` | `a0,a1,omega,sd_a0,sd_a1,sd_omega` | The inputs, then one std_dev each; returns rows of value, std_dev, note (one row). | `rm_dynamics_rayleigh_ratio_u` |
| `DYNAMICS.ZETA_FROM_DECAY_U` | `uFirst,uLast,cycles,sd_uFirst,sd_uLast` | The inputs, then one std_dev each; returns rows of value, std_dev, note (one row). | `rm_dynamics_zeta_from_decay_u` |
| `DYNAMICS.ZETA_FROM_HALF_POWER_U` | `f1,f2,sd_f1,sd_f2` | The inputs, then one std_dev each; returns rows of value, std_dev, note (one row). | `rm_dynamics_zeta_from_half_power_u` |
| `DYNAMICS.HARMONIC_RESPONSE_U` | `zeta,r,sd_zeta,sd_r` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows rd, phase, rv, ra, tr). | `rm_dynamics_harmonic_response_u` |
| `DYNAMICS.RESONANCE_PEAK_U` | `zeta,sd_zeta` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows r, rd). | `rm_dynamics_resonance_peak_u` |
| `DYNAMICS.CQC_CORRELATION_U` | `beta,zeta,sd_beta,sd_zeta` | The inputs, then one std_dev each; returns rows of value, std_dev, note (one row). | `rm_dynamics_cqc_correlation_u` |
| `DYNAMICS.STEP_RESPONSE_U` | `omega,zeta,t,sd_omega,sd_zeta,sd_t` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows u, v). | `rm_dynamics_step_response_u` |
| `DYNAMICS.RECTANGULAR_PULSE_RESPONSE_U` | `omega,zeta,td,t,sd_omega,sd_zeta,sd_td,sd_t` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows u, v). | `rm_dynamics_rectangular_pulse_response_u` |
| `DYNAMICS.RAMP_STEP_RESPONSE_U` | `omega,zeta,tr,t,sd_omega,sd_zeta,sd_tr,sd_t` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows u, v). | `rm_dynamics_ramp_step_response_u` |
| `DYNAMICS.HALF_SINE_PULSE_RESPONSE_U` | `omega,zeta,td,t,sd_omega,sd_zeta,sd_td,sd_t` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows u, v). | `rm_dynamics_half_sine_pulse_response_u` |
| `DYNAMICS.TRIANGULAR_PULSE_RESPONSE_U` | `omega,zeta,td,t,sd_omega,sd_zeta,sd_td,sd_t` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows u, v). | `rm_dynamics_triangular_pulse_response_u` |
| `DYNAMICS.SDOF_FROM_PERIOD_U` | `period,zeta,sd_period,sd_zeta` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows omega, zeta). | `rm_dynamics_sdof_from_period_u` |
| `DYNAMICS.SDOF_FROM_MASS_STIFFNESS_U` | `m,k,c,sd_m,sd_k,sd_c` | The inputs, then one std_dev each; returns rows of value, std_dev, note (rows omega, zeta). | `rm_dynamics_sdof_from_mass_stiffness_u` |
| `DYNAMICS.SDOF_PERIOD_U` | `omega,zeta,sd_omega,sd_zeta` | The inputs, then one std_dev each; returns rows of value, std_dev, note (one row). | `rm_dynamics_sdof_period_u` |
| `DYNAMICS.SDOF_DAMPED_OMEGA_U` | `omega,zeta,sd_omega,sd_zeta` | The inputs, then one std_dev each; returns rows of value, std_dev, note (one row). | `rm_dynamics_sdof_damped_omega_u` |

The result has one row for each output with three cells: value, std_dev and note. The note is an empty text, or the `near_limit` warning that names the input. An output that is not available has `#N/A` in the first two cells and its reason in the note. A refused call shows `#NUM!` (a bad input, or a std_dev that is negative, infinite or not a number); the XLL cannot show a text in an error cell, so use the Office.js add-in when you need the text. `cycles` of `ZETA_FROM_DECAY_U` is exact and has no standard deviation. The error code `xlerrNA` is 42.

A plain formula and a formula with uncertainty: `DYNAMICS.ZETA_FROM_HALF_POWER(9, 11)` and `DYNAMICS.ZETA_FROM_HALF_POWER_U(9, 11, 0.1, 0.1)`. The existing formulas do not change.

## Errors

- `#NUM!`: invalid input, no convergence, an invalid integer argument, or a malformed range (including a cell that is not a number).
- `#VALUE!`: any other C status (including an unstable central-difference step or a mass matrix that is not positive definite), allocation failure, or an Excel range-coercion call that failed.

## The declarations

The XLL declares the Excel types and the callback numbers in its own text (`excel-xll/src/xll_abi.h`). They encode the public interface facts recorded in `PROVENANCE.md`; no reference text or SDK header was copied. These original declarations use the repository licence, `MIT OR Apache-2.0`. No Microsoft SDK file is in the tree and none is fetched. The size checks (`_Static_assert` on the size and the tag offset of `XLOPER12`) pin the layout, so a wrong declaration stops the build.


## Example

The harness prints these lines with 12 significant digits. It checks that this block is equal to its own output. The first cell of each result is shown; the full harmonic and step results spill into adjacent cells in Excel. The last line is an error case.

<!-- expected output of the XLL harness example -->
```text
=DYNAMICS.RAYLEIGH_RATIO(0.1, 0.02, 3) -> 0.0466666666667
=DYNAMICS.HARMONIC_RESPONSE(0.05, 0.5) -> 1.33038021048
=DYNAMICS.STEP_RESPONSE(2, 0.05, 1) -> 1.33324898608
=DYNAMICS.RAYLEIGH_RATIO(0.1, 0.02, 0) -> #NUM!
```

## Technical notes

### Build

The gate builds the XLL with these steps of `tools/gate.sh`:

```sh
tools/gate.sh
```

The steps are: the C library as a static library for `x86_64-pc-windows-gnu`, the cross build with mingw-w64 and `-Werror`, clang-tidy and cppcheck, and the harness under wine. The output is `target/xll/ricemath_dynamics.xll`.

### Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -fanalyzer` and more (see `tools/gate.sh`).
- clang-tidy with `excel-xll/.clang-tidy`, and cppcheck with `--error-exitcode=1`. A missing gate tool or Rust target fails the gate and names the prerequisite.
- Lint exceptions use `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>` on the smallest affected item. The harness, the document check and the fixture replay are separate translation units and share `excel-xll/tests/harness.h`.
- The wine harness `excel-xll/tests/harness.c` loads the XLL, checks every registration and replays the applicable f64 fixture rows against the C result bit for bit. Excel uses double precision, so f32 rows are counted and skipped; work-length rows with integer inputs above 2^53 are also counted and skipped after the harness checks that these inputs return #NUM!. It also reads this document (`excel-xll/tests/docs.c`).
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for Mono or Gecko.
- The harness calls the XLL functions directly; a fault in one of them ends the harness with a wine exception message, and the gate step fails.

### Library version

`=DYNAMICS.VERSION()` takes no arguments and returns the version of the linked
C library as text in one cell.
