# pyrmathdynamics

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

`pyrmathdynamics` is a Python package for the movement of things that shake: a building in an earthquake, a bridge under a truck, a machine on a floor.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement.
The package gives you how far it moves, how fast it moves and how hard it speeds up.
It only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.
You do not need to know Rust. The calculation runs in compiled code that comes inside the package.
## Install
```sh
pip install pyrmathdynamics
```
```python
import pyrmathdynamics as dynamics
```

- The package needs Python 3.11 or later.
- Wheels exist for Linux x86_64 and aarch64, macOS x86_64 and arm64 (macOS 11.0 or later), and Windows x86_64.
- A wheel has no other package to install. Release 0.1.1 is on PyPI.

| Platform | Package | State |
| --- | --- | --- |
| Linux x86_64 and aarch64, macOS x86_64 and arm64, Windows x86_64 | Wheel | On PyPI |
| Any other system with Rust (for example FreeBSD, riscv64, ppc64le) | Source package | Build from the source |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | Wheel, built with the feature `free-threaded` | Built by the release workflow |

The [Python document](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/python.md) has the build from source and the technical notes.
## Quick start
This program gets three results. The system has `omega = 20` rad/s and a damping ratio of 0.05.
The ground acceleration is in m/s² and time is in seconds.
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

```text
free: u=-0.00333249 m, v=-0.164947 m/s, a=1.66289 m/s2
spectrum: SD=0.000329124 m, PSV=0.0041359 m/s, PSA=0.0519732 m/s2
srss: 5
```
This program shows two errors. A time step that is too large makes the central difference method unstable. A `nan` is not a valid number.
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
try:
    dynamics.central_difference(system, 0.2, [0.0, 1.0], [0.0, 0.0], [0.0] * 6)
except dynamics.UnstableError as error:
    print(type(error).__name__, error.kind_name)
    print(f"stable limit: {error.expected_value:.6g}")
try:
    dynamics.free_response(system, u0=float("nan"), v0=0.0, t=0.1)
except ValueError as error:
    print(type(error).__name__, error.name, error.position)
```

```text
UnstableError unstable
stable limit: 0.1
InvalidInputError u0 1
```
## Functions

- [cqc_correlation_batch](#cqc_correlation_batch)

- [rayleigh_ratio_batch](#rayleigh_ratio_batch)

Use one unit system for all inputs. Angles are in radians. `omega` is in radians per time unit.
Matrices are flat lists, row by row. A function that needs room for its answer takes a list that you make, and fills it. Each function also has an `_f32` form, for example `srss_f32`. It rounds the inputs to f32 and calculates in f32. It returns Python floats that hold the f32 values exactly.
Words to know:
- **SDOF**: a system with one mass that moves in one direction. The class `Sdof` holds it.
- **Damping ratio (`zeta`)**: how fast shaking dies out. 0 means never. 1 means the least damping that stops all swinging. 5 percent is 0.05.
- **Mode**: one pattern in which a many-mass system shakes by itself, with its own frequency.
- **Ground acceleration record (`ag`)**: a list of ground accelerations at equal time steps `dt`.
- **Load per unit mass (`p`)**: force divided by mass. A ground record gives it as `-ag`.
The data classes hold input data:
- `Sdof(omega, zeta)`: the one-mass system. `omega` is the natural frequency in radians per time unit (finite, greater than 0). `zeta` is the damping ratio, no unit (finite, 0 or more). Making it does not check the numbers. Each function that takes it checks them.
- `MdofMatrices(m, c, k)`: three flat row-major `n` by `n` lists for `newmark_mdof`: mass, damping and stiffness.
- `ModalBasis(omega2, phi, n, gamma)`: the modes of a system for `modal_time_history` and `modal_ground_frf`: squares of the frequencies, mode shapes, the number of masses and the participation factors.
Index of the functions:
- Free, harmonic and resonance response: [`free_response`](#free_response), [`harmonic_response`](#harmonic_response), [`resonance_peak`](#resonance_peak)
- Step, ramp and pulse response: [`step_response`](#step_response), [`ramp_step_response`](#ramp_step_response), [`rectangular_pulse_response`](#rectangular_pulse_response), [`half_sine_pulse_response`](#half_sine_pulse_response), [`triangular_pulse_response`](#triangular_pulse_response)
- Time histories: [`newmark`](#newmark), [`central_difference`](#central_difference), [`piecewise_exact`](#piecewise_exact), [`piecewise_peak`](#piecewise_peak), [`newmark_bilinear`](#newmark_bilinear), [`newmark_mdof`](#newmark_mdof), [`newmark_mdof_work_len`](#newmark_mdof_work_len)
- Response spectra, ductility and energy: [`response_spectrum`](#response_spectrum), [`response_spectrum_total`](#response_spectrum_total), [`constant_ductility_spectrum`](#constant_ductility_spectrum), [`ductility_demand`](#ductility_demand), [`yield_strength_for_ductility`](#yield_strength_for_ductility), [`energy_history`](#energy_history), [`input_energy_spectrum`](#input_energy_spectrum)
- Damping: [`rayleigh_coefficients`](#rayleigh_coefficients), [`rayleigh_ratio`](#rayleigh_ratio), [`zeta_from_decay`](#zeta_from_decay), [`zeta_from_half_power`](#zeta_from_half_power), [`rayleigh_damping_matrix`](#rayleigh_damping_matrix), [`modal_damping_matrix`](#modal_damping_matrix), [`modal_damping_ratios`](#modal_damping_ratios)
- Modes and modal combination: [`modes`](#modes), [`modes_work_len`](#modes_work_len), [`participation`](#participation), [`modal_time_history`](#modal_time_history), [`modal_force_frf`](#modal_force_frf), [`modal_ground_frf`](#modal_ground_frf), [`srss`](#srss), [`cqc`](#cqc), [`cqc_correlation`](#cqc_correlation)
### `free_response`
- **In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.
- **Call:** `free_response(sys: Sdof, u0: float, v0: float, t: float) -> tuple[float, float, float]` Also `free_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `u0` | `float` | length | Start displacement. Finite. |
  | `v0` | `float` | length/time | Start speed. Finite. |
  | `t` | `float` | time | time after the start, in time units. It must be finite and 0 or more. |
- **Result:** Tuple `(u, v, a)`: displacement (length), speed (length/time) and acceleration (length/time²) at time `t`.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the input.
- **Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v, a = dynamics.free_response(system, u0=0.01, v0=0.0, t=0.1)
print(f"u={u:.6g} v={v:.6g} a={a:.6g}")
```

```text
u=-0.00333249 v=-0.164947 a=1.66289
```
### `step_response`
- **In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.
- **Call:** `step_response(sys: Sdof, t: float) -> tuple[float, float]` Also `step_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `t` | `float` | time | time after the load starts, in time units. It must be finite and 0 or more. |
- **Result:** Tuple `(u, v)`: displacement and speed per unit of static deflection (no unit). Multiply by load over stiffness for real values.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the input.
- **Method:** It adds 1 to the free response that starts at minus 1.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v = dynamics.step_response(system, t=0.2)
print(f"u={u:.6g} v={v:.6g}")
```

```text
u=1.56914 v=-12.3541
```
### `rectangular_pulse_response`
- **In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.
- **Call:** `rectangular_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]` Also `rectangular_pulse_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `td` | `float` | time | how long the load acts, in time units. It must be finite and greater than 0. |
  | `t` | `float` | time | time after the load starts, in time units. It must be finite and 0 or more. |
- **Result:** Tuple `(u, v)`: displacement and speed per unit of static deflection.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the input.
- **Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v = dynamics.rectangular_pulse_response(system, td=0.1, t=0.2)
print(f"u={u:.6g} v={v:.6g}")
```

```text
u=0.235888 v=-28.8488
```
### `ramp_step_response`
- **In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.
- **Call:** `ramp_step_response(sys: Sdof, tr: float, t: float) -> tuple[float, float]` Also `ramp_step_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `tr` | `float` | time | Rise time. Finite and greater than 0. |
  | `t` | `float` | time | time after the load starts, in time units. It must be finite and 0 or more. |
- **Result:** Tuple `(u, v)`: displacement and speed per unit of static deflection.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the input.
- **Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v = dynamics.ramp_step_response(system, tr=0.1, t=0.2)
print(f"u={u:.6g} v={v:.6g}")
```

```text
u=1.70943 v=2.35888
```
### `half_sine_pulse_response`
- **In plain words:** Tells you how a system moves from rest when the load is one half of a sine wave: it grows, peaks and falls back to 0 in time `td`. Use it for a smooth knock or a short shock.
- **Call:** `half_sine_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]` Also `half_sine_pulse_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | The system (`Sdof`). Its `omega` must be finite and greater than 0, and its `zeta` finite and 0 or more. |
  | `td` | `float` | time | Length of the pulse. Finite and greater than 0. |
  | `t` | `float` | time | Time after the start. Finite and 0 or more. |
- **Result:** Tuple `(u, v)`: displacement and speed per unit of static deflection.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid Correct the input.
- **Method:** It uses the closed-form response to a half sine wave of length `td`, then free vibration after `td`.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v = dynamics.half_sine_pulse_response(system, td=0.1, t=0.2)
print(f"u={u:.6g} v={v:.6g}")
```

```text
u=0.154027 v=-19.8374
```
### `triangular_pulse_response`
- **In plain words:** Tells you how a system moves from rest when the load rises in a straight line, then falls in a straight line back to 0 in time `td`. Use it for a simple shock shape.
- **Call:** `triangular_pulse_response(sys: Sdof, td: float, t: float) -> tuple[float, float]` Also `triangular_pulse_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | The system (`Sdof`). Its `omega` must be finite and greater than 0, and its `zeta` finite and 0 or more. |
  | `td` | `float` | time | Length of the pulse. Finite and greater than 0. |
  | `t` | `float` | time | Time after the start. Finite and 0 or more. |
- **Result:** Tuple `(u, v)`: displacement and speed per unit of static deflection.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid Correct the input.
- **Method:** It uses the closed-form response to a load that rises in a straight line to its peak at `td/2` and falls in a straight line to 0 at `td`.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
u, v = dynamics.triangular_pulse_response(system, td=0.1, t=0.2)
print(f"u={u:.6g} v={v:.6g}")
```

```text
u=0.121439 v=-15.768
```
### `harmonic_response`
- **In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.
- **Call:** `harmonic_response(zeta: float, r: float) -> tuple[float, float, float, float, float]` Also `harmonic_response_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `zeta` | `float` | none | damping ratio, no unit. It must be finite and 0 or more. |
  | `r` | `float` | none | Load frequency divided by natural frequency. Finite and 0 or more. |
- **Result:** Tuple `(rd, phase, rv, ra, tr)`: displacement factor, phase lag (radians, 0 to pi), speed factor, acceleration factor and transmissibility. All have no unit except `phase`.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the input.
- **Method:** It uses the closed-form steady-state formulas for a one-mass system.
- **Example:**
```python
import pyrmathdynamics as dynamics

rd, phase, rv, ra, tr = dynamics.harmonic_response(0.05, 1.0)
print(f"rd={rd:.6g} phase={phase:.6g} tr={tr:.6g}")
```

```text
rd=10 phase=1.5708 tr=10.0499
```
### `resonance_peak`
- **In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.
- **Call:** `resonance_peak(zeta: float) -> tuple[float, float]` Also `resonance_peak_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `zeta` | `float` | none | Damping ratio. Finite and greater than 0. |
- **Result:** Tuple `(r_peak, rd_peak)`: frequency ratio of the peak and the largest displacement factor (no unit).
- **Errors:**
  - `InvalidInputError` (`ValueError`): `zeta` is not finite or not greater than 0. Correct the input.
- **Method:** It uses the closed-form place of the maximum of the displacement factor.
- **Example:**
```python
import pyrmathdynamics as dynamics

r_peak, rd_peak = dynamics.resonance_peak(0.05)
print(f"r_peak={r_peak:.6g} rd_peak={rd_peak:.6g}")
```

```text
r_peak=0.997497 rd_peak=10.0125
```
### `piecewise_exact`
- **In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.
- **Call:** `piecewise_exact(sys: Sdof, dt: float, p: Sequence[float], init: Sequence[float], out: MutableSequence[float]) -> None` Also `piecewise_exact_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `dt` | `float` | time | time step, in time units. It must be finite and greater than 0. |
  | `p` | `Sequence[float]` | length/time² | the load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite. |
  | `init` | `Sequence[float]` | length, length/time | `[u0, v0]`, the start displacement and speed. Both must be finite. |
  | `out` | `MutableSequence[float]` | see Result | a list of rows to fill. It needs at least as many rows as `p`. |
- **Result:** None. Step `i` of `out` (3 flat places each) holds `u, v, a` at time `i*dt`. `out` needs `3*len(p)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, or `out` is too short. See Inputs.
- **Method:** It solves each step exactly, for a load that is a straight line between two samples.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
out = [0.0] * 12
dynamics.piecewise_exact(system, 0.05, [0.0, 1.0, 1.0, 0.0], [0.0, 0.0], out)
print([round(x, 6) for x in out[3:6]])
```

```text
[0.000387, 0.02225, 0.80079]
```
### `piecewise_peak`
- **In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.
- **Call:** `piecewise_peak(sys: Sdof, dt: float, p: Sequence[float]) -> float` Also `piecewise_peak_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `dt` | `float` | time | time step, in time units. It must be finite and greater than 0. |
  | `p` | `Sequence[float]` | length/time² | the load per unit mass, in length per time squared. It must not be empty. Every value must be finite. |
- **Result:** Float: the largest absolute displacement at the sample times (length), 0 or more.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the input.
- **Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
peak = dynamics.piecewise_peak(system, 0.05, [0.0, 1.0, 1.0, 0.0])
print(f"peak={peak:.6g}")
```

```text
peak=0.003735
```
### `newmark`
- **In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.
- **Call:** `newmark(sys: Sdof, gamma: float, beta: float, dt: float, p: Sequence[float], init: Sequence[float], out: MutableSequence[float]) -> None` Also `newmark_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `gamma` | `float` | none | Newmark setting. Finite and greater than 0. Use 1/2 for the usual methods. |
  | `beta` | `float` | none | Newmark setting. Finite and greater than 0. 1/4 is average acceleration and 1/6 is linear acceleration. |
  | `dt` | `float` | time | time step, in time units. It must be finite and greater than 0. |
  | `p` | `Sequence[float]` | length/time² | the load per unit mass, in length per time squared. It must not be empty. Every value must be finite. |
  | `init` | `Sequence[float]` | length, length/time | `[u0, v0]`, the start displacement and speed. Both must be finite. |
  | `out` | `MutableSequence[float]` | see Result | a list of rows to fill. It needs at least as many rows as `p`. |
- **Result:** None. Step `i` of `out` (3 flat places each) holds `u, v, a` at time `i*dt`. `out` needs `3*len(p)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, or `out` is too short. See Inputs.
- **Method:** It uses the Newmark-beta update with the balance of forces at each sample.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
out = [0.0] * 12
dynamics.newmark(system, 0.5, 0.25, 0.05, [0.0, 1.0, 1.0, 0.0], [0.0, 0.0], out)
print([round(x, 6) for x in out[3:6]])
```

```text
[0.000481, 0.019231, 0.769231]
```
### `central_difference`
- **In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.
- **Call:** `central_difference(sys: Sdof, dt: float, p: Sequence[float], init: Sequence[float], out: MutableSequence[float]) -> None` Also `central_difference_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | the system. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. `omega*dt` must be less than 2. |
  | `p` | `Sequence[float]` | length/time² | the load per unit mass, in length per time squared. It must not be empty. Every value must be finite. |
  | `init` | `Sequence[float]` | length, length/time | `[u0, v0]`, the start displacement and speed. Both must be finite. |
  | `out` | `MutableSequence[float]` | see Result | a list of rows to fill. It needs at least as many rows as `p`. |
- **Result:** None. Step `i` of `out` (3 flat places each) holds `u, v, a` at time `i*dt`. `out` needs `3*len(p)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, or `out` is too short. See Inputs.
  - `UnstableError` (`ArithmeticError`): `omega*dt` is 2 or more. Read `expected_value` (the stable limit) and use a smaller `dt`.
- **Method:** It uses the explicit central difference formulas.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
out = [0.0] * 12
dynamics.central_difference(system, 0.01, [0.0, 1.0, 1.0, 0.0], [0.0, 0.0], out)
print([round(x, 6) for x in out[3:6]])
```

```text
[0.0, 0.00495, 0.990099]
```
### `newmark_bilinear`
- **In plain words:** Tells you the movement of a system with a spring that yields, at every time step, from rest. Use it when the spring can go past its elastic limit.
- **Call:** `newmark_bilinear(sys: Sdof, yield_force: float, hardening: float, dt: float, p: Sequence[float], out: MutableSequence[float]) -> None` Also `newmark_bilinear_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | The system (`Sdof`). Its `omega` must be finite and greater than 0, and its `zeta` finite and 0 or more. |
  | `yield_force` | `float` | force/mass | Yield force per unit mass. Finite and greater than 0. |
  | `hardening` | `float` | none | Post-yield stiffness divided by the elastic stiffness. Finite, from 0 to 1. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `p` | `Sequence[float]` | length/time² | Load per unit mass, one value for each time step. Not empty. Every value finite. |
  | `out` | `MutableSequence[float]` | see Result | List that the function fills. It must be long enough (see Result). Extra places stay as they were. |
- **Result:** None. Step `i` of `out` (4 flat places each) holds `u, v, a` and the restoring force at time `i*dt`. `out` needs `4*len(p)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or `out` is too short. See Inputs.
- **Method:** It uses average-acceleration Newmark with a spring that yields at `yield_force` and then follows the hardening slope.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
out = [0.0] * 16
dynamics.newmark_bilinear(system, 0.5, 0.0, 0.05, [0.0, 1.0, 1.0, 0.0], out)
print([round(x, 6) for x in out[4:8]])
```

```text
[0.000481, 0.019231, 0.769231, 0.192308]
```
### `newmark_mdof_work_len`
- **In plain words:** Tells you how much work memory `newmark_mdof` needs. Use it to make the work list the right size.
- **Call:** `newmark_mdof_work_len(n: int) -> int` Also `newmark_mdof_work_len_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | count | Number of masses (the order of the matrices). 1 or more. |
- **Result:** Int: the length of the `work` list for `newmark_mdof` (`2*n*n + 2*n`).
- **Errors:**
  - none: This function does not fail for a normal `n`.
- **Method:** It computes `2*n*n + 2*n`.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(dynamics.newmark_mdof_work_len(2))
```

```text
12
```
### `newmark_mdof`
- **In plain words:** Tells you the movement of a system with many masses at every time step, under a load that you give for each mass. Use it for a full many-mass time history.
- **Call:** `newmark_mdof(matrices: MdofMatrices, n: int, dt: float, p: Sequence[float], init: Sequence[Sequence[float]], work: MutableSequence[float], out: MutableSequence[float]) -> None` Also `newmark_mdof_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `matrices` | `MdofMatrices` | none | The matrices (`MdofMatrices`): `m`, `c`, `k`, each `n*n`, finite and symmetric. `m` is positive definite. |
  | `n` | `int` | count | Number of masses (the order of the matrices). 1 or more. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `p` | `Sequence[float]` | force | Load for each step, `n` values per step, flat. Not empty. Every value finite. |
  | `init` | `Sequence[Sequence[float]]` | length, length/time | `[u0, v0]`: two lists of `n` start values. |
  | `work` | `MutableSequence[float]` | none | Scratch list for the function. Do not use its content as a result. |
  | `out` | `MutableSequence[float]` | see Result | List that the function fills. It must be long enough (see Result). Extra places stay as they were. |
- **Result:** None. Step `i` of `out` (`3*n` flat places each) holds `u`, then `v`, then `a`, each with `n` values, at time `i*dt`. `out` needs `3*len(p)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or a list is too short. See Inputs.
  - `NotPositiveDefiniteError` (`ArithmeticError`): the mass matrix is not positive definite. Read `index` (the failing column) and correct `m`.
- **Method:** It uses average-acceleration Newmark for `M a + C v + K u = p`.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
matrices = dynamics.MdofMatrices(m=m, c=[0.0] * 4, k=k)
work = [0.0] * dynamics.newmark_mdof_work_len(2)
out = [0.0] * 12
dynamics.newmark_mdof(matrices, 2, 0.1, [1.0, 1.0, 0.0, 0.0], [[0.0, 0.0], [0.0, 0.0]], work, out)
print([round(x, 6) for x in out[6:12]])
```

```text
[0.002494, 0.002494, 0.049875, 0.049875, -0.002494, -0.002494]
```
### `response_spectrum`
- **In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.
- **Call:** `response_spectrum(ag: Sequence[float], dt: float, zeta: float, periods: Sequence[float], out: MutableSequence[float]) -> None` Also `response_spectrum_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `ag` | `Sequence[float]` | length/time² | the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite. |
  | `dt` | `float` | time | time step of the record, in time units. It must be finite and greater than 0. |
  | `zeta` | `float` | none | damping ratio, no unit. It must be finite and 0 or more. |
  | `periods` | `Sequence[float]` | time | the natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0. |
  | `out` | `MutableSequence[float]` | see Result | a list of rows to fill. It needs at least one row for each period. |
- **Result:** None. Period `j` of `out` (3 flat places each) holds `SD, PSV, PSA`: largest displacement, pseudo speed and pseudo acceleration. `out` needs `3*len(periods)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, `out` is too short, or a period is so small that `omega` is too large. See Inputs.
- **Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.
- **Example:**
```python
import pyrmathdynamics as dynamics

ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
out = [0.0] * 3
dynamics.response_spectrum(ag, 0.01, 0.05, [0.5], out)
print(f"SD={out[0]:.6g} PSV={out[1]:.6g} PSA={out[2]:.6g}")
```

```text
SD=0.000329124 PSV=0.0041359 PSA=0.0519732
```
### `response_spectrum_total`
- **In plain words:** Tells you the largest speed and the largest total acceleration of systems with many different periods under one ground record. Use it when you need these two values and not the displacement.
- **Call:** `response_spectrum_total(ag: Sequence[float], dt: float, zeta: float, periods: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> None` Also `response_spectrum_total_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `zeta` | `float` | none | Damping ratio. Finite and 0 or more. |
  | `periods` | `Sequence[float]` | time | Natural periods to check. Not empty. Each period finite and greater than 0. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `3*len(ag)` places. |
  | `out` | `MutableSequence[float]` | see Result | List that the function fills. It must be long enough (see Result). Extra places stay as they were. |
- **Result:** None. Period `j` of `out` (2 flat places each) holds `SV, SA`: largest relative speed and largest total (absolute) acceleration. `out` needs `2*len(periods)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or a list is too short. See Inputs.
- **Method:** For each period it runs the exact step response under `-ag` and keeps the largest speed and the largest `2*zeta*omega*v + omega²*u`.
- **Example:**
```python
import pyrmathdynamics as dynamics

ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
work = [0.0] * 24
out = [0.0] * 2
dynamics.response_spectrum_total(ag, 0.01, 0.05, [0.5], work, out)
print(f"SV={out[0]:.6g} SA={out[1]:.6g}")
```

```text
SV=0.00978433 SA=0.0555466
```
### `constant_ductility_spectrum`
- **In plain words:** Tells you, for systems of many periods, how strong each one must be to stay under a chosen ductility (a chosen amount of yielding) in one ground record. Use it to compare strength needs between periods.
- **Call:** `constant_ductility_spectrum(ag: Sequence[float], dt: float, zeta: float, mu: float, hardening: float, periods: Sequence[float], work: MutableSequence[float], out: MutableSequence[float]) -> None` Also `constant_ductility_spectrum_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `zeta` | `float` | none | Damping ratio. Finite and 0 or more. |
  | `mu` | `float` | none | Target ductility (peak displacement divided by yield displacement). Finite and 1 or more. |
  | `hardening` | `float` | none | Post-yield stiffness divided by the elastic stiffness. Finite, from 0 to 1. |
  | `periods` | `Sequence[float]` | time | Natural periods to check. Not empty. Each period finite and greater than 0. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `4*len(ag)` places. |
  | `out` | `MutableSequence[float]` | see Result | List that the function fills. It must be long enough (see Result). Extra places stay as they were. |
- **Result:** None. Period `j` of `out` (3 flat places each) holds `fy, uy, f0/fy`: yield strength per unit mass, yield displacement and reduction factor. `out` needs `3*len(periods)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, a list is too short, or the ductility cannot be reached. See Inputs.
- **Method:** For each period it searches the yield strength at which the bilinear Newmark response reaches the target ductility.
- **Example:**
```python
import pyrmathdynamics as dynamics

ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
work = [0.0] * 32
out = [0.0] * 3
dynamics.constant_ductility_spectrum(ag, 0.01, 0.05, 2.0, 0.0, [0.5], work, out)
print([f"{x:.6g}" for x in out])
```

```text
['0.0256339', '0.000162328', '1.96891']
```
### `ductility_demand`
- **In plain words:** Tells you how far a system that can yield goes past its yield point under a ground record. A result of 1 means it just reaches yield. Use it to check a chosen strength.
- **Call:** `ductility_demand(sys: Sdof, yield_force: float, hardening: float, dt: float, ag: Sequence[float], work: MutableSequence[float]) -> float` Also `ductility_demand_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | The system (`Sdof`). Its `omega` must be finite and greater than 0, and its `zeta` finite and 0 or more. |
  | `yield_force` | `float` | force/mass | Yield force per unit mass. Finite and greater than 0. |
  | `hardening` | `float` | none | Post-yield stiffness divided by the elastic stiffness. Finite, from 0 to 1. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `4*len(ag)` places. |
- **Result:** Float: peak displacement divided by yield displacement (no unit).
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or `work` is too short. See Inputs.
- **Method:** It runs `newmark_bilinear` from rest under `-ag` and divides the largest absolute displacement by the yield displacement `yield_force/omega²`.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
work = [0.0] * 32
demand = dynamics.ductility_demand(system, 0.5, 0.0, 0.01, ag, work)
print(f"demand={demand:.6g}")
```

```text
demand=0.205999
```
### `yield_strength_for_ductility`
- **In plain words:** Tells you the yield strength that gives a chosen ductility for one system and one ground record. Use it to size the strength for a given amount of yielding.
- **Call:** `yield_strength_for_ductility(sys: Sdof, mu: float, hardening: float, dt: float, ag: Sequence[float], work: MutableSequence[float]) -> float` Also `yield_strength_for_ductility_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | The system (`Sdof`). Its `omega` must be finite and greater than 0, and its `zeta` finite and 0 or more. |
  | `mu` | `float` | none | Target ductility (peak displacement divided by yield displacement). Finite and 1 or more. |
  | `hardening` | `float` | none | Post-yield stiffness divided by the elastic stiffness. Finite, from 0 to 1. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `4*len(ag)` places. |
- **Result:** Float: the yield force per unit mass at which the demand equals `mu`.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, `work` is too short, or no strength gives the target ductility. See Inputs.
- **Method:** It scans lower yield strengths from the elastic peak force, then bisects the first crossing of the target ductility.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
work = [0.0] * 32
fy = dynamics.yield_strength_for_ductility(system, 2.0, 0.0, 0.01, ag, work)
print(f"fy={fy:.6g}")
```

```text
fy=0.0547127
```
### `energy_history`
- **In plain words:** Tells you where the energy of a ground record goes in a system, at every time step: motion, damping, spring and total input. Use it to see how much the damping takes.
- **Call:** `energy_history(sys: Sdof, dt: float, ag: Sequence[float], out: MutableSequence[float]) -> None` Also `energy_history_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `sys` | `Sdof` | none | The system (`Sdof`). Its `omega` must be finite and greater than 0, and its `zeta` finite and 0 or more. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `out` | `MutableSequence[float]` | see Result | List that the function fills. It must be long enough (see Result). Extra places stay as they were. |
- **Result:** None. Step `i` of `out` (4 flat places each) holds kinetic, damping, strain and input energy per unit mass at time `i*dt`. `out` needs `4*len(ag)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or `out` is too short. See Inputs.
- **Method:** It runs the exact step response under `-ag` and sums the energy terms with the trapezoid rule.
- **Example:**
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
out = [0.0] * 32
dynamics.energy_history(system, 0.01, ag, out)
print([f"{x:.4g}" for x in out[4:8]])
```

```text
['1.225e-05', '2.451e-07', '5.478e-08', '2.475e-05']
```
### `input_energy_spectrum`
- **In plain words:** Tells you the largest input energy that a ground record puts into systems of many periods. Use it to compare how hard a record hits each period.
- **Call:** `input_energy_spectrum(ag: Sequence[float], dt: float, zeta: float, periods: Sequence[float], out: MutableSequence[float]) -> None` Also `input_energy_spectrum_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `zeta` | `float` | none | Damping ratio. Finite and 0 or more. |
  | `periods` | `Sequence[float]` | time | Natural periods to check. Not empty. Each period finite and greater than 0. |
  | `out` | `MutableSequence[float]` | see Result | List that the function fills. It must be long enough (see Result). Extra places stay as they were. |
- **Result:** None. Period `j` of `out` (2 flat places each) holds the largest input energy and the equivalent speed `sqrt(2*energy)`. `out` needs `2*len(periods)` places.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or `out` is too short. See Inputs.
- **Method:** For each period it takes the largest input energy of `energy_history` and its equivalent speed.
- **Example:**
```python
import pyrmathdynamics as dynamics

ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
out = [0.0] * 2
dynamics.input_energy_spectrum(ag, 0.01, 0.05, [0.5], out)
print([f"{x:.4g}" for x in out])
```

```text
['4.973e-05', '0.009973']
```
### `rayleigh_coefficients`
- **In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.
- **Call:** `rayleigh_coefficients(omega_i: float, omega_j: float, zeta_i: float, zeta_j: float) -> tuple[float, float]` Also `rayleigh_coefficients_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `omega_i` | `float` | rad/time | two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different. |
  | `omega_j` | `float` | rad/time | two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different. |
  | `zeta_i` | `float` | none | the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more. |
  | `zeta_j` | `float` | none | the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more. |
- **Result:** Tuple `(a0, a1)`: part of the mass (1/time) and part of the stiffness (time). They can be negative.
- **Errors:**
  - `InvalidInputError` (`ValueError`): a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the input.
- **Method:** It solves two equations of the Rayleigh damping formula for the two numbers.
- **Example:**
```python
import pyrmathdynamics as dynamics

a0, a1 = dynamics.rayleigh_coefficients(10.0, 40.0, 0.05, 0.05)
print(f"a0={a0:.6g} a1={a1:.6g}")
```

```text
a0=0.8 a1=0.002
```
### `rayleigh_ratio`
- **In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.
- **Call:** `rayleigh_ratio(a0: float, a1: float, omega: float) -> float` Also `rayleigh_ratio_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `a0` | `float` | 1/time | the part of the mass, in 1/time. It must be finite. |
  | `a1` | `float` | time | the part of the stiffness, in time. It must be finite. |
  | `omega` | `float` | rad/time | the frequency, in radians per unit time. It must be finite and greater than 0. |
- **Result:** Float: the damping ratio (no unit).
- **Errors:**
  - `InvalidInputError` (`ValueError`): `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the input.
- **Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(f"{dynamics.rayleigh_ratio(0.5, 0.002, 20.0):.6g}")
```

```text
0.0325
```
### `zeta_from_decay`
- **In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.
- **Call:** `zeta_from_decay(u_first: float, u_last: float, cycles: int) -> float` Also `zeta_from_decay_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `u_first` | `float` | length | a peak at the start, in any unit. It must be finite and greater than 0. |
  | `u_last` | `float` | length | a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`. |
  | `cycles` | `int` | count | the number of full cycles between the two peaks, as a whole number of 1 or more. |
- **Result:** Float: the damping ratio (no unit).
- **Errors:**
  - `InvalidInputError` (`ValueError`): a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the input.
- **Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(f"{dynamics.zeta_from_decay(1.0, 0.5, 3):.6g}")
```

```text
0.0367478
```
### `zeta_from_half_power`
- **In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.
- **Call:** `zeta_from_half_power(f1: float, f2: float) -> float` Also `zeta_from_half_power_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `f1` | `float` | frequency | the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0. |
  | `f2` | `float` | frequency | the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`. |
- **Result:** Float: the damping ratio (no unit).
- **Errors:**
  - `InvalidInputError` (`ValueError`): a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the input.
- **Method:** It uses the exact relation between the half-power frequencies and the damping ratio.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(f"{dynamics.zeta_from_half_power(9.5, 10.5):.6g}")
```

```text
0.0496904
```
### `rayleigh_damping_matrix`
- **In plain words:** Builds the damping matrix of a many-mass system from the two Rayleigh numbers. Use it with `rayleigh_coefficients`.
- **Call:** `rayleigh_damping_matrix(a0: float, a1: float, m: Sequence[float], k: Sequence[float], n: int, c: MutableSequence[float]) -> None` Also `rayleigh_damping_matrix_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `a0` | `float` | 1/time | Part of the mass. Finite. |
  | `a1` | `float` | time | Part of the stiffness. Finite. |
  | `m` | `Sequence[float]` | mass | Mass matrix, `n` by `n`, flat, row by row. Finite and symmetric. |
  | `k` | `Sequence[float]` | force/length | Stiffness matrix, `n` by `n`, flat, row by row. Finite and symmetric. |
  | `n` | `int` | count | Number of masses (the order of the matrices). 1 or more. |
  | `c` | `MutableSequence[float]` | force·time/length | List of `n*n` places that the function fills. |
- **Result:** None. The function fills `c` (`n*n` flat places): the damping matrix `a0*M + a1*K`.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or a list is too short. See Inputs.
- **Method:** It computes `a0*m + a1*k` for each entry.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
c = [0.0] * 4
dynamics.rayleigh_damping_matrix(0.1, 0.01, m, k, 2, c)
print([round(x, 6) for x in c])
```

```text
[0.12, -0.01, -0.01, 0.12]
```
### `modal_damping_matrix`
- **In plain words:** Builds the damping matrix of a many-mass system from a damping ratio for each mode. Use it when you want a different damping for each mode.
- **Call:** `modal_damping_matrix(m: Sequence[float], phi: Sequence[float], omega2: Sequence[float], zeta: Sequence[float], n: int, work: MutableSequence[float], c: MutableSequence[float]) -> None` Also `modal_damping_matrix_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `m` | `Sequence[float]` | mass | Mass matrix, `n` by `n`, flat, row by row. Finite and symmetric. |
  | `phi` | `Sequence[float]` | none | Mode shapes, flat. Entry `j*n+i` is part `i` of mode `j`. Mass-normalized. |
  | `omega2` | `Sequence[float]` | (rad/time)² | Squares of the natural frequencies. Each finite and greater than 0. |
  | `zeta` | `Sequence[float]` | none | Damping ratio of each mode, `n` values. Each finite and 0 or more. |
  | `n` | `int` | count | Number of masses (the order of the matrices). 1 or more. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `n*n` places. |
  | `c` | `MutableSequence[float]` | force·time/length | List of `n*n` places that the function fills. |
- **Result:** None. The function fills `c` (`n*n` flat places): the damping matrix.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or a list is too short. See Inputs.
- **Method:** It computes `M·Phi·diag(2·zeta·omega)·Phiᵀ·M` and makes it symmetric.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
zeta = [0.05, 0.05]
work = [0.0] * 4
c = [0.0] * 4
dynamics.modal_damping_matrix(m, phi, omega2, zeta, 2, work, c)
print([round(x, 6) for x in c])
```

```text
[0.136603, -0.036603, -0.036603, 0.136603]
```
### `modal_damping_ratios`
- **In plain words:** Tells you the damping ratio that a damping matrix gives to each mode. Use it to check a damping matrix.
- **Call:** `modal_damping_ratios(c: Sequence[float], phi: Sequence[float], omega2: Sequence[float], n: int, zeta: MutableSequence[float]) -> None` Also `modal_damping_ratios_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `c` | `Sequence[float]` | force·time/length | Damping matrix, `n` by `n`, flat. Finite. |
  | `phi` | `Sequence[float]` | none | Mode shapes, flat. Entry `j*n+i` is part `i` of mode `j`. Mass-normalized. |
  | `omega2` | `Sequence[float]` | (rad/time)² | Squares of the natural frequencies. Each finite and greater than 0. |
  | `n` | `int` | count | Number of masses (the order of the matrices). 1 or more. |
  | `zeta` | `MutableSequence[float]` | none | List of `n` places that the function fills. |
- **Result:** None. The function fills `zeta` (`n` places): the damping ratio of each mode.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or a list is too short. See Inputs.
- **Method:** For mode `j` it computes `phi_jᵀ·C·phi_j / (2·omega_j)`.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
c = [0.2, 0.0, 0.0, 0.2]
zeta = [0.0] * 2
dynamics.modal_damping_ratios(c, phi, omega2, 2, zeta)
print([round(x, 6) for x in zeta])
```

```text
[0.1, 0.057735]
```
### `modes_work_len`
- **In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.
- **Call:** `modes_work_len(n: int) -> int` Also `modes_work_len_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `n` | `int` | count | the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`. |
- **Result:** Int: the length of the `work` list for `modes` (`3*n*n`).
- **Errors:**
  - none: This function does not fail for a normal `n`. For a very large `n`, `modes` rejects the answer.
- **Method:** It multiplies 3 by `n` by `n`.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(dynamics.modes_work_len(2))
```

```text
12
```
### `modes`
- **In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.
- **Call:** `modes(k: Sequence[float], m: Sequence[float], n: int, omega2: MutableSequence[float], phi: MutableSequence[float], work: MutableSequence[float]) -> None` Also `modes_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `k` | `Sequence[float]` | force/length | the stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite. |
  | `m` | `Sequence[float]` | mass | Mass matrix, `n` by `n`, flat. Finite, symmetric and positive definite. |
  | `n` | `int` | count | the number of masses. It must be 1 or more. |
  | `omega2` | `MutableSequence[float]` | (rad/time)² | List of `n` places that the function fills. |
  | `phi` | `MutableSequence[float]` | none | List of `n*n` places that the function fills. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `modes_work_len(n)` places. |
- **Result:** None. The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `n` is 0 or too large, a list is too short, or a matrix is not finite or not symmetric.
  - `NotPositiveDefiniteError` (`ArithmeticError`): the mass matrix is not positive definite. Read `index` and correct `m`.
  - `NotConvergedError` (`ArithmeticError`): the method did not settle in 30 sweeps. Read `found` (the sweep count) and check the matrices.
- **Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
print([round(x, 6) for x in omega2])
```

```text
[1.0, 3.0]
```
### `participation`
- **In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.
- **Call:** `participation(m: Sequence[float], n: int, phi: Sequence[float], iota: Sequence[float]) -> tuple[float, float]` Also `participation_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `m` | `Sequence[float]` | mass | Mass matrix, `n` by `n`, flat. All entries finite. |
  | `n` | `int` | count | the number of masses. It must be 1 or more. |
  | `phi` | `Sequence[float]` | none | One mode shape of `n` finite values. |
  | `iota` | `Sequence[float]` | none | Influence vector of `n` finite values (1 for each mass that moves with the ground). |
- **Result:** Tuple `(gamma, m_eff)`: participation factor and effective modal mass (mass units).
- **Errors:**
  - `InvalidInputError` (`ValueError`): `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the input.
- **Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
gamma, m_eff = dynamics.participation(m, 2, phi[0:2], [1.0, 1.0])
print(f"gamma={gamma:.6g} m_eff={m_eff:.6g}")
```

```text
gamma=1.41421 m_eff=2
```
### `modal_time_history`
- **In plain words:** Tells you the displacement of one point of a many-mass system at every time step of a ground record, by adding the response of each mode. Use it when you already have the modes.
- **Call:** `modal_time_history(basis: ModalBasis, zeta: float, ag: Sequence[float], dt: float, dof: int, work: MutableSequence[float], out: MutableSequence[float]) -> None` Also `modal_time_history_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `basis` | `ModalBasis` | none | The modal data (`ModalBasis`). |
  | `zeta` | `float` | none | Damping ratio. Finite and 0 or more. |
  | `ag` | `Sequence[float]` | length/time² | Ground acceleration record, one value for each time step. Not empty. Every value finite. |
  | `dt` | `float` | time | Time step. Finite and greater than 0. |
  | `dof` | `int` | index | Degree of freedom to read, from 0 to `n-1`. |
  | `work` | `MutableSequence[float]` | none | Scratch list of at least `3*len(ag)` places. |
  | `out` | `MutableSequence[float]` | length | List of at least `len(ag)` places that the function fills. |
- **Result:** None. The function fills `out` (`len(ag)` places): the displacement of degree of freedom `dof` at each time step.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid or a list is too short. See Inputs.
- **Method:** It adds the exact step response of each mode under `-ag`, each times its mode shape at `dof` and its participation factor.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
gamma = [
    dynamics.participation(m, 2, phi[0:2], [1.0, 1.0])[0],
    dynamics.participation(m, 2, phi[2:4], [1.0, 1.0])[0],
]
basis = dynamics.ModalBasis(omega2, phi, 2, gamma)
ag = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0]
work = [0.0] * 24
out = [0.0] * 8
dynamics.modal_time_history(basis, 0.05, ag, 0.01, 0, work, out)
print([f"{x:.4g}" for x in out[:4]])
```

```text
['0', '-1.666e-05', '-9.994e-05', '-0.0001831']
```
### `modal_force_frf`
- **In plain words:** Tells you the steady shake of each mass when a force goes up and down at one frequency. The answer is a complex number for each mass. Use it to see how a many-mass system answers at one frequency.
- **Call:** `modal_force_frf(omega2: Sequence[float], phi: Sequence[float], n: int, zeta: float, force: Sequence[float], w: float, out: MutableSequence[float]) -> None` Also `modal_force_frf_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `omega2` | `Sequence[float]` | (rad/time)² | Squares of the natural frequencies. Each finite and greater than 0. |
  | `phi` | `Sequence[float]` | none | Mode shapes, flat. Entry `j*n+i` is part `i` of mode `j`. Mass-normalized. |
  | `n` | `int` | count | Number of masses (the order of the matrices). 1 or more. |
  | `zeta` | `float` | none | Damping ratio. Finite and 0 or more. |
  | `force` | `Sequence[float]` | force | Load vector, one value for each mass. Finite. |
  | `w` | `float` | rad/time | Frequency of the load. Finite and 0 or more. With `zeta` 0 it must not equal a natural frequency. |
  | `out` | `MutableSequence[float]` | length per unit force | List of at least `2*n` places that the function fills. |
- **Result:** None. The function fills `out` (`2*n` places): the real and imaginary part of the displacement of each mass, in pairs.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, a list is too short, or `zeta` is 0 and `w` equals a natural frequency. See Inputs.
- **Method:** It adds the response of each mode, `1/(omega² - w² + i·2·zeta·omega·w)`, times its mode shape.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
out = [0.0] * 4
dynamics.modal_force_frf(omega2, phi, 2, 0.05, [1.0, 0.0], 0.5, out)
print([f"{x:.4g}" for x in out])
```

```text
['0.8454', '-0.04997', '0.4821', '-0.03853']
```
### `modal_ground_frf`
- **In plain words:** Tells you the steady shake of each mass when the ground goes up and down at one frequency. The answer is a complex number for each mass. Use it to see how a many-mass system answers to ground shaking.
- **Call:** `modal_ground_frf(basis: ModalBasis, zeta: float, w: float, out: MutableSequence[float]) -> None` Also `modal_ground_frf_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `basis` | `ModalBasis` | none | The modal data (`ModalBasis`). |
  | `zeta` | `float` | none | Damping ratio. Finite and 0 or more. |
  | `w` | `float` | rad/time | Frequency of the ground movement. Finite and 0 or more. With `zeta` 0 it must not equal a natural frequency. |
  | `out` | `MutableSequence[float]` | length per unit acceleration | List of at least `2*n` places that the function fills. |
- **Result:** None. The function fills `out` (`2*n` places): the real and imaginary part of the displacement of each mass, in pairs.
- **Errors:**
  - `InvalidInputError` (`ValueError`): an input is not valid, a list is too short, or `zeta` is 0 and `w` equals a natural frequency. See Inputs.
- **Method:** It adds `-phi·gamma/(omega² - w² + i·2·zeta·omega·w)` for each mode.
- **Example:**
```python
import pyrmathdynamics as dynamics

m = [1.0, 0.0, 0.0, 1.0]
k = [2.0, -1.0, -1.0, 2.0]
omega2, phi, work = [0.0] * 2, [0.0] * 4, [0.0] * dynamics.modes_work_len(2)
dynamics.modes(k, m, 2, omega2, phi, work)
gamma = [
    dynamics.participation(m, 2, phi[0:2], [1.0, 1.0])[0],
    dynamics.participation(m, 2, phi[2:4], [1.0, 1.0])[0],
]
basis = dynamics.ModalBasis(omega2, phi, 2, gamma)
out = [0.0] * 4
dynamics.modal_ground_frf(basis, 0.05, 0.5, out)
print([f"{x:.4g}" for x in out])
```

```text
['-1.327', '0.0885', '-1.327', '0.0885']
```
### `srss`
- **In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.
- **Call:** `srss(r: Sequence[float]) -> float` Also `srss_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `r` | `Sequence[float]` | any, one unit | Peak value of each mode. Not empty. Every value finite. A value can be negative. |
- **Result:** Float: the combined value, in the unit of `r`. 0 or more.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `r` is empty or has a value that is not finite. Correct the input.
- **Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(f"{dynamics.srss([3.0, 4.0]):.6g}")
```

```text
5
```
### `cqc_correlation`
- **In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.
- **Call:** `cqc_correlation(beta: float, zeta: float) -> float` Also `cqc_correlation_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `beta` | `float` | none | Frequency of one mode divided by the frequency of the other. Finite and greater than 0. |
  | `zeta` | `float` | none | Damping ratio of both modes. Finite and greater than 0. |
- **Result:** Float: the correlation, from 0 to 1 (1 when `beta` is 1).
- **Errors:**
  - `InvalidInputError` (`ValueError`): `beta` or `zeta` is not finite or not greater than 0. Correct the input.
- **Method:** It uses the closed-form CQC formula for equal damping.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(f"{dynamics.cqc_correlation(1.0, 0.05):.6g} {dynamics.cqc_correlation(2.0, 0.05):.6g}")
```

```text
1 0.0184865
```
### `cqc`
- **In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.
- **Call:** `cqc(r: Sequence[float], omega: Sequence[float], zeta: float) -> float` Also `cqc_f32`: it rounds inputs to f32 and calculates in f32.
- **Inputs:**
  | Name | Type | Unit | Meaning and limits |
  | --- | --- | --- | --- |
  | `r` | `Sequence[float]` | any, one unit | Peak value of each mode. Not empty. Every value finite. |
  | `omega` | `Sequence[float]` | rad/time | Natural frequency of each mode, same order and length as `r`. Each finite and greater than 0. Give `omega`, not `omega²`. |
  | `zeta` | `float` | none | One damping ratio for all modes. Finite and greater than 0. |
- **Result:** Float: the combined value, in the unit of `r`. 0 or more.
- **Errors:**
  - `InvalidInputError` (`ValueError`): `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the input.
- **Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.
- **Example:**
```python
import pyrmathdynamics as dynamics

print(f"{dynamics.cqc([3.0, 4.0], [10.0, 10.5], 0.05):.6g}")
```

```text
6.66175
```
### `rayleigh_ratio_batch`

**In plain words:** Calculate each input lane and write the results to your list.

**Call:** `rayleigh_ratio_batch(a0, a1, omega, out)`; `rayleigh_ratio_batch_f32` uses single precision.

**Inputs:** Dimensionless real inputs in equal length flat lists; `out` has room for each result.
The `a0` and `a1` inputs can also be scalars; their units are inverse time and time, and `omega` is radians per unit time.

**Result:** Writes dimensionless damping ratios or correlation coefficients into `out`; returns `None`.

**Errors:** Invalid physical input raises `ValueError`; unequal lengths or a short output list raise `ValueError`.

**Method:** Applies the corresponding scalar function independently to each lane.

**Example:**

```python
import pyrmathdynamics as dynamics

out = [0.0]
dynamics.rayleigh_ratio_batch(0.0, 0.5, [1.0], out)
print(out)
```

```text
[0.25]
```

### `cqc_correlation_batch`

**In plain words:** Calculate each input lane and write the results to your list.

**Call:** `cqc_correlation_batch(beta, zeta, out)`; `cqc_correlation_batch_f32` uses single precision.

**Inputs:** Dimensionless real inputs in equal length flat lists; `out` has room for each result.

**Result:** Writes dimensionless damping ratios or correlation coefficients into `out`; returns `None`.

**Errors:** Invalid physical input raises `ValueError`; unequal lengths or a short output list raise `ValueError`.

**Method:** Applies the corresponding scalar function independently to each lane.

**Example:**

```python
import pyrmathdynamics as dynamics

out = [0.0]
dynamics.cqc_correlation_batch([1.0], [0.05], out)
print(out)
```

```text
[1.0]
```

## Errors

`DynamicsError` is the base class of the calculation errors. It has these subclasses:
- `InvalidInputError` (also a `ValueError`): an input is not valid. Correct the input.
- `UnstableError` (also an `ArithmeticError`): the time step is at or above the stable limit. Use a smaller step.
- `NotPositiveDefiniteError` (also an `ArithmeticError`): the mass matrix is not positive definite. Correct the mass matrix.
- `NotConvergedError` (also an `ArithmeticError`): the mode calculation did not converge.
- `NullPointerError` (also a `ValueError`): a required value was missing.
- `PanicError` and `UnknownError` (also `ArithmeticError`): the library caught an internal or unknown failure.
`LibraryNotFoundError` (a subclass of `OSError`) occurs at import when the compiled library does not load.
Argument checks in Python can raise `TypeError`, `ValueError` or `OverflowError`.
Each calculation error has these attributes:
- `kind_name`: the name of the kind of error.
- `name`: the input that caused the error.
- `position`: the zero-based position of that argument, or `None`.
- `reason`: the text of the check that failed.
- `expected_value` and `found_value`: for example the stable limit of an `UnstableError`. They exist only when the library gives them.
- `expected`, `found` and `index`: counts and the failing column, when given.
```python
import pyrmathdynamics as dynamics

system = dynamics.Sdof(omega=20.0, zeta=0.05)
try:
    dynamics.free_response(system, u0=float("nan"), v0=0.0, t=0.1)
except dynamics.InvalidInputError as error:
    print("kind:", error.kind_name)
    print("field:", error.name)
    print("argument position:", error.position)
    print("reason:", error.reason)
```

```text
kind: invalid_input
field: u0
argument position: 1
reason: must be finite
```
## Number types

Python `float` inputs keep the same results as before. Counts such as `n` and `cycles` stay integers.
The `_f32` names calculate in single precision and return Python floats holding those results.
When every real input is a `numpy.float32`, the plain name also uses single precision.
The package does not import numpy; import it yourself when you need that type.
A finite input above the single precision range raises `ValueError`.
A `bool` is refused as a real input.

The two batch functions accept integers and `fractions.Fraction` values under the same names.
Their ratio forms round inputs once and return floats in your output list.
If a float is beside an integer or fraction, the calculation uses the plain float form.
An integer that cannot be held exactly by a float raises `ValueError`, including `2**53 + 1`.
A zero denominator is refused by `Fraction` before the call. Ratio numerators and denominators
must fit signed 64-bit integers after reduction.

```python
from fractions import Fraction
import pyrmathdynamics as dynamics

print(dynamics.rayleigh_ratio(0.0, 0.5, 1.0))
out = [0.0]
dynamics.rayleigh_ratio_batch(0, 1, [1], out)
print(out)
dynamics.rayleigh_ratio_batch(Fraction(0), Fraction(1, 2), [Fraction(1)], out)
print(out)
print(dynamics.rayleigh_ratio_f32(0.0, 0.5, 1.0))
```

```text
0.25
[0.5]
[0.25]
0.25
```

With numpy already imported, `dynamics.rayleigh_ratio(numpy.float32(0), numpy.float32(0.5), numpy.float32(1))`
gives `0.25` through the single precision form.
No current indexed Python function has an exact result; an exact result would be a `Fraction`.
All other functions in the Functions section have no ratio or integer form: their shared index
has no such form. Keep using their float forms. Systems, matrices and flat input and output
lists retain their existing float storage; no new native allocation is needed.

## Accuracy

The Rust crate is checked against reference rows in f32 and f64.
These rows include error rows and comparisons with scipy and numpy.
Reference values come from mpmath at 60 digits.
The Python tests compare the results of the package with the Rust results, bit for bit.
The [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json) lists the largest measured error of each function that has reference values.
These measurements do not guarantee the accuracy for every input.
## Release notes

- **Unreleased**
  - A C library, a Go package and a Perl module are in the repository, in no package registry. They do not change this package.
- **Python 0.1.2 (2026-12-14)**
  - New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
  - No change to the functions or their results.
- **Python 0.1.1 (2026-12-09)**
  - First release of `pyrmathdynamics` on PyPI. It works with f64 and f32 numbers.
- **Rust 0.1.1 (2026-12-08)** and **Rust 0.1.0 (2026-12-07)**: the Rust crate `ricemath-dynamics` on crates.io. This package calls it.
The [full change log](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md) has the notes of all languages.
## Numbers with an uncertainty

Plain calls do not change. A function of the list in [docs/python.md](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/python.md) also takes, under the same name, any object that has the attributes `nominal` and `std_dev`:

```python
plain = pyrmathdynamics.resonance_peak(0.05)
measured = pyrmathdynamics.resonance_peak(Measured(0.05, 0.002))  # value and std_dev of the input
```

The result has an uncertain value in each field, with the bits of the plain value. Near a limit of an input, `NearLimitWarning` names the input.

The [guide page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, corners, unavailable outputs and correlated inputs.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
