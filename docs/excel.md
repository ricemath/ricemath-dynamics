# Excel functions for ricemath-dynamics

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.
Example: a tank on a tower has a natural period of 0.5 seconds and 5 percent damping. You give it a record of an earthquake. The library gives you the largest sideways movement of the tank.
The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.

In Excel, each function is a worksheet function in the namespace `DYNAMICS`. You type a formula such as `=DYNAMICS.FREE(2, 0.05, 1, 0, 1)` in a cell. Excel shows the result in the cell and, for a list of results, in the cells below or to the right of it.

## Install

You can use the functions in Excel on the web and in Excel for Windows and Mac. They need a version of Excel that supports Office.js custom functions (Microsoft 365 or Excel 2021 and later).

There are two kinds of add-in. Read this before you choose one:

- **Office.js add-in (this page).** It is a web page that Excel loads. It works on all platforms, also in a browser. It runs the WebAssembly module of the library. You load it from a manifest file. This is the add-in that this page describes.
- **XLL add-in.** It is a native file for Excel for Windows. It does not need a web page. See [excel-xll.md](excel-xll.md).

No package is published yet: the add-in is not in AppSource, and no npm package exists for it. Build it from a checkout of the repository (you need Node 22 or newer):

```sh
node excel/tools/addin.mjs build target/excel/dist
```

Then load the add-in in Excel:

1. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. Office needs a trusted certificate.
2. In Excel, choose Insert > Add-ins > Upload My Add-in.
3. Choose the manifest file in `target/excel/dist`.

The web addresses in the manifest are placeholders. Change them to the address where you host the files. No import line is needed: after the add-in loads, every function is in the `DYNAMICS` namespace.

## Quick start

Type each formula in a cell. Each line below shows the formula, an arrow and the text that the cell shows (12 significant digits). A list of results has its rows separated by `;`.

A free shake: omega 2 rad/s, damping 5 percent, start displacement 1, start speed 0, time 1 s. The cells show displacement, speed and acceleration:

```text
=DYNAMICS.FREE(2, 0.05, 1, 0, 1) -> -0.333248986081 -1.64947455893 1.66289085611
```

An error: a negative frequency is not valid. The cell shows `#NUM!`. The text after it is the hover message:

```text
=DYNAMICS.FREE(-1, 0.05, 1, 0, 1) -> #NUM! invalid input omega: must be finite and greater than 0
```

To catch an error in the sheet, wrap the formula in `IFERROR`. This formula shows the text `bad input` when the call fails:

```text
=IFERROR(DYNAMICS.FREE(-1, 0.05, 1, 0, 1), "bad input")
```

## Functions

All functions are in the namespace `DYNAMICS`, so a cell formula is `=DYNAMICS.<NAME>(...)`. The numbers are double precision only. A range argument is read row by row. A `{1,2;3,4}` array constant is a range with two rows and two columns. Units must be consistent: the functions do not convert units. Arguments named `n` must be whole numbers.

| Function | Excel formula | What it does |
| --- | --- | --- |
| [`free_response`](#free_response-dynamicsfree) | `DYNAMICS.FREE` | Free vibration of a single-degree-of-freedom oscillator with initial state. |
| [`central_difference`](#central_difference-dynamicscentral) | `DYNAMICS.CENTRAL` | Central difference time stepping of a damped oscillator under a load history. |
| [`rayleigh_coefficients`](#rayleigh_coefficients-dynamicsrayleigh_coefficients) | `DYNAMICS.RAYLEIGH_COEFFICIENTS` | Rayleigh damping coefficients a0 and a1 that give two target damping ratios. |
| [`rayleigh_ratio`](#rayleigh_ratio-dynamicsrayleigh_ratio) | `DYNAMICS.RAYLEIGH_RATIO` | Damping ratio that Rayleigh damping gives at one frequency. |
| [`zeta_from_decay`](#zeta_from_decay-dynamicszeta_from_decay) | `DYNAMICS.ZETA_FROM_DECAY` | Damping ratio from the decay of free vibration peaks. |
| [`zeta_from_half_power`](#zeta_from_half_power-dynamicszeta_from_half_power) | `DYNAMICS.ZETA_FROM_HALF_POWER` | Damping ratio from the half-power bandwidth. |
| [`rayleigh_damping_matrix`](#rayleigh_damping_matrix-dynamicsrayleigh_damping_matrix) | `DYNAMICS.RAYLEIGH_DAMPING_MATRIX` | Rayleigh damping matrix C = a0 M + a1 K. |
| [`modal_damping_matrix`](#modal_damping_matrix-dynamicsmodal_damping_matrix) | `DYNAMICS.MODAL_DAMPING_MATRIX` | Damping matrix from modal damping ratios. |
| [`modal_damping_ratios`](#modal_damping_ratios-dynamicsmodal_damping_ratios) | `DYNAMICS.MODAL_DAMPING_RATIOS` | Modal damping ratios of a damping matrix. |
| [`harmonic_response`](#harmonic_response-dynamicsharmonic_response) | `DYNAMICS.HARMONIC_RESPONSE` | Steady-state response of a damped oscillator to harmonic load. |
| [`resonance_peak`](#resonance_peak-dynamicsresonance_peak) | `DYNAMICS.RESONANCE_PEAK` | Peak of the displacement amplification factor. |
| [`modes_work_len`](#modes_work_len-dynamicsmodes_work_len) | `DYNAMICS.MODES_WORK_LEN` | Length of the work area that MODES needs. |
| [`modes`](#modes-dynamicsmodes) | `DYNAMICS.MODES` | Squared circular frequencies and mode shapes of K and M. |
| [`newmark`](#newmark-dynamicsnewmark) | `DYNAMICS.NEWMARK` | Newmark time stepping of a damped oscillator. |
| [`newmark_bilinear`](#newmark_bilinear-dynamicsnewmark_bilinear) | `DYNAMICS.NEWMARK_BILINEAR` | Newmark time stepping of a bilinear oscillator. |
| [`newmark_mdof_work_len`](#newmark_mdof_work_len-dynamicsnewmark_mdof_work_len) | `DYNAMICS.NEWMARK_MDOF_WORK_LEN` | Length of the work area that NEWMARK_MDOF needs. |
| [`newmark_mdof`](#newmark_mdof-dynamicsnewmark_mdof) | `DYNAMICS.NEWMARK_MDOF` | Newmark time stepping of a multi-degree-of-freedom system. |
| [`piecewise_exact`](#piecewise_exact-dynamicspiecewise_exact) | `DYNAMICS.PIECEWISE_EXACT` | Exact response of a damped oscillator to a piecewise linear load. |
| [`piecewise_peak`](#piecewise_peak-dynamicspiecewise_peak) | `DYNAMICS.PIECEWISE_PEAK` | Peak displacement of a damped oscillator under a piecewise linear load. |
| [`energy_history`](#energy_history-dynamicsenergy_history) | `DYNAMICS.ENERGY_HISTORY` | Energy history of a damped oscillator under ground acceleration. |
| [`input_energy_spectrum`](#input_energy_spectrum-dynamicsinput_energy_spectrum) | `DYNAMICS.INPUT_ENERGY_SPECTRUM` | Input energy spectrum for a list of periods. |
| [`participation`](#participation-dynamicsparticipation) | `DYNAMICS.PARTICIPATION` | Participation factor and effective modal mass. |
| [`srss`](#srss-dynamicssrss) | `DYNAMICS.SRSS` | Square root of the sum of squared modal responses. |
| [`cqc_correlation`](#cqc_correlation-dynamicscqc_correlation) | `DYNAMICS.CQC_CORRELATION` | Correlation coefficient of two modes with common damping. |
| [`cqc`](#cqc-dynamicscqc) | `DYNAMICS.CQC` | Complete quadratic combination of modal responses. |
| [`modal_time_history`](#modal_time_history-dynamicsmodal_time_history) | `DYNAMICS.MODAL_TIME_HISTORY` | Relative displacement history from modal superposition. |
| [`modal_force_frf`](#modal_force_frf-dynamicsmodal_force_frf) | `DYNAMICS.MODAL_FORCE_FRF` | Modal displacement frequency response to a harmonic force. |
| [`modal_ground_frf`](#modal_ground_frf-dynamicsmodal_ground_frf) | `DYNAMICS.MODAL_GROUND_FRF` | Modal displacement frequency response per unit ground acceleration. |
| [`step_response`](#step_response-dynamicsstep_response) | `DYNAMICS.STEP_RESPONSE` | Unit step response from rest. |
| [`rectangular_pulse_response`](#rectangular_pulse_response-dynamicsrectangular_pulse_response) | `DYNAMICS.RECTANGULAR_PULSE_RESPONSE` | Rectangular pulse response from rest. |
| [`ramp_step_response`](#ramp_step_response-dynamicsramp_step_response) | `DYNAMICS.RAMP_STEP_RESPONSE` | Ramp to constant load response from rest. |
| [`half_sine_pulse_response`](#half_sine_pulse_response-dynamicshalf_sine_pulse_response) | `DYNAMICS.HALF_SINE_PULSE_RESPONSE` | Half-sine pulse response from rest. |
| [`triangular_pulse_response`](#triangular_pulse_response-dynamicstriangular_pulse_response) | `DYNAMICS.TRIANGULAR_PULSE_RESPONSE` | Symmetric triangular pulse response from rest. |
| [`response_spectrum`](#response_spectrum-dynamicsresponse_spectrum) | `DYNAMICS.RESPONSE_SPECTRUM` | Elastic displacement and pseudo response spectrum. |
| [`response_spectrum_total`](#response_spectrum_total-dynamicsresponse_spectrum_total) | `DYNAMICS.RESPONSE_SPECTRUM_TOTAL` | Relative velocity and total acceleration response spectrum. |
| [`ductility_demand`](#ductility_demand-dynamicsductility_demand) | `DYNAMICS.DUCTILITY_DEMAND` | Peak displacement divided by yield displacement. |
| [`yield_strength_for_ductility`](#yield_strength_for_ductility-dynamicsyield_strength_for_ductility) | `DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY` | Yield strength for a target ductility. |
| [`constant_ductility_spectrum`](#constant_ductility_spectrum-dynamicsconstant_ductility_spectrum) | `DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM` | Yield strength spectrum for constant ductility. |
| [`sdof_from_period`](#sdof_from_period-dynamicssdof_from_period) | `DYNAMICS.SDOF_FROM_PERIOD` | Natural frequency and damping ratio from the period. |
| [`sdof_from_mass_stiffness`](#sdof_from_mass_stiffness-dynamicssdof_from_mass_stiffness) | `DYNAMICS.SDOF_FROM_MASS_STIFFNESS` | Natural frequency and damping ratio from mass, stiffness and damping. |
| [`sdof_period`](#sdof_period-dynamicssdof_period) | `DYNAMICS.SDOF_PERIOD` | Natural period of an oscillator. |
| [`sdof_damped_omega`](#sdof_damped_omega-dynamicssdof_damped_omega) | `DYNAMICS.SDOF_DAMPED_OMEGA` | Damped circular frequency of an oscillator. |

### `free_response` (`=DYNAMICS.FREE`)

- **In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.
- **Call:** `=DYNAMICS.FREE(omega, zeta, u0, v0, t)`. Free vibration of a single-degree-of-freedom oscillator with initial state. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `u0` | number | length units | Initial displacement | any finite value |
  | `v0` | number | length units per second | Initial velocity | any finite value |
  | `t` | number | seconds | Time | 0 or more |

- **Result:** One row: displacement u, velocity v, acceleration a. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.FREE(-1, 0.05, 1, 0, 1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.FREE(2, 0.05, 1, 0, 1) -> -0.333248986081 -1.64947455893 1.66289085611
  ```
- **Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `central_difference` (`=DYNAMICS.CENTRAL`)

- **In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.
- **Call:** `=DYNAMICS.CENTRAL(omega, zeta, dt, u0, v0, p)`. Central difference time stepping of a damped oscillator under a load history. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `dt` | number | seconds | Time step | above 0 |
  | `u0` | number | length units | Initial displacement | any finite value |
  | `v0` | number | length units per second | Initial velocity | any finite value |
  | `p` | range | length/s2 | Load per unit mass | a nonempty finite range read row by row |

- **Result:** A column of u, v, a per step: length, length/s, length/s2. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.CENTRAL(-1, 0.05, 0.1, 1, 0, {1;1;1;1})` shows `#NUM! invalid input omega: must be finite and greater than 0`. `#VALUE!` (unstable): the time step `dt` is too large for `omega`. Use a smaller `dt`. The hover text can be empty.
- **Example:**

  ```text
  =DYNAMICS.CENTRAL(2, 0.05, 0.1, 1, 0, {1;1;1;1}) -> 1.00000000000 ; 0.00000000000 ; -3.00000000000 ; 0.985000000000 ; -0.294059405941 ; -2.88118811881 ; 0.941188118812 ; -0.570649936281 ; -2.65062248799 ; 0.870870012744 ; -0.819163428940 ; -2.31964736519
  ```
- **Method:** It uses the explicit central difference formulas.

### `rayleigh_coefficients` (`=DYNAMICS.RAYLEIGH_COEFFICIENTS`)

- **In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.
- **Call:** `=DYNAMICS.RAYLEIGH_COEFFICIENTS(omegaI, omegaJ, zetaI, zetaJ)`. Rayleigh damping coefficients a0 and a1 that give two target damping ratios. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omegaI` | number | rad/s | First circular frequency | above 0 |
  | `omegaJ` | number | rad/s | Second circular frequency | above 0 |
  | `zetaI` | number | none | Damping ratio at the first frequency | any finite value |
  | `zetaJ` | number | none | Damping ratio at the second frequency | any finite value |

- **Result:** One row: a0 in 1/s, a1 in s. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RAYLEIGH_COEFFICIENTS(-1, 8, 0.05, 0.05)` shows `#NUM! invalid input omega_i: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RAYLEIGH_COEFFICIENTS(2, 8, 0.05, 0.05) -> 0.160000000000 0.0100000000000
  ```
- **Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `rayleigh_ratio` (`=DYNAMICS.RAYLEIGH_RATIO`)

- **In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.
- **Call:** `=DYNAMICS.RAYLEIGH_RATIO(a0, a1, omega)`. Damping ratio that Rayleigh damping gives at one frequency. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a0` | number | 1/s | Mass-proportional coefficient | any finite value |
  | `a1` | number | s | Stiffness-proportional coefficient | any finite value |
  | `omega` | number | rad/s | Circular frequency | above 0 |

- **Result:** Damping ratio, dimensionless. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RAYLEIGH_RATIO(0.16, 0.01, -1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RAYLEIGH_RATIO(0.16, 0.01, 2) -> 0.0500000000000
  ```
- **Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `zeta_from_decay` (`=DYNAMICS.ZETA_FROM_DECAY`)

- **In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.
- **Call:** `=DYNAMICS.ZETA_FROM_DECAY(uFirst, uLast, cycles)`. Damping ratio from the decay of free vibration peaks. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `uFirst` | number | length units | First peak amplitude | above 0 |
  | `uLast` | number | length units | Last peak amplitude | above 0 and no greater than uFirst |
  | `cycles` | number | none | Number of cycles between the peaks | a whole number from 1 to 16777216 |

- **Result:** Damping ratio, dimensionless. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.ZETA_FROM_DECAY(-1, 0.5, 3)` shows `#NUM! invalid input u_first: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.ZETA_FROM_DECAY(1, 0.5, 3) -> 0.0367477628135
  ```
- **Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `zeta_from_half_power` (`=DYNAMICS.ZETA_FROM_HALF_POWER`)

- **In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.
- **Call:** `=DYNAMICS.ZETA_FROM_HALF_POWER(f1, f2)`. Damping ratio from the half-power bandwidth. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f1` | number | Hz | Lower half-power frequency | above 0 |
  | `f2` | number | Hz | Upper half-power frequency | above f1 |

- **Result:** Damping ratio, dimensionless. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.ZETA_FROM_HALF_POWER(-1, 11)` shows `#NUM! invalid input f1: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.ZETA_FROM_HALF_POWER(9, 11) -> 0.0975898285425
  ```
- **Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `rayleigh_damping_matrix` (`=DYNAMICS.RAYLEIGH_DAMPING_MATRIX`)

- **In plain words:** Builds the damping matrix of a many-mass system from its mass matrix and its stiffness matrix. Use it when you know the two Rayleigh coefficients and want the matrix.
- **Call:** `=DYNAMICS.RAYLEIGH_DAMPING_MATRIX(a0, a1, n, m, k)`. Rayleigh damping matrix C = a0 M + a1 K. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a0` | number | 1/s | Mass-proportional coefficient | any finite value |
  | `a1` | number | s | Stiffness-proportional coefficient | any finite value |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |
  | `m` | range | mass units | Mass matrix | a finite n by n range |
  | `k` | range | force/length | Stiffness matrix | a finite n by n range |

- **Result:** A column of n*n damping entries in mass/s, in row-major order. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RAYLEIGH_DAMPING_MATRIX(0.16, 0.01, 0, {2,0;0,1}, {600,-200;-200,200})` shows `#NUM! invalid input n: invalid order`.
- **Example:**

  ```text
  =DYNAMICS.RAYLEIGH_DAMPING_MATRIX(0.16, 0.01, 2, {2,0;0,1}, {600,-200;-200,200}) -> 6.32000000000 ; -2.00000000000 ; -2.00000000000 ; 2.16000000000
  ```
- **Method:** It computes C = a0 M + a1 K, entry by entry.

### `modal_damping_matrix` (`=DYNAMICS.MODAL_DAMPING_MATRIX`)

- **In plain words:** Builds the damping matrix of a many-mass system from a damping ratio for each mode. Use it when you want a different damping ratio in each mode.
- **Call:** `=DYNAMICS.MODAL_DAMPING_MATRIX(n, m, phi, omega2, zeta)`. Damping matrix from modal damping ratios. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |
  | `m` | range | mass units | Mass matrix | a finite n by n range |
  | `phi` | range | 1/sqrt(mass) | Mass-normalized mode shapes | a finite n by n range |
  | `omega2` | range | rad2/s2 | Squared circular frequencies | n finite values above 0 |
  | `zeta` | range | none | Modal damping ratios | n finite values of 0 or more |

- **Result:** A column of n*n damping entries in mass/s, in row-major order. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODAL_DAMPING_MATRIX(0, {1,0;0,1}, {1,0;0,1}, {4,9}, {0.05,0.05})` shows `#NUM! invalid input n: invalid order`.
- **Example:**

  ```text
  =DYNAMICS.MODAL_DAMPING_MATRIX(2, {1,0;0,1}, {1,0;0,1}, {4,9}, {0.05,0.05}) -> 0.200000000000 ; 0.00000000000 ; 0.00000000000 ; 0.300000000000
  ```
- **Method:** It sums the damping of each mode, rebuilt with the mass matrix and the mass-normalized mode shapes.

### `modal_damping_ratios` (`=DYNAMICS.MODAL_DAMPING_RATIOS`)

- **In plain words:** Tells you the damping ratio that a damping matrix gives in each mode. Use it to check a damping matrix.
- **Call:** `=DYNAMICS.MODAL_DAMPING_RATIOS(n, c, phi, omega2)`. Modal damping ratios of a damping matrix. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |
  | `c` | range | mass/s | Damping matrix | a finite n by n range |
  | `phi` | range | 1/sqrt(mass) | Mass-normalized mode shapes | a finite n by n range |
  | `omega2` | range | rad2/s2 | Squared circular frequencies | n finite values above 0 |

- **Result:** A column of n damping ratios, dimensionless. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODAL_DAMPING_RATIOS(0, {0.4,0;0,0.3}, {1,0;0,1}, {4,9})` shows `#NUM! invalid input n: invalid order`.
- **Example:**

  ```text
  =DYNAMICS.MODAL_DAMPING_RATIOS(2, {0.4,0;0,0.3}, {1,0;0,1}, {4,9}) -> 0.100000000000 ; 0.0500000000000
  ```
- **Method:** It projects the damping matrix onto each mass-normalized mode shape and divides by twice the natural frequency.

### `harmonic_response` (`=DYNAMICS.HARMONIC_RESPONSE`)

- **In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.
- **Call:** `=DYNAMICS.HARMONIC_RESPONSE(zeta, r)`. Steady-state response of a damped oscillator to harmonic load. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `r` | number | none | Frequency ratio | 0 or more |

- **Result:** One row: rd, phase in rad, rv, ra, tr (dimensionless factors). The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.HARMONIC_RESPONSE(-1, 1)` shows `#NUM! invalid input zeta: must be finite and not negative`. `#NUM!` with the text `undamped resonance has no finite steady state`: `zeta` is 0 and `r` is 1. Use a `zeta` above 0, or an `r` other than 1.
- **Example:**

  ```text
  =DYNAMICS.HARMONIC_RESPONSE(0.05, 1) -> 10.0000000000 1.57079632679 10.0000000000 10.0000000000 10.0498756211
  ```
- **Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `resonance_peak` (`=DYNAMICS.RESONANCE_PEAK`)

- **In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.
- **Call:** `=DYNAMICS.RESONANCE_PEAK(zeta)`. Peak of the displacement amplification factor. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | above 0 |

- **Result:** One row: frequency ratio r and amplification rd, dimensionless. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RESONANCE_PEAK(-1)` shows `#NUM! invalid input zeta: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RESONANCE_PEAK(0.1) -> 0.989949493661 5.02518907630
  ```
- **Method:** It uses the closed-form place of the maximum of the displacement factor.

### `modes_work_len` (`=DYNAMICS.MODES_WORK_LEN`)

- **In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.
- **Call:** `=DYNAMICS.MODES_WORK_LEN(n)`. Length of the work area that MODES needs. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |

- **Result:** Number of values. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODES_WORK_LEN(0)` shows `0.00000000000`.
- **Example:**

  ```text
  =DYNAMICS.MODES_WORK_LEN(3) -> 27.0000000000
  ```
- **Method:** It multiplies 3 by `n` by `n`.

### `modes` (`=DYNAMICS.MODES`)

- **In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.
- **Call:** `=DYNAMICS.MODES(n, k, m)`. Squared circular frequencies and mode shapes of K and M. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |
  | `k` | range | force/length | Stiffness matrix | a finite n by n range |
  | `m` | range | mass units | Mass matrix | a finite n by n range |

- **Result:** A column: n values omega2 in rad2/s2, then the mode shapes row by row. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODES(0, {2,-1;-1,2}, {1,0;0,1})` shows `#NUM! invalid input n: order must be positive and fit in usize`. `#VALUE!` (not positive definite): the mass matrix `m` is not positive definite. Check that every mass is above 0. A range with fewer cells than `n` needs gives `#VALUE!` with the text `too few values`; fix the size of the range. `#NUM!` (not converged) shows when the iteration does not end; check the matrices for very large or very small entries.
- **Example:**

  ```text
  =DYNAMICS.MODES(2, {2,-1;-1,2}, {1,0;0,1}) -> 1.00000000000 ; 3.00000000000 ; 0.707106781187 ; 0.707106781187 ; 0.707106781187 ; -0.707106781187
  ```
- **Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `newmark` (`=DYNAMICS.NEWMARK`)

- **In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.
- **Call:** `=DYNAMICS.NEWMARK(omega, zeta, gamma, beta, dt, u0, v0, p)`. Newmark time stepping of a damped oscillator. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `gamma` | number | none | Newmark gamma | finite and above 0 |
  | `beta` | number | none | Newmark beta | finite and above 0 |
  | `dt` | number | seconds | Time step | above 0 |
  | `u0` | number | length units | Initial displacement | any finite value |
  | `v0` | number | length units per second | Initial velocity | any finite value |
  | `p` | range | length/s2 | Load per unit mass | a nonempty finite range read row by row |

- **Result:** A column of u, v, a per step: length, length/s, length/s2. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.NEWMARK(-1, 0.05, 0.5, 0.25, 0.1, 0, 0, {1;1;1;1})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.NEWMARK(2, 0.05, 0.5, 0.25, 0.1, 0, 0, {1;1;1;1}) -> 0.00000000000 ; 0.00000000000 ; 1.00000000000 ; 0.00490196078431 ; 0.0980392156863 ; 0.960784313725 ; 0.0193194925029 ; 0.190311418685 ; 0.884659746251 ; 0.0425006219327 ; 0.273311169912 ; 0.775335278287
  ```
- **Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `newmark_bilinear` (`=DYNAMICS.NEWMARK_BILINEAR`)

- **In plain words:** Tells you how a system moves under a load when its spring stops getting stiffer after a yield force. Use it for a load that is strong enough to bend the spring for good.
- **Call:** `=DYNAMICS.NEWMARK_BILINEAR(omega, zeta, yieldForce, hardening, dt, p)`. Newmark time stepping of a bilinear oscillator. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Initial circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `yieldForce` | number | none | Yield force per unit mass | above 0 |
  | `hardening` | number | none | Post-yield stiffness ratio | finite and between 0 and 1 |
  | `dt` | number | seconds | Time step | above 0 |
  | `p` | range | length/s2 | Load per unit mass | a nonempty finite range read row by row |

- **Result:** A column of u, v, a, fs per step: length, length/s, length/s2, force/mass. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.NEWMARK_BILINEAR(-1, 0.05, 1, 0.1, 0.1, {2;2;2;2})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.NEWMARK_BILINEAR(2, 0.05, 1, 0.1, 0.1, {2;2;2;2}) -> 0.00000000000 ; 0.00000000000 ; 2.00000000000 ; 0.00000000000 ; 0.00980392156863 ; 0.196078431373 ; 1.92156862745 ; 0.0392156862745 ; 0.0386389850058 ; 0.380622837370 ; 1.76931949250 ; 0.154555940023 ; 0.0850012438655 ; 0.546622339824 ; 1.55067055657 ; 0.340004975462
  ```
- **Method:** It uses the Newmark time stepping method with a spring that has two straight slopes, with an iteration at each step.

### `newmark_mdof_work_len` (`=DYNAMICS.NEWMARK_MDOF_WORK_LEN`)

- **In plain words:** Tells you how many numbers of work space the many-mass Newmark step needs. Use it to size the work space.
- **Call:** `=DYNAMICS.NEWMARK_MDOF_WORK_LEN(n)`. Length of the work area that NEWMARK_MDOF needs. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |

- **Result:** Number of values. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.NEWMARK_MDOF_WORK_LEN(0)` shows `0.00000000000`.
- **Example:**

  ```text
  =DYNAMICS.NEWMARK_MDOF_WORK_LEN(2) -> 12.0000000000
  ```
- **Method:** It counts the numbers that the Newmark step for a system with n masses needs.

### `newmark_mdof` (`=DYNAMICS.NEWMARK_MDOF`)

- **In plain words:** Tells you how a system with many masses moves under a force history. Use it when the system has more than one mass and you know the mass, damping and stiffness matrices.
- **Call:** `=DYNAMICS.NEWMARK_MDOF(n, dt, m, c, k, u0, v0, p)`. Newmark time stepping of a multi-degree-of-freedom system. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of degrees of freedom | a whole number from 1 to 16777216 |
  | `dt` | number | seconds | Time step | above 0 |
  | `m` | range | mass units | Mass matrix | a finite n by n range |
  | `c` | range | mass/s | Damping matrix | a finite n by n range |
  | `k` | range | force/length | Stiffness matrix | a finite n by n range |
  | `u0` | range | length units | Initial displacements | n finite values |
  | `v0` | range | length/s | Initial velocities | n finite values |
  | `p` | range | none | Force history | a nonempty finite range read row by row, n values per step |

- **Result:** A column of u, v, a blocks per step in length, length/s, length/s2. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.NEWMARK_MDOF(0, 0.1, {1,0;0,1}, {0.1,0;0,0.1}, {2,-1;-1,2}, {0,0}, {0,0}, {1,0;1,0;1,0})` shows `#NUM! invalid input n: invalid matrix order`. `#VALUE!`: a matrix is not positive definite (for example the mass matrix has a negative mass). Fix the matrix. The hover text can be empty.
- **Example:**

  ```text
  =DYNAMICS.NEWMARK_MDOF(2, 0.1, {1,0;0,1}, {0.1,0;0,0.1}, {2,-1;-1,2}, {0,0}, {0,0}, {1,0;1,0;1,0}) -> 0.00000000000 ; 0.00000000000 ; 0.00000000000 ; 0.00000000000 ; 1.00000000000 ; 0.00000000000 ; 0.00495052538063 ; 0.0000122537756946 ; 0.0990105076127 ; 0.000245075513893 ; 0.980210152253 ; 0.00490151027785 ; 0.0196552970628 ; 0.0000973028546461 ; 0.195084926032 ; 0.00145590606514 ; 0.941278216126 ; 0.0193151007470
  ```
- **Method:** It uses the Newmark time stepping method with the matrices of the whole system.

### `piecewise_exact` (`=DYNAMICS.PIECEWISE_EXACT`)

- **In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.
- **Call:** `=DYNAMICS.PIECEWISE_EXACT(omega, zeta, dt, u0, v0, p)`. Exact response of a damped oscillator to a piecewise linear load. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `dt` | number | seconds | Time step | above 0 |
  | `u0` | number | length units | Initial displacement | any finite value |
  | `v0` | number | length units per second | Initial velocity | any finite value |
  | `p` | range | length/s2 | Load per unit mass | a nonempty finite range read row by row |

- **Result:** A column of u, v, a per step: length, length/s, length/s2. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.PIECEWISE_EXACT(-1, 0.05, 0.1, 0, 0, {0;1;1;0})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.PIECEWISE_EXACT(2, 0.05, 0.1, 0, 0, {0;1;1;0}) -> 0.00000000000 ; 0.00000000000 ; 0.00000000000 ; 0.00165505849899 ; 0.0495032068838 ; 0.983479124627 ; 0.0114411439633 ; 0.145246098745 ; 0.925186204398 ; 0.0287945074310 ; 0.183856964633 ; -0.151949422650
  ```
- **Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `piecewise_peak` (`=DYNAMICS.PIECEWISE_PEAK`)

- **In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.
- **Call:** `=DYNAMICS.PIECEWISE_PEAK(omega, zeta, dt, p)`. Peak displacement of a damped oscillator under a piecewise linear load. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `dt` | number | seconds | Time step | above 0 |
  | `p` | range | length/s2 | Load per unit mass | a nonempty finite range read row by row |

- **Result:** Peak absolute displacement in length units. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.PIECEWISE_PEAK(-1, 0.05, 0.1, {0;1;1;0})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.PIECEWISE_PEAK(2, 0.05, 0.1, {0;1;1;0}) -> 0.0287945074310
  ```
- **Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `energy_history` (`=DYNAMICS.ENERGY_HISTORY`)

- **In plain words:** Tells you how the energy of a one-mass system changes during a ground movement. Use it to see how much energy goes into the movement, the damping and the spring.
- **Call:** `=DYNAMICS.ENERGY_HISTORY(omega, zeta, dt, ag)`. Energy history of a damped oscillator under ground acceleration. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `dt` | number | seconds | Time step | above 0 |
  | `ag` | range | length/s2 | Ground acceleration | a nonempty finite range read row by row |

- **Result:** A column of kinetic, damping, strain, input energy per step, in length2/s2. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.ENERGY_HISTORY(-1, 0.05, 0.1, {0;0.5;-0.5;0.25;0})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.ENERGY_HISTORY(2, 0.05, 0.1, {0;0.5;-0.5;0.25;0}) -> 0.00000000000 ; 0.00000000000 ; 0.00000000000 ; 0.00000000000 ; 0.000306320936473 ; 0.00000612641872946 ; 0.00000136960931754 ; 0.000618790086048 ; 0.000267263558349 ; 0.0000175981086259 ; 0.0000330567997554 ; 0.000659584109881 ; 0.0000366487179983 ; 0.0000236763541528 ; 0.0000504999008151 ; 0.000188605449869 ; 0.000170346600224 ; 0.0000278162605173 ; 0.0000868889779268 ; 0.000295622852073
  ```
- **Method:** It uses the exact solution for a load that is a straight line between samples, and then adds the energy terms at each sample.

### `input_energy_spectrum` (`=DYNAMICS.INPUT_ENERGY_SPECTRUM`)

- **In plain words:** Tells you how much energy a ground movement puts into systems with different periods. Use it to compare a record against many systems at once.
- **Call:** `=DYNAMICS.INPUT_ENERGY_SPECTRUM(dt, zeta, periods, ag)`. Input energy spectrum for a list of periods. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dt` | number | seconds | Time step | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `periods` | range | seconds | Periods | above 0, a range read row by row |
  | `ag` | range | length/s2 | Ground acceleration | a nonempty finite range read row by row |

- **Result:** A column of peak input energy (length2/s2), equivalent velocity (length/s) per period. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.INPUT_ENERGY_SPECTRUM(-1, 0.05, {0.5;1}, {0;0.5;-0.5;0.25;0})` shows `#NUM! invalid input dt: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.INPUT_ENERGY_SPECTRUM(0.1, 0.05, {0.5;1}, {0;0.5;-0.5;0.25;0}) -> 0.00129244400649 ; 0.0508417939590 ; 0.000860117669241 ; 0.0414757198670
  ```
- **Method:** It runs the energy history of one system for each period and keeps the largest input energy.

### `participation` (`=DYNAMICS.PARTICIPATION`)

- **In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.
- **Call:** `=DYNAMICS.PARTICIPATION(n, m, phi, iota)`. Participation factor and effective modal mass. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number | none | Number of modes | a whole number from 1 to 16777216 |
  | `m` | range | mass units | Mass matrix | n by n finite values read row by row |
  | `phi` | range | consistent units | Mode shape | n finite values; positive modal mass |
  | `iota` | range | none | Influence vector | n finite dimensionless values |

- **Result:** One row: gamma (inverse phi units), effective mass (mass). The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.PARTICIPATION(0, {2,0;0,1}, {0.5,1}, {1,1})` shows `#NUM! invalid input n: must be at least 1`. `#NUM!` with the text `modal mass must be positive`: `phi` and `m` give a modal mass of 0 or less. Fix `phi` or `m`.
- **Example:**

  ```text
  =DYNAMICS.PARTICIPATION(2, {2,0;0,1}, {0.5,1}, {1,1}) -> 1.33333333333 2.66666666667
  ```
- **Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

### `srss` (`=DYNAMICS.SRSS`)

- **In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.
- **Call:** `=DYNAMICS.SRSS(r)`. Square root of the sum of squared modal responses. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | range | consistent units | Modal responses | nonempty and finite |

- **Result:** Combined response in the units of r. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.SRSS({3,4}) -> 5.00000000000
  ```
- **Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `cqc_correlation` (`=DYNAMICS.CQC_CORRELATION`)

- **In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.
- **Call:** `=DYNAMICS.CQC_CORRELATION(beta, zeta)`. Correlation coefficient of two modes with common damping. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `beta` | number | none | Frequency ratio | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and above 0 |

- **Result:** Dimensionless correlation coefficient. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.CQC_CORRELATION(-1, 0.05)` shows `#NUM! invalid input beta: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.CQC_CORRELATION(0.9, 0.05) -> 0.473027683238
  ```
- **Method:** It uses the closed-form CQC formula for equal damping.

### `cqc` (`=DYNAMICS.CQC`)

- **In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.
- **Call:** `=DYNAMICS.CQC(zeta, r, omega)`. Complete quadratic combination of modal responses. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | finite and above 0 |
  | `r` | range | consistent units | Modal responses | nonempty and finite |
  | `omega` | range | rad/s | Modal circular frequencies | positive finite values matching r |

- **Result:** Combined response in the units of r. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.CQC(-1, {3,4}, {2,2.2})` shows `#NUM! invalid input zeta: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.CQC(0.05, {3,4}, {2,2.2}) -> 6.12839025861
  ```
- **Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

### `modal_time_history` (`=DYNAMICS.MODAL_TIME_HISTORY`)

- **In plain words:** Tells you how far one degree of freedom of a many-mass system moves at each time step during a ground movement. Use it when you know the modes of the system.
- **Call:** `=DYNAMICS.MODAL_TIME_HISTORY(zeta, dt, n, dof, omega2, phi, gamma, ag)`. Relative displacement history from modal superposition. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `dt` | number | seconds | Sample interval | finite and above 0 |
  | `n` | number | none | Number of modes | a whole number from 1 to 16777216 |
  | `dof` | number | none | Degree of freedom | a whole number from 0 to n minus 1 |
  | `omega2` | range | rad2/s2 | Squared modal frequencies | n finite values above 0 |
  | `phi` | range | 1/sqrt(mass) | Mode shapes | n by n finite values read row by row |
  | `gamma` | range | sqrt(mass) | Participation factors | n finite values |
  | `ag` | range | length/s2 | Ground acceleration | nonempty finite range read row by row |

- **Result:** A column of relative displacements in length units. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODAL_TIME_HISTORY(-1, 0.1, 2, 0, {4,9}, {1,0;0,1}, {1,1}, {0;1;0;-1})` shows `#NUM! invalid input zeta: must be finite and not negative`.
- **Example:**

  ```text
  =DYNAMICS.MODAL_TIME_HISTORY(0.05, 0.1, 2, 0, {4,9}, {1,0;0,1}, {1,1}, {0;1;0;-1}) -> 0.00000000000 ; -0.00165505849899 ; -0.00978608546431 ; -0.0173533634677
  ```
- **Method:** It adds up the exact response of each mode, weighted by its participation factor and mode shape.

### `modal_force_frf` (`=DYNAMICS.MODAL_FORCE_FRF`)

- **In plain words:** Tells you how far each degree of freedom of a many-mass system moves when a force goes up and down at one frequency. Use it to find the response of the system to a machine force.
- **Call:** `=DYNAMICS.MODAL_FORCE_FRF(zeta, w, n, omega2, phi, force)`. Modal displacement frequency response to a harmonic force. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `w` | number | rad/s | Excitation frequency | finite and 0 or more; no undamped resonance |
  | `n` | number | none | Number of modes | a whole number from 1 to 16777216 |
  | `omega2` | range | rad2/s2 | Squared modal frequencies | n finite values above 0 |
  | `phi` | range | 1/sqrt(mass) | Mode shapes | n by n finite values read row by row |
  | `force` | range | force units | Force vector | n finite values |

- **Result:** A column of real, imaginary displacement pairs in length units. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODAL_FORCE_FRF(-1, 1, 2, {4,9}, {1,0;0,1}, {1,0})` shows `#NUM! invalid input zeta: must be finite and not negative`. `#NUM!` with the text `undamped resonance`: `zeta` is 0 and `w` equals a natural frequency. Use a `zeta` above 0 or another `w`.
- **Example:**

  ```text
  =DYNAMICS.MODAL_FORCE_FRF(0.05, 1, 2, {4,9}, {1,0;0,1}, {1,0}) -> 0.331858407080 ; -0.0221238938053 ; 0.00000000000 ; 0.00000000000
  ```
- **Method:** It adds up the steady-state response of each mode to the force.

### `modal_ground_frf` (`=DYNAMICS.MODAL_GROUND_FRF`)

- **In plain words:** Tells you how far each degree of freedom of a many-mass system moves, relative to the ground, when the ground shakes at one frequency. Use it to find the response of the system to a steady ground shake.
- **Call:** `=DYNAMICS.MODAL_GROUND_FRF(zeta, w, n, omega2, phi, gamma)`. Modal displacement frequency response per unit ground acceleration. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `w` | number | rad/s | Excitation frequency | finite and 0 or more; no undamped resonance |
  | `n` | number | none | Number of modes | a whole number from 1 to 16777216 |
  | `omega2` | range | rad2/s2 | Squared modal frequencies | n finite values above 0 |
  | `phi` | range | 1/sqrt(mass) | Mode shapes | n by n finite values read row by row |
  | `gamma` | range | sqrt(mass) | Participation factors | n finite values |

- **Result:** A column of real, imaginary relative displacement pairs in s2. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.MODAL_GROUND_FRF(-1, 1, 2, {4,9}, {1,0;0,1}, {1,1})` shows `#NUM! invalid input zeta: must be finite and not negative`. `#NUM!` with the text `undamped resonance`: `zeta` is 0 and `w` equals a natural frequency. Use a `zeta` above 0 or another `w`.
- **Example:**

  ```text
  =DYNAMICS.MODAL_GROUND_FRF(0.05, 1, 2, {4,9}, {1,0;0,1}, {1,1}) -> -0.331858407080 ; 0.0221238938053 ; -0.124824465595 ; 0.00468091745982
  ```
- **Method:** It adds up the steady-state response of each mode to a ground acceleration of 1.

### `step_response` (`=DYNAMICS.STEP_RESPONSE`)

- **In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.
- **Call:** `=DYNAMICS.STEP_RESPONSE(omega, zeta, t)`. Unit step response from rest. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `t` | number | seconds | Time | finite and 0 or more |

- **Result:** One row: u (dimensionless), v (1/s), per unit static deflection. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.STEP_RESPONSE(-1, 0.05, 1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.STEP_RESPONSE(2, 0.05, 1) -> 1.33324898608 1.64947455893
  ```
- **Method:** It adds 1 to the free response that starts at minus 1.

### `rectangular_pulse_response` (`=DYNAMICS.RECTANGULAR_PULSE_RESPONSE`)

- **In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.
- **Call:** `=DYNAMICS.RECTANGULAR_PULSE_RESPONSE(omega, zeta, td, t)`. Rectangular pulse response from rest. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `td` | number | seconds | Pulse duration | finite and above 0 |
  | `t` | number | seconds | Time | finite and 0 or more |

- **Result:** One row: u (dimensionless), v (1/s), per unit static deflection. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RECTANGULAR_PULSE_RESPONSE(-1, 0.05, 0.5, 1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RECTANGULAR_PULSE_RESPONSE(2, 0.05, 0.5, 1) -> 0.888240706698 0.0478943442216
  ```
- **Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `ramp_step_response` (`=DYNAMICS.RAMP_STEP_RESPONSE`)

- **In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.
- **Call:** `=DYNAMICS.RAMP_STEP_RESPONSE(omega, zeta, tr, t)`. Ramp to constant load response from rest. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `tr` | number | seconds | Rise time | finite and above 0 |
  | `t` | number | seconds | Time | finite and 0 or more |

- **Result:** One row: u (dimensionless), v (1/s), per unit static deflection. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RAMP_STEP_RESPONSE(-1, 0.05, 0.5, 1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RAMP_STEP_RESPONSE(2, 0.05, 0.5, 1) -> 0.887228757219 1.77648141340
  ```
- **Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `half_sine_pulse_response` (`=DYNAMICS.HALF_SINE_PULSE_RESPONSE`)

- **In plain words:** Tells you how a system moves from rest when a load rises and falls like half a sine wave. Use it for a short blow, for example an impact.
- **Call:** `=DYNAMICS.HALF_SINE_PULSE_RESPONSE(omega, zeta, td, t)`. Half-sine pulse response from rest. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `td` | number | seconds | Pulse duration | finite and above 0 |
  | `t` | number | seconds | Time | finite and 0 or more |

- **Result:** One row: u (dimensionless), v (1/s), per unit static deflection. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.HALF_SINE_PULSE_RESPONSE(-1, 0.05, 0.5, 1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.HALF_SINE_PULSE_RESPONSE(2, 0.05, 0.5, 1) -> 0.575920887973 0.0289109202507
  ```
- **Method:** It uses the closed-form solution for a half-sine load, in a form that works during and after the pulse.

### `triangular_pulse_response` (`=DYNAMICS.TRIANGULAR_PULSE_RESPONSE`)

- **In plain words:** Tells you how a system moves from rest when a load rises in a straight line and then falls in a straight line. Use it for a short blow with a pointed shape.
- **Call:** `=DYNAMICS.TRIANGULAR_PULSE_RESPONSE(omega, zeta, td, t)`. Symmetric triangular pulse response from rest. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `td` | number | seconds | Pulse duration | finite and above 0 |
  | `t` | number | seconds | Time | finite and 0 or more |

- **Result:** One row: u (dimensionless), v (1/s), per unit static deflection. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.TRIANGULAR_PULSE_RESPONSE(-1, 0.05, 0.5, 1)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.TRIANGULAR_PULSE_RESPONSE(2, 0.05, 0.5, 1) -> 0.453633914107 0.0225073386716
  ```
- **Method:** It uses the closed-form solution for a symmetric triangular load, in a form that works during and after the pulse.

### `response_spectrum` (`=DYNAMICS.RESPONSE_SPECTRUM`)

- **In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.
- **Call:** `=DYNAMICS.RESPONSE_SPECTRUM(dt, zeta, periods, ag)`. Elastic displacement and pseudo response spectrum. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dt` | number | seconds | Sample interval | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `periods` | range | seconds | Periods | nonempty finite range with each value above 0 |
  | `ag` | range | length/s2 | Ground acceleration | nonempty finite range read row by row |

- **Result:** A column of SD (length), PSV (length/s), PSA (length/s2) per period. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RESPONSE_SPECTRUM(-1, 0.05, {0.5;1}, {0;1;0.5;-1;0;0.5})` shows `#NUM! invalid input dt: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RESPONSE_SPECTRUM(0.1, 0.05, {0.5;1}, {0;1;0.5;-1;0;0.5}) -> 0.00980155796295 ; 0.123170009961 ; 1.54779999374 ; 0.0165088858945 ; 0.103728389290 ; 0.651744691526
  ```
- **Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `response_spectrum_total` (`=DYNAMICS.RESPONSE_SPECTRUM_TOTAL`)

- **In plain words:** Tells you the largest speed and the largest total acceleration of many systems with different periods under one ground record. Use it when you need the total acceleration of the mass, not only the relative movement.
- **Call:** `=DYNAMICS.RESPONSE_SPECTRUM_TOTAL(dt, zeta, periods, ag)`. Relative velocity and total acceleration response spectrum. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dt` | number | seconds | Sample interval | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `periods` | range | seconds | Periods | nonempty finite range with each value above 0 |
  | `ag` | range | length/s2 | Ground acceleration | nonempty finite range read row by row |

- **Result:** A column of SV (length/s), SA (length/s2) per period. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.RESPONSE_SPECTRUM_TOTAL(-1, 0.05, {0.5;1}, {0;1;0.5;-1;0;0.5})` shows `#NUM! invalid input dt: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.RESPONSE_SPECTRUM_TOTAL(0.1, 0.05, {0.5;1}, {0;1;0.5;-1;0;0.5}) -> 0.112079808270 ; 1.44802126763 ; 0.0970406695554 ; 0.660209325597
  ```
- **Method:** It runs the exact piecewise response of one system for each period and keeps the largest values.

### `ductility_demand` (`=DYNAMICS.DUCTILITY_DEMAND`)

- **In plain words:** Tells you how many times the largest movement of a system is the movement at which it yields. Use it to see how far past the yield point a ground record pushes the system.
- **Call:** `=DYNAMICS.DUCTILITY_DEMAND(omega, zeta, yieldForce, hardening, dt, ag)`. Peak displacement divided by yield displacement. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `yieldForce` | number | length/s2 | Yield force per unit mass | finite and above 0 |
  | `hardening` | number | [0 | Post-yield stiffness ratio, dimensionless, finite and | 1] |
  | `dt` | number | seconds | Sample interval | finite and above 0 |
  | `ag` | range | length/s2 | Ground acceleration | nonempty finite range read row by row |

- **Result:** Dimensionless ductility demand. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.DUCTILITY_DEMAND(-1, 0.05, 0.5, 0.1, 0.1, {0;1;0.5;-1;0;0.5})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.DUCTILITY_DEMAND(2, 0.05, 0.5, 0.1, 0.1, {0;1;0.5;-1;0;0.5}) -> 0.239696660637
  ```
- **Method:** It runs the bilinear Newmark steps and divides the peak displacement by the yield displacement.

### `yield_strength_for_ductility` (`=DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY`)

- **In plain words:** Tells you the yield force that a system needs so that a ground record pushes it to a target ductility. Use it to size a system for a given amount of damage.
- **Call:** `=DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY(omega, zeta, mu, hardening, dt, ag)`. Yield strength for a target ductility. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Circular frequency | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `mu` | number | none | Target ductility | finite and at least 1 |
  | `hardening` | number | [0 | Post-yield stiffness ratio, dimensionless, finite and | 1] |
  | `dt` | number | seconds | Sample interval | finite and above 0 |
  | `ag` | range | length/s2 | Ground acceleration | nonempty finite range read row by row |

- **Result:** Yield force per unit mass in length/s2. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY(-1, 0.05, 2, 0.1, 0.1, {0;1;0.5;-1;0;0.5})` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY(2, 0.05, 2, 0.1, 0.1, {0;1;0.5;-1;0;0.5}) -> 0.0617875410154
  ```
- **Method:** It searches for the yield force with a repeated calculation of the ductility demand until it matches the target.

### `constant_ductility_spectrum` (`=DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM`)

- **In plain words:** Tells you the yield force that each system in a list of periods needs so that a ground record pushes it to one target ductility. Use it to draw a strength spectrum for equal damage.
- **Call:** `=DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM(dt, zeta, mu, hardening, periods, ag)`. Yield strength spectrum for constant ductility. Give a range or an array constant for each matrix argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dt` | number | seconds | Sample interval | finite and above 0 |
  | `zeta` | number | none | Damping ratio | finite and 0 or more |
  | `mu` | number | none | Target ductility | finite and at least 1 |
  | `hardening` | number | [0 | Post-yield stiffness ratio, dimensionless, finite and | 1] |
  | `periods` | range | seconds | Periods | nonempty finite range with each value above 0 |
  | `ag` | range | length/s2 | Ground acceleration | nonempty finite range read row by row |

- **Result:** A column of yield force/mass (length/s2), yield displacement (length), reduction factor per period. The result spills into the cells below or to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM(-1, 0.05, 2, 0.1, {0.5;1}, {0;1;0.5;-1;0;0.5})` shows `#NUM! invalid input dt: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM(0.1, 0.05, 2, 0.1, {0.5;1}, {0;1;0.5;-1;0;0.5}) -> 0.597825215062 ; 0.00378577240008 ; 2.22545504730 ; 0.307433773228 ; 0.00778738844878 ; 1.87132315420
  ```
- **Method:** It finds the yield force for each period with the same search as the yield strength function.

### `sdof_from_period` (`=DYNAMICS.SDOF_FROM_PERIOD`)

- **In plain words:** Gives the natural circular frequency of an oscillator from its period. Use it when you know the period and not the frequency.
- **Call:** `=DYNAMICS.SDOF_FROM_PERIOD(period, zeta)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | number | seconds | Natural period | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |

- **Result:** One row with two cells: `omega` in rad/s and `zeta`, dimensionless.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.SDOF_FROM_PERIOD(0, 0.05)` shows `#NUM! invalid input period: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.SDOF_FROM_PERIOD(1, 0.05) -> 6.28318530718 0.0500000000000
  ```
- **Method:** It computes `omega` as 2 pi divided by the period. The damping ratio does not change.

### `sdof_from_mass_stiffness` (`=DYNAMICS.SDOF_FROM_MASS_STIFFNESS`)

- **In plain words:** Gives the natural circular frequency and the damping ratio from the mass, the stiffness and the viscous damping coefficient.
- **Call:** `=DYNAMICS.SDOF_FROM_MASS_STIFFNESS(m, k, c)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | number | mass unit | Mass | above 0 |
  | `k` | number | force per length | Stiffness | above 0 |
  | `c` | number | force time per length | Viscous damping coefficient | 0 or more |

- **Result:** One row with two cells: `omega` in rad/s and `zeta`, dimensionless.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.SDOF_FROM_MASS_STIFFNESS(0, 6, 0.3)` shows `#NUM! invalid input m: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.SDOF_FROM_MASS_STIFFNESS(1.5, 6, 0.3) -> 2.00000000000 0.0500000000000
  ```
- **Method:** It computes `omega` as the square root of `k` over `m`, and `zeta` as `c` over 2 times the square root of `k` times `m`.

### `sdof_period` (`=DYNAMICS.SDOF_PERIOD`)

- **In plain words:** Gives the natural period of an oscillator.
- **Call:** `=DYNAMICS.SDOF_PERIOD(omega, zeta)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |

- **Result:** Natural period in seconds. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.SDOF_PERIOD(-1, 0.05)` shows `#NUM! invalid input omega: must be finite and greater than 0`.
- **Example:**

  ```text
  =DYNAMICS.SDOF_PERIOD(2, 0.05) -> 3.14159265359
  ```
- **Method:** It computes 2 pi divided by `omega`.

### `sdof_damped_omega` (`=DYNAMICS.SDOF_DAMPED_OMEGA`)

- **In plain words:** Gives the damped circular frequency of an oscillator. The result is 0 for critical damping and for overdamping.
- **Call:** `=DYNAMICS.SDOF_DAMPED_OMEGA(omega, zeta)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |

- **Result:** Damped circular frequency in rad/s. The result is one cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits (see the Limits column), or it is not a finite number. Change the argument that the text names. Example: `=DYNAMICS.SDOF_DAMPED_OMEGA(2, -0.1)` shows `#NUM! invalid input zeta: must be finite and not negative`.
- **Example:**

  ```text
  =DYNAMICS.SDOF_DAMPED_OMEGA(2, 0.4) -> 1.83303027798
  ```
- **Method:** It computes `omega` times the square root of 1 minus `zeta` squared, or 0 when `zeta` is 1 or more.

## Numbers with an uncertainty

A function of this page that takes numbers can also take measured numbers. Its name has `_U` at the end. The existing formulas do not change: the same name, the same arguments and the same result. A cell holds one number, so the same name cannot also give a value with its standard deviation; this is why a second name is needed.

A plain formula and a formula with uncertainty, side by side:

```text
=DYNAMICS.RAYLEIGH_RATIO(0.1, 0.02, 3) -> 0.0466666666667
=DYNAMICS.RAYLEIGH_RATIO_U(0.1, 0.02, 3, 0.005, 0.001, 0.1) -> 0.0466666666667 0.00177256179262
```

Give the inputs in the same order as the plain function, then one standard deviation for each input in the same order. The standard deviation has the unit of its input. An empty standard deviation cell counts as 0, which means that the input is exact. The result is one row for each output with the cells value, standard deviation and note. The first cell has the same value as the plain formula. When all inputs are exact, the standard deviation is 0.

A value that is within 2 standard deviations of the limit of an input still gives the full result; the note cell says `near_limit` and names the input. A value that is outside the limit is an error, as in the plain formula. If a standard deviation is negative, infinite or not a number, the cell shows `#NUM!`. Where the formula of a function changes close to the input, an output that cannot be given with a correct standard deviation shows `#N/A` in the first two cells and the reason in the note; the other outputs are normal.

The function `Sdof::new` (C name `sdof_new`) is not a separate formula: each formula of this page takes `omega` and `zeta` as two arguments, so the pair is the system. The functions `sdof_from_period`, `sdof_from_mass_stiffness`, `sdof_period` and `sdof_damped_omega` each have a formula, with a `_U` form.

### `free_response` with uncertainty (`=DYNAMICS.FREE_U`)

- **In plain words:** Free shake with uncertain inputs with measured inputs. It does the same calculation as `=DYNAMICS.FREE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.FREE_U(omega, zeta, u0, v0, t, sdOmega, sdZeta, sdU0, sdV0, sdT)`. The result has rows u, v, a; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `u0` | number | length units | Initial displacement | any finite value |
  | `v0` | number | length units per second | Initial velocity | any finite value |
  | `t` | number | seconds | Time | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdU0` | number | length units | Standard deviation of `u0`; an empty cell counts as 0 | 0 or more |
  | `sdV0` | number | length units per second | Standard deviation of `v0`; an empty cell counts as 0 | 0 or more |
  | `sdT` | number | seconds | Standard deviation of `t`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows u, v, a) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.FREE_U(2, 0.05, 1, 0, 1, 0, 0.002, 0.01, 0, 0.01) -> -0.333248986081 0.0171212755979 ; -1.64947455893 0.0242500592745 ; 1.66289085611 0.0648259912478
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `rayleigh_coefficients` with uncertainty (`=DYNAMICS.RAYLEIGH_COEFFICIENTS_U`)

- **In plain words:** Rayleigh damping coefficients with measured inputs. It does the same calculation as `=DYNAMICS.RAYLEIGH_COEFFICIENTS` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.RAYLEIGH_COEFFICIENTS_U(omegaI, omegaJ, zetaI, zetaJ, sdOmegaI, sdOmegaJ, sdZetaI, sdZetaJ)`. The result has rows a0, a1; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omegaI` | number | rad/s | First circular frequency | above 0 |
  | `omegaJ` | number | rad/s | Second circular frequency | above 0, not equal to omegaI |
  | `zetaI` | number | none | Damping ratio at the first frequency | 0 or more |
  | `zetaJ` | number | none | Damping ratio at the second frequency | 0 or more |
  | `sdOmegaI` | number | rad/s | Standard deviation of `omegaI`; an empty cell counts as 0 | 0 or more |
  | `sdOmegaJ` | number | rad/s | Standard deviation of `omegaJ`; an empty cell counts as 0 | 0 or more |
  | `sdZetaI` | number | none | Standard deviation of `zetaI`; an empty cell counts as 0 | 0 or more |
  | `sdZetaJ` | number | none | Standard deviation of `zetaJ`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows a0, a1) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.RAYLEIGH_COEFFICIENTS_U(6, 20, 0.05, 0.03, 0.1, 0.1, 0.002, 0.002) -> 0.540659340659 0.0289116469209 ; 0.00164835164835 0.000230518968544
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `rayleigh_ratio` with uncertainty (`=DYNAMICS.RAYLEIGH_RATIO_U`)

- **In plain words:** Damping ratio of Rayleigh damping with measured inputs. It does the same calculation as `=DYNAMICS.RAYLEIGH_RATIO` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.RAYLEIGH_RATIO_U(a0, a1, omega, sdA0, sdA1, sdOmega)`. The result has one row; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a0` | number | 1/s | Mass-proportional coefficient | any finite value |
  | `a1` | number | s | Stiffness-proportional coefficient | any finite value |
  | `omega` | number | rad/s | Circular frequency | above 0 |
  | `sdA0` | number | 1/s | Standard deviation of `a0`; an empty cell counts as 0 | 0 or more |
  | `sdA1` | number | s | Standard deviation of `a1`; an empty cell counts as 0 | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (one row) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.RAYLEIGH_RATIO_U(0.1, 0.02, 3, 0.005, 0.001, 0.1) -> 0.0466666666667 0.00177256179262
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `zeta_from_decay` with uncertainty (`=DYNAMICS.ZETA_FROM_DECAY_U`)

- **In plain words:** Damping ratio from decaying peaks with measured inputs. It does the same calculation as `=DYNAMICS.ZETA_FROM_DECAY` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.ZETA_FROM_DECAY_U(uFirst, uLast, cycles, sdUFirst, sdULast)`. The result has one row; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `uFirst` | number | length units | First peak amplitude | above 0 |
  | `uLast` | number | length units | Last peak amplitude | above 0, no greater than uFirst |
  | `cycles` | number | count | Number of cycles between the peaks; exact, it has no standard deviation | a whole number, 1 or more |
  | `sdUFirst` | number | length units | Standard deviation of `uFirst`; an empty cell counts as 0 | 0 or more |
  | `sdULast` | number | length units | Standard deviation of `uLast`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (one row) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.ZETA_FROM_DECAY_U(1, 0.5, 3, 0.01, 0.01) -> 0.0367477628135 0.00118386881018
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `zeta_from_half_power` with uncertainty (`=DYNAMICS.ZETA_FROM_HALF_POWER_U`)

- **In plain words:** Damping ratio from the half-power bandwidth with measured inputs. It does the same calculation as `=DYNAMICS.ZETA_FROM_HALF_POWER` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.ZETA_FROM_HALF_POWER_U(f1, f2, sdF1, sdF2)`. The result has one row; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f1` | number | Hz | Lower half-power frequency | above 0 |
  | `f2` | number | Hz | Upper half-power frequency | above f1 |
  | `sdF1` | number | Hz | Standard deviation of `f1`; an empty cell counts as 0 | 0 or more |
  | `sdF2` | number | Hz | Standard deviation of `f2`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (one row) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.ZETA_FROM_HALF_POWER_U(9, 11, 0.1, 0.1) -> 0.0975898285425 0.00660474533672
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `harmonic_response` with uncertainty (`=DYNAMICS.HARMONIC_RESPONSE_U`)

- **In plain words:** Harmonic response with measured inputs. It does the same calculation as `=DYNAMICS.HARMONIC_RESPONSE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.HARMONIC_RESPONSE_U(zeta, r, sdZeta, sdR)`. The result has rows rd, phase, rv, ra, tr; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `r` | number | none | Frequency ratio | 0 or more; not zeta 0 with r 1 |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdR` | number | none | Standard deviation of `r`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows rd, phase, rv, ra, tr) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.HARMONIC_RESPONSE_U(0.05, 0.5, 0.002, 0.01) -> 1.33038021048 0.0175437617707 ; 0.0665681637758 0.00345586268845 ; 0.665190105238 0.0220752068247 ; 0.332595052619 0.0176894454360 ; 1.33204214768 0.0176308318044
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `resonance_peak` with uncertainty (`=DYNAMICS.RESONANCE_PEAK_U`)

- **In plain words:** Resonance peak with measured inputs. It does the same calculation as `=DYNAMICS.RESONANCE_PEAK` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.RESONANCE_PEAK_U(zeta, sdZeta)`. The result has rows r, rd; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `zeta` | number | none | Damping ratio | above 0 |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows r, rd) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.RESONANCE_PEAK_U(0.05, 0.002) -> 0.997496867163 0.000200501882847 ; 10.0125234864 0.399497177704
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `cqc_correlation` with uncertainty (`=DYNAMICS.CQC_CORRELATION_U`)

- **In plain words:** CQC correlation with measured inputs. It does the same calculation as `=DYNAMICS.CQC_CORRELATION` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.CQC_CORRELATION_U(beta, zeta, sdBeta, sdZeta)`. The result has one row; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `beta` | number | none | Frequency ratio of two modes | above 0 |
  | `zeta` | number | none | Damping ratio | above 0 |
  | `sdBeta` | number | none | Standard deviation of `beta`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (one row) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.CQC_CORRELATION_U(1.2, 0.05, 0.01, 0.002) -> 0.229813660492 0.0215738635809
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `step_response` with uncertainty (`=DYNAMICS.STEP_RESPONSE_U`)

- **In plain words:** Step response with measured inputs. It does the same calculation as `=DYNAMICS.STEP_RESPONSE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.STEP_RESPONSE_U(omega, zeta, t, sdOmega, sdZeta, sdT)`. The result has rows u, v; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `t` | number | seconds | Time | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdT` | number | seconds | Standard deviation of `t`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows u, v) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.STEP_RESPONSE_U(2, 0.05, 1, 0.05, 0.002, 0.01) -> 1.33324898608 0.0445254033084 ; 1.64947455893 0.0177792362295
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `rectangular_pulse_response` with uncertainty (`=DYNAMICS.RECTANGULAR_PULSE_RESPONSE_U`)

- **In plain words:** Rectangular pulse response with measured inputs. It does the same calculation as `=DYNAMICS.RECTANGULAR_PULSE_RESPONSE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.RECTANGULAR_PULSE_RESPONSE_U(omega, zeta, td, t, sdOmega, sdZeta, sdTd, sdT)`. The result has rows u, v; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `td` | number | seconds | Pulse duration | above 0 |
  | `t` | number | seconds | Time | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdTd` | number | seconds | Standard deviation of `td`; an empty cell counts as 0 | 0 or more |
  | `sdT` | number | seconds | Standard deviation of `t`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows u, v) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.RECTANGULAR_PULSE_RESPONSE_U(2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01) -> 0.888240706698 0.0267127097372 ; 0.0478943442216 0.0758374585750
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `ramp_step_response` with uncertainty (`=DYNAMICS.RAMP_STEP_RESPONSE_U`)

- **In plain words:** Ramp step response with measured inputs. It does the same calculation as `=DYNAMICS.RAMP_STEP_RESPONSE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.RAMP_STEP_RESPONSE_U(omega, zeta, tr, t, sdOmega, sdZeta, sdTr, sdT)`. The result has rows u, v; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `tr` | number | seconds | Rise time | above 0 |
  | `t` | number | seconds | Time | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdTr` | number | seconds | Standard deviation of `tr`; an empty cell counts as 0 | 0 or more |
  | `sdT` | number | seconds | Standard deviation of `t`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows u, v) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.RAMP_STEP_RESPONSE_U(2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01) -> 0.887228757219 0.0388516486312 ; 1.77648141340 0.0429009084295
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `half_sine_pulse_response` with uncertainty (`=DYNAMICS.HALF_SINE_PULSE_RESPONSE_U`)

- **In plain words:** Half-sine pulse response with measured inputs. It does the same calculation as `=DYNAMICS.HALF_SINE_PULSE_RESPONSE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.HALF_SINE_PULSE_RESPONSE_U(omega, zeta, td, t, sdOmega, sdZeta, sdTd, sdT)`. The result has rows u, v; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `td` | number | seconds | Pulse duration | above 0 |
  | `t` | number | seconds | Time | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdTd` | number | seconds | Standard deviation of `td`; an empty cell counts as 0 | 0 or more |
  | `sdT` | number | seconds | Standard deviation of `t`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows u, v) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.HALF_SINE_PULSE_RESPONSE_U(2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01) -> 0.575920887973 0.0179767258085 ; 0.0289109202507 0.0492969261969
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `triangular_pulse_response` with uncertainty (`=DYNAMICS.TRIANGULAR_PULSE_RESPONSE_U`)

- **In plain words:** Triangular pulse response with measured inputs. It does the same calculation as `=DYNAMICS.TRIANGULAR_PULSE_RESPONSE` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.TRIANGULAR_PULSE_RESPONSE_U(omega, zeta, td, t, sdOmega, sdZeta, sdTd, sdT)`. The result has rows u, v; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `td` | number | seconds | Pulse duration | above 0 |
  | `t` | number | seconds | Time | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |
  | `sdTd` | number | seconds | Standard deviation of `td`; an empty cell counts as 0 | 0 or more |
  | `sdT` | number | seconds | Standard deviation of `t`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows u, v) with three cells: the value, its standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below and to the right of the formula cell.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.TRIANGULAR_PULSE_RESPONSE_U(2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01) -> 0.453633914107 0.0142408523052 ; 0.0225073386716 0.0388451926656
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `sdof_from_period` with uncertainty (`=DYNAMICS.SDOF_FROM_PERIOD_U`)

- **In plain words:** Natural frequency and damping ratio from the period, with measured inputs. It does the same calculation as `=DYNAMICS.SDOF_FROM_PERIOD` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.SDOF_FROM_PERIOD_U(period, zeta, sdPeriod, sdZeta)`. The result has rows omega, zeta; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `period` | number | seconds | Natural period | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `sdPeriod` | number | seconds | Standard deviation of `period`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows omega, zeta) with three cells: the value, its standard deviation and a note. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.SDOF_FROM_PERIOD_U(1, 0.05, 0.02, 0.005) -> 6.28318530718 0.125663706144 ; 0.0500000000000 0.00500000000000
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `sdof_from_mass_stiffness` with uncertainty (`=DYNAMICS.SDOF_FROM_MASS_STIFFNESS_U`)

- **In plain words:** Natural frequency and damping ratio from mass, stiffness and damping, with measured inputs. It does the same calculation as `=DYNAMICS.SDOF_FROM_MASS_STIFFNESS` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.SDOF_FROM_MASS_STIFFNESS_U(m, k, c, sdM, sdK, sdC)`. The result has rows omega, zeta; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | number | mass unit | Mass | above 0 |
  | `k` | number | force per length | Stiffness | above 0 |
  | `c` | number | force time per length | Viscous damping coefficient | 0 or more |
  | `sdM` | number | mass unit | Standard deviation of `m`; an empty cell counts as 0 | 0 or more |
  | `sdK` | number | force per length | Standard deviation of `k`; an empty cell counts as 0 | 0 or more |
  | `sdC` | number | force time per length | Standard deviation of `c`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (rows omega, zeta) with three cells: the value, its standard deviation and a note. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.SDOF_FROM_MASS_STIFFNESS_U(1.5, 6, 0.3, 0.05, 0.2, 0.01) -> 2.00000000000 0.0471404520791 ; 0.0500000000000 0.00204124145232
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `sdof_period` with uncertainty (`=DYNAMICS.SDOF_PERIOD_U`)

- **In plain words:** Natural period with measured inputs. It does the same calculation as `=DYNAMICS.SDOF_PERIOD` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.SDOF_PERIOD_U(omega, zeta, sdOmega, sdZeta)`. The result has one row; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (one row) with three cells: the value, its standard deviation and a note. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.SDOF_PERIOD_U(2, 0.05, 0.1, 0.005) -> 3.14159265359 0.157079632679
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

### `sdof_damped_omega` with uncertainty (`=DYNAMICS.SDOF_DAMPED_OMEGA_U`)

- **In plain words:** Damped circular frequency with measured inputs. At critical damping (`zeta` equal to 1) the slope is not defined, so a standard deviation above 0 gives an error. It does the same calculation as `=DYNAMICS.SDOF_DAMPED_OMEGA` and also tells you how far the answer can be off. Give the same inputs in the same order, then one standard deviation for each measured input in the same order.
- **Call:** `=DYNAMICS.SDOF_DAMPED_OMEGA_U(omega, zeta, sdOmega, sdZeta)`. The result has one row; each row is value, standard deviation and a note.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `omega` | number | rad/s | Natural circular frequency | above 0 |
  | `zeta` | number | none | Damping ratio | 0 or more |
  | `sdOmega` | number | rad/s | Standard deviation of `omega`; an empty cell counts as 0 | 0 or more |
  | `sdZeta` | number | none | Standard deviation of `zeta`; an empty cell counts as 0 | 0 or more |

- **Result:** One row for each output (one row) with three cells: the value, its standard deviation and a note. The note is empty, or it has the text `near_limit: <input> is within 2 standard deviations of its limit`. An output that cannot be given has `#N/A` in the first two cells and the reason in the note. The result spills into the cells below.
- **Errors:** `#NUM!` with the text `invalid input <name>: <reason>`: an argument is outside its limits, or it is not a finite number. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a text that names `std_dev`. Change the argument that the text names.
- **Example:**

  ```text
  =DYNAMICS.SDOF_DAMPED_OMEGA_U(2, 0.4, 0.1, 0.02) -> 1.83303027798 0.0932993135278
  ```
- **Method:** It calls the same code as the plain function and adds the standard deviation from the partial derivatives of each output: the square root of the sum of the squares of each derivative times its standard deviation. The inputs count as independent.

## Errors

A failed call shows an Excel error in the cell, with a message that Excel shows on hover.

| Cause | Excel error | Hover message |
| --- | --- | --- |
| An argument is not valid | `#NUM!` | `invalid input <argument>: <reason>` |
| The calculation does not converge | `#NUM!` | `invalid input <argument>: <reason>` |
| Any other failure (unstable, not positive definite, too few values) | `#VALUE!` | the reason, which can be empty |

Fix the argument that the message names. Each function section lists its own causes.

## Number types

- All numbers are double precision (64 bit). There is no single precision form in Excel.
- Use one unit system. `omega` is in radians per second. `zeta` has no unit. A load `p` is a force per unit mass. For a ground record, use `-ag` as the load.
- A range is read row by row. A matrix result is a column that lists the entries row by row.
- A cell shows at most 15 digits. The examples show 12 significant digits.

## Accuracy

The Rust code was compared with reference values. The Excel functions call it through the WebAssembly module. They add no calculation of their own.
The validation report holds the largest error of each function. See the [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json).
These numbers do not guarantee the accuracy for every input.

## Release notes

Newest first. Only changes that an Excel user can see are here.

- Unreleased: the Office.js add-in is in this repository. It has 51 functions. It is in no add-in store and no package registry. You build it from a checkout.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md).

## Help

If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

## Technical notes

The folder `excel/` holds the add-in. Each function calls the WebAssembly module of [wasm.md](wasm.md). The add-in computes nothing itself.

- One shared runtime page (`excel/src/functions.html`) loads `register.ts`. It fetches the wasm module once, gives it to `setEngine`, and associates every function id with its implementation.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by `node excel/tools/addin.mjs functions-json`. The gate checks that the file is current (`--check`).
- The JavaScript wrapper `wasm/js/dynamics.js` turns a failed status into a `DynamicsError`, and `call` in `excel/src/engine.ts` turns that error into the Excel error above. Status 1 and status 4 give `#NUM!`. Any other status gives `#VALUE!`.
- Validate the manifest online with `office-addin-manifest validate`. The gate only runs `node excel/tools/addin.mjs check-manifest`.

The gate runs these steps for Excel: `functions-json --check`, `tsc --strict --noEmit`, `eslint` and `prettier --check` on `excel/`, `check-manifest`, the tests `node --experimental-strip-types --test excel/tests/*.test.ts` over the wasm module, and the add-in build. On a host, install the tools with this prefix (the gate reads it from `RICEMATH_JS_TOOLS`):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

`docs.test.ts` keeps this document and the example equal. It also runs every `Example` line of this page over the wasm module and compares the printed text. And it checks that each function has its own section with the seven fields.

`excel/examples/example.ts` loads the module from its first argument, calls `setEngine`, and prints formulas with the text that a cell shows. Run it from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_dynamics_wasm.wasm
```

Output:

<!-- expected output of excel/examples/example.ts -->

```text
=DYNAMICS.FREE(2, 0.05, 1, 0, 1) -> -0.333248986081 -1.64947455893 1.66289085611
=DYNAMICS.HARMONIC_RESPONSE(0.05, 1) -> 10.0000000000 1.57079632679 10.0000000000 10.0000000000 10.0498756211
=DYNAMICS.RESONANCE_PEAK(0.1) -> 0.989949493661 5.02518907630
=DYNAMICS.RAYLEIGH_COEFFICIENTS(2, 8, 0.05, 0.05) -> 0.160000000000 0.0100000000000
=DYNAMICS.ZETA_FROM_HALF_POWER(9, 11) -> 0.0975898285425
=DYNAMICS.FREE(-1, 0.05, 1, 0, 1) -> #NUM! invalid input omega: must be finite and greater than 0
=DYNAMICS.MODES(2, {2,0;0,2}, {1,0;0,-1}) -> #VALUE!
```

Source:

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/dynamics.js";
import { setEngine } from "../src/engine.ts";
import * as x from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: node example.ts <dynamics.wasm>");
}
setEngine(await load(await readFile(path)));

/** What an Excel cell shows: a number with 12 significant digits, or the error code and its message. */
function show(run: () => number | number[][]): string {
  try {
    const r = run();
    return (typeof r === "number" ? [r] : r.flat()).map((v) => v.toPrecision(12)).join(" ");
  } catch (e) {
    return (e instanceof Error ? e.message : String(e)).trim();
  }
}

const cells: [string, () => number | number[][]][] = [
  ["=DYNAMICS.FREE(2, 0.05, 1, 0, 1)", () => x.free(2, 0.05, 1, 0, 1)],
  ["=DYNAMICS.HARMONIC_RESPONSE(0.05, 1)", () => x.harmonicResponse(0.05, 1)],
  ["=DYNAMICS.RESONANCE_PEAK(0.1)", () => x.resonancePeak(0.1)],
  [
    "=DYNAMICS.RAYLEIGH_COEFFICIENTS(2, 8, 0.05, 0.05)",
    () => x.rayleighCoefficients(2, 8, 0.05, 0.05),
  ],
  ["=DYNAMICS.ZETA_FROM_HALF_POWER(9, 11)", () => x.zetaFromHalfPower(9, 11)],
  ["=DYNAMICS.FREE(-1, 0.05, 1, 0, 1)", () => x.free(-1, 0.05, 1, 0, 1)],
  [
    "=DYNAMICS.MODES(2, {2,0;0,2}, {1,0;0,-1})",
    () =>
      x.modes(
        2,
        [
          [2, 0],
          [0, 2],
        ],
        [
          [1, 0],
          [0, -1],
        ],
      ),
  ],
];

for (const [formula, run] of cells) {
  console.log(`${formula} -> ${show(run)}`);
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
