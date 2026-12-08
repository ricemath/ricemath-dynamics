# pyrmathdynamics

`pyrmathdynamics` calculates linear structural dynamics for engineers and scientists who use Python.
It gives SDOF vibration, Newmark-beta time histories and elastic response spectra.
It also gives Rayleigh damping, modal analysis and SRSS and CQC modal combinations.
The methods are the standard methods of structural dynamics textbooks.

## Install

```sh
pip install pyrmathdynamics
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (`manylinux_2_28`).
- macOS x86_64 and arm64 (macOS 11.0 or later).
- Windows x86_64 (AMD64).

A wheel has no runtime dependency.
It contains the compiled module and the C library of the Rust crate.

Read the [install guide](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/python-notes.md).

## Example

This example uses an oscillator with `omega = 20` rad/s and a damping ratio of 0.05.
The ground acceleration is in m/s² and the time values are in seconds.

```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v, a = dynamics.free_response(system, u0=0.01, v0=0.0, t=0.1)
print(f"free: u={u:.6g} m, v={v:.6g} m/s, a={a:.6g} m/s2")

ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
spectrum = [0.0] * 3  # SD, PSV, PSA for one period
dynamics.response_spectrum(ag, dt=0.01, zeta=0.05, periods=[0.5], out=spectrum)
sd, psv, psa = spectrum
print(f"spectrum: SD={sd:.6g} m, PSV={psv:.6g} m/s, PSA={psa:.6g} m/s2")

print(f"srss: {dynamics.srss([3.0, 4.0]):.6g}")
```

The example prints this output:

```text
free: u=-0.00333249 m, v=-0.164947 m/s, a=1.66289 m/s2
spectrum: SD=0.000329124 m, PSV=0.0041359 m/s, PSA=0.0519732 m/s2
srss: 5
```

## What you can calculate

Each function below uses f64. Each function also has an `_f32` form, for example `srss_f32`.

- Free, harmonic and resonance response: `free_response`, `harmonic_response`, `resonance_peak`.
- Step, ramp and pulse response: `step_response`, `ramp_step_response`,
  `rectangular_pulse_response`, `half_sine_pulse_response`, `triangular_pulse_response`.
- Time histories: `newmark`, `central_difference`, `piecewise_exact`, `piecewise_peak`.
- Nonlinear and multiple-DOF time stepping: `newmark_bilinear`, `newmark_mdof`,
  `newmark_mdof_work_len`.
- Response spectra: `response_spectrum`, `response_spectrum_total`, `constant_ductility_spectrum`.
- Ductility: `ductility_demand`, `yield_strength_for_ductility`.
- Energy: `energy_history`, `input_energy_spectrum`.
- Damping: `rayleigh_coefficients`, `rayleigh_ratio`, `zeta_from_decay`, `zeta_from_half_power`.
- Damping matrices: `rayleigh_damping_matrix`, `modal_damping_matrix`, `modal_damping_ratios`.
- Modes and modal response: `modes`, `modes_work_len`, `participation`, `modal_time_history`,
  `modal_force_frf`, `modal_ground_frf`.
- Modal combination: `srss`, `cqc`, `cqc_correlation`.

The data classes `Sdof`, `MdofMatrices` and `ModalBasis` hold the input data.
Use one consistent unit system. Angles are in radians.
`omega` is in radians per time unit.
`p` is force per unit mass, and `ag` is ground acceleration.
Matrices are flat row-major arrays.
Spectra and `piecewise_peak` use peaks at sample times only.

The [Python document](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/python.md)
gives the arguments, results and buffer sizes of each function.

## Errors and number types

`DynamicsError` is the base class of the calculation errors. It has these subclasses:

- `InvalidInputError` (also a `ValueError`): an input is not valid.
- `UnstableError` (also an `ArithmeticError`): the time step is at or above the stable limit.
- `NotPositiveDefiniteError` (also an `ArithmeticError`): the mass matrix is not positive definite.
- `NotConvergedError` (also an `ArithmeticError`): the mode calculation did not converge.
- `NullPointerError` (also a `ValueError`): a required pointer was null.
- `PanicError` (also an `ArithmeticError`): the library caught an internal failure.
- `UnknownError` (also an `ArithmeticError`): the library reported an unknown failure.

`LibraryNotFoundError` (a subclass of `OSError`) occurs at import when the C library does not load.
Argument checks in Python can raise `TypeError`, `ValueError` or `OverflowError`.

You can give Python `float` or `int` values for real numbers.
Counts, for example `n` and `cycles`, must be `int` values.
Give arrays as flat sequences, for example lists.
Some functions write their results into lists that you supply. Other functions return the results.
The `_f32` functions round the inputs to f32 and calculate in f32.
They return Python floats that hold the f32 values exactly.

## Accuracy

The Rust crate is checked against 3,870 fixture rows in f32 and f64.
These rows include 120 error rows and 3,321 comparisons with scipy and numpy.
Reference values come from mpmath at 60 digits.
The Python tests compare the fixture results of the package with the Rust results, bit for bit.
These measurements do not guarantee the accuracy for every input.
See the [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json).

## Rust core

The package calls the Rust crate
[`ricemath-dynamics`](https://crates.io/crates/ricemath-dynamics).
The Rust code does all the numerical calculations.

## Licence

`MIT OR Apache-2.0`
