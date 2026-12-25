# MATLAB and Octave: structural dynamics

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor.
This library tells you how they shake.
You describe the system with a few numbers. You give the force or ground movement.
The library gives displacement, velocity and acceleration: how far it moves, how fast it moves,
and how fast its velocity changes. It calculates values. It does not read records or draw graphs.
It contains no design code rules.

A single degree of freedom (SDOF) system has one mass that moves in one direction.
A multi degree of freedom (MDOF) system has several masses or directions.
The natural frequency `omega` is in radians per second. The natural period is the time of one cycle.
The damping ratio `zeta` describes how fast free motion dies out. Five percent damping is `0.05`.
A mode is one pattern of free motion. A mass-normalized mode has `phi' * M * phi = 1`.
A finite number has a value other than NaN or infinity.
A normal number is nonzero and is outside the range of very small subnormal numbers.
Use one unit system throughout. The tables below use kg, m and s.

## Install

Build from a source checkout. There is no package index install command.
The Octave package requires Octave 8.0 or later. The build below targets Linux with a C compiler,
`mkoctfile`, and Rust with Cargo. MATLAB needs its own configured MEX C compiler.
No minimum MATLAB version is established. MATLAB builds and other platforms need local verification.

From the repository root, build the C library:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-dynamics-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
    target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm \
    -o target/matlab/ricemath_dynamics_mex.mex
```

In Octave, add the functions and the MEX file to the path:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

You can also build and install a local Octave package:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempname(), 'target/matlab/ricemath_dynamics_mex.mex');
pkg('install', '-local', tarball);
pkg load ricemath-dynamics
```

For MATLAB, first build the C library as above. Then compile the gateway from the repository root:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_dynamics_capi.a -output ricemath_dynamics_mex
addpath('matlab/src', 'matlab/generated');
```

MATLAB uses this MEX file in the current folder. It does not use Octave's `pkg` command.
Both environments use the package prefix `ricemath.dynamics.`. No import statement is needed.

## Quick start

Run this program from the repository root after the Octave build, or after the MATLAB build.
It models a 1000 kg equipment support with stiffness 4000 N/m and damping 200 N s/m.
The initial offset is 10 mm. It prints the free response after 0.7 s.

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.free_response(sys, 0.01, 0, 0.7);
fprintf('u = %.6f m, v = %.6f m/s, a = %.6f m/s^2\n', y);
```
```text
u = 0.002061 m, v = -0.018394 m/s, a = -0.004564 m/s^2
```

Catch an invalid frequency with `try` and `catch`:

```matlab
try
    ricemath.dynamics.sdof_new(-2, 0.05);
catch caught
    fprintf('%s\n', caught.identifier);
end
```
```text
ricemath:dynamics:invalid_input
```

## Functions

Elementwise functions accept full real `double` or `single` arrays.
Non-scalar inputs must have the same shape. Scalars expand to that shape.
For an `a` by `b` input, a result with `d` fields has shape `a` by `b` by `d`. To read a field, use `y(:,:,field_number)`.
For scalar inputs, multiple fields form a 1 by `d` row.
A system is one struct with numeric fields `omega` and `zeta` of compatible shape.
Buffer functions require scalar settings and flat row or column vectors.
They return column vectors. They allocate their output and work memory for you.
For these functions, `h` is the sample count, `q` is the period count, and `n` is the matrix order.
Matrix inputs are flat lists in row order. Use `reshape(A.', [], 1)` to flatten a MATLAB matrix `A`.
Mode shapes are stored one mode at a time: component `i` of mode `j` is at `(j-1)*n+i`.

Work buffers are automatic. The Rust helper `modes_work_len` has no MATLAB wrapper.
Not in this language: modes_work_len

The examples below use illustrative engineering inputs, not a measured earthquake record.
The short acceleration record represents a sampled ground pulse in m/s².
Each example is independent after installation. Printed values are rounded to six decimal places.

| Function | Use |
| --- | --- |
| [`newmark`](#newmark) | newmark |
| [`central_difference`](#central_difference) | central difference |
| [`piecewise_exact`](#piecewise_exact) | piecewise exact |
| [`piecewise_peak`](#piecewise_peak) | piecewise peak |
| [`response_spectrum`](#response_spectrum) | response spectrum |
| [`modes`](#modes) | modes |
| [`participation`](#participation) | participation |
| [`srss`](#srss) | srss |
| [`cqc`](#cqc) | cqc |
| [`sdof_new`](#sdof_new) | sdof new |
| [`sdof_from_period`](#sdof_from_period) | sdof from period |
| [`sdof_from_mass_stiffness`](#sdof_from_mass_stiffness) | sdof from mass stiffness |
| [`harmonic_response`](#harmonic_response) | harmonic response |
| [`resonance_peak`](#resonance_peak) | resonance peak |
| [`rayleigh_coefficients`](#rayleigh_coefficients) | rayleigh coefficients |
| [`rayleigh_ratio`](#rayleigh_ratio) | rayleigh ratio |
| [`zeta_from_decay`](#zeta_from_decay) | zeta from decay |
| [`zeta_from_half_power`](#zeta_from_half_power) | zeta from half power |
| [`cqc_correlation`](#cqc_correlation) | cqc correlation |
| [`sdof_period`](#sdof_period) | sdof period |
| [`sdof_damped_omega`](#sdof_damped_omega) | sdof damped omega |
| [`free_response`](#free_response) | free response |
| [`step_response`](#step_response) | step response |
| [`rectangular_pulse_response`](#rectangular_pulse_response) | rectangular pulse response |
| [`ramp_step_response`](#ramp_step_response) | ramp step response |
| [`rayleigh_damping_matrix`](#rayleigh_damping_matrix) | rayleigh damping matrix |
| [`modal_damping_matrix`](#modal_damping_matrix) | modal damping matrix |
| [`modal_damping_ratios`](#modal_damping_ratios) | modal damping ratios |
| [`newmark_bilinear`](#newmark_bilinear) | newmark bilinear |
| [`newmark_mdof`](#newmark_mdof) | newmark mdof |
| [`energy_history`](#energy_history) | energy history |
| [`input_energy_spectrum`](#input_energy_spectrum) | input energy spectrum |
| [`modal_time_history`](#modal_time_history) | modal time history |
| [`modal_force_frf`](#modal_force_frf) | modal force frf |
| [`modal_ground_frf`](#modal_ground_frf) | modal ground frf |
| [`response_spectrum_total`](#response_spectrum_total) | response spectrum total |
| [`ductility_demand`](#ductility_demand) | ductility demand |
| [`yield_strength_for_ductility`](#yield_strength_for_ductility) | yield strength for ductility |
| [`constant_ductility_spectrum`](#constant_ductility_spectrum) | constant ductility spectrum |
| [`half_sine_pulse_response`](#half_sine_pulse_response) | half sine pulse response |
| [`triangular_pulse_response`](#triangular_pulse_response) | triangular pulse response |
| [`version`](#version) | Library version |

### `newmark`
**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.  
**Call:** `ricemath.dynamics.newmark(sys, gamma, beta, dt, p, init)`. This is a buffer function. gamma and beta must be positive. Use 0.5 and 0.25 for average acceleration. Stability depends on the settings and time step.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `gamma` | scalar (double or single) | 1 | Newmark velocity setting | finite and > 0 |
| `beta` | scalar (double or single) | 1 | Newmark acceleration setting | finite and > 0 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `p` | h-vector (double or single) | m/s² | Force per unit mass at each sample | nonempty and finite |
| `init` | 2-vector (double or single) | m; m/s | Initial displacement and velocity | finite |

**Result:** 3h values: interleaved displacement u, velocity v, acceleration a. Units: m, m/s, m/s² per sample. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.newmark(sys, 0.5, 0.25, 0.1, -ag, [0 0]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 0.000000 -0.000000 -0.001961 -0.039216 -0.784314 -0.006747 -0.056517 0.438293 -0.011666 -0.041850 -0.144967 -0.016030 -0.045438 0.073208
```
**Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `central_difference`
**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.  
**Call:** `ricemath.dynamics.central_difference(sys, dt, p, init)`. This is a buffer function. Use omega*dt < 2. Decrease dt if this limit is reached.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `p` | h-vector (double or single) | m/s² | Force per unit mass at each sample | nonempty and finite |
| `init` | 2-vector (double or single) | m; m/s | Initial displacement and velocity | finite |

**Result:** 3h values: interleaved u, v, a. Units: m, m/s, m/s² per sample. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. `ricemath:dynamics:unstable` if omega*dt >= 2; reduce dt. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.central_difference(sys, 0.1, -ag, [0 0]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 0.000000 -0.000000 0.000000 -0.039604 -0.792079 -0.007921 -0.057053 0.443094 -0.011411 -0.042194 -0.145919 -0.016360 -0.045761 0.074591
```
**Method:** It uses the explicit central difference formulas.

### `piecewise_exact`
**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.  
**Call:** `ricemath.dynamics.piecewise_exact(sys, dt, p, init)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `p` | h-vector (double or single) | m/s² | Force per unit mass at each sample | nonempty and finite |
| `init` | 2-vector (double or single) | m; m/s | Initial displacement and velocity | finite |

**Result:** 3h values: interleaved u, v, a. Units: m, m/s, m/s² per sample. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.piecewise_exact(sys, 0.1, -ag, [0 0]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 0.000000 -0.000000 -0.001324 -0.039603 -0.786783 -0.007167 -0.056793 0.440026 -0.011623 -0.042095 -0.145088 -0.016192 -0.045630 0.073894
```
**Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `piecewise_peak`
**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.  
**Call:** `ricemath.dynamics.piecewise_peak(sys, dt, p)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `p` | h-vector (double or single) | m/s² | Force per unit mass at each sample | nonempty and finite |

**Result:** one sampled absolute displacement peak. Units: m. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.piecewise_peak(sys, 0.1, -ag);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.016192
```
**Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `response_spectrum`
**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.  
**Call:** `ricemath.dynamics.response_spectrum(ag, dt, zeta, periods)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `periods` | q-vector (double or single) | s | Natural periods to evaluate | nonempty; finite and > 0 |

**Result:** 3q values, in `[SD, PSV, PSA]` groups. SD is the largest sampled absolute displacement. PSV = omega*SD is pseudo velocity. PSA = omega²*SD is pseudo acceleration. These pseudo values use the displacement peak. Units: m, m/s, m/s² per period. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.response_spectrum(ag, 0.1, 0.05, [0.5 1]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.004363 0.054828 0.688989 0.007829 0.049189 0.309065
```
**Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `modes`
**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.  
**Call:** `ricemath.dynamics.modes(k, m, n)`. This is a buffer function. Pass k and m as n*n entries. Both matrices must be symmetric. The mass matrix must be positive definite. The result starts with n eigenvalues, then n*n mode components. Negative eigenvalues indicate an unstable stiffness model.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | vector; see call notes (double or single) | N/m | Stiffness or flat stiffness matrix | finite; see call notes |
| `m` | vector; see call notes (double or single) | kg | Mass or flat mass matrix | finite; see call notes |
| `n` | scalar whole number (double or single) | 1 | Matrix order | >= 1; sizes must fit available memory |

**Result:** n `omega2` values followed by n*n `phi` values. omega2 contains eigenvalues in increasing order. phi contains mass-normalized mode shapes, one mode at a time. Take sqrt(omega2) for the natural frequencies when the eigenvalues are positive. Units: rad²/s² for omega2; 1/sqrt(kg) for phi. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. `ricemath:dynamics:not_positive_definite` for a failed matrix factorization; correct the mass or effective stiffness matrix. `ricemath:dynamics:not_converged` if 30 Jacobi sweeps fail; check matrix conditioning. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.modes([4000 0 0 9000], [1000 0 0 1000], 2);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 4.000000 9.000000 0.031623 0.000000 0.000000 0.031623
```
**Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `participation`
**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.  
**Call:** `ricemath.dynamics.participation(m, n, phi, iota)`. This is a buffer function. phi is one n-entry mode. m has n*n entries. Its modal mass phi transpose M phi must be positive.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | vector; see call notes (double or single) | kg | Mass or flat mass matrix | finite; see call notes |
| `n` | scalar whole number (double or single) | 1 | Matrix order | >= 1; sizes must fit available memory |
| `phi` | vector (double or single) | 1/sqrt(kg) | Mass-normalized mode shapes | finite; n or n*n entries as stated |
| `iota` | n-vector (double or single) | 1 | Ground influence at each coordinate | finite |

**Result:** `[gamma, effective mass]`: the strength of one mode under ground motion and the part of the mass moved by that mode. Units: sqrt(kg) for gamma with mass-normalized phi; kg for effective mass. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.participation([1000 0 0 1000], 2, [1 0]/sqrt(1000), [1 1]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 31.622777 1000.000000
```
**Method:** It calculates gamma = (phi' * M * iota) / (phi' * M * phi) and effective mass = gamma squared times (phi' * M * phi).

### `srss`
**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.  
**Call:** `ricemath.dynamics.srss(r)`. This is a buffer function. r is a nonempty vector of finite signed modal peaks in one common unit.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | vector (double or single) | common peak unit | Signed modal peaks | nonempty and finite |

**Result:** one combined peak. Units: the unit of r. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.srss([0.003 0.004]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.005000
```
**Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `cqc`
**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.  
**Call:** `ricemath.dynamics.cqc(r, omega, zeta)`. This is a buffer function. r and omega are nonempty vectors of the same length. r contains finite modal peaks in one common unit. zeta must be positive.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | vector (double or single) | common peak unit | Signed modal peaks | nonempty and finite |
| `omega` | vector; see call notes (double or single) | rad/s | Natural frequencies | finite and > 0 |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and > 0 |

**Result:** one combined peak. Units: the unit of r. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.cqc([0.003 0.004], [2 3], 0.05);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.005131
```
**Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

### `sdof_new`
**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.  
**Call:** `ricemath.dynamics.sdof_new(omega, zeta)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega` | double or single array | rad/s | Natural frequency | finite, normal and > 0 |
| `zeta` | double or single | 1 | Damping ratio | finite and >= 0 |

**Result:** Struct with fields omega (rad/s) and zeta (dimensionless). Units: field units as stated.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.sdof_new(2, 0.05);
fprintf('omega = %.6f, zeta = %.6f\n', y.omega, y.zeta);
```
```text
omega = 2.000000, zeta = 0.050000
```
**Method:** It checks the two numbers and keeps them.

### `sdof_from_period`
**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.  
**Call:** `ricemath.dynamics.sdof_from_period(period, zeta)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `period` | double or single | s | Natural period | finite and > 0 |
| `zeta` | double or single | 1 | Damping ratio | finite and >= 0 |

**Result:** Struct with fields omega (rad/s) and zeta (dimensionless). Units: field units as stated.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.sdof_from_period(0.5, 0.05);
fprintf('omega = %.6f, zeta = %.6f\n', y.omega, y.zeta);
```
```text
omega = 12.566371, zeta = 0.050000
```
**Method:** It divides 2 pi by the period and then checks the result as `Sdof::new` does.

### `sdof_from_mass_stiffness`
**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.  
**Call:** `ricemath.dynamics.sdof_from_mass_stiffness(m, k, c)`. This is an elementwise function. m and k must be positive. c must be nonnegative. Derived omega and zeta must fit the selected number class.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | double or single array | kg | Mass of each one-mass system | finite and > 0 |
| `k` | double or single array | N/m | Spring stiffness of each system | finite and > 0 |
| `c` | double or single array | N s/m | Damping coefficient of each system | finite and >= 0 |

**Result:** Struct with fields omega (rad/s) and zeta (dimensionless). Units: field units as stated.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
fprintf('omega = %.6f, zeta = %.6f\n', y.omega, y.zeta);
```
```text
omega = 2.000000, zeta = 0.050000
```
**Method:** It sets `omega` to the square root of `k` over `m`, and `zeta` to `c` over twice the square root of `k` times `m`.

### `harmonic_response`
**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.  
**Call:** `ricemath.dynamics.harmonic_response(zeta, r)`. This is an elementwise function. Do not use zeta = 0 with r = 1: the response is unbounded.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zeta` | double or single | 1 | Damping ratio | finite and >= 0 |
| `r` | double or single | 1 | Frequency ratio | finite and >= 0 |

**Result:** `[rd, phase, rv, ra, tr]`: displacement amplification, phase lag, velocity amplification, acceleration amplification and force transmissibility (force passed to the support divided by applied force). Units: all factors dimensionless; phase in rad. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. Undamped resonance also gives `invalid_input`; use positive damping or change the frequency. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.harmonic_response(0.05, 0.8);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 2.711631 0.218669 2.169305 1.735444 2.720294
```
**Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `resonance_peak`
**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.  
**Call:** `ricemath.dynamics.resonance_peak(zeta)`. This is an elementwise function. zeta must be positive. Zero damping has an unbounded resonance peak.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `zeta` | double or single | 1 | Damping ratio | finite and > 0 |

**Result:** `[r_peak, rd_peak]`: excitation-to-natural frequency ratio at the displacement peak, and the peak displacement amplification. Units: dimensionless. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.resonance_peak(0.05);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.997497 10.012523
```
**Method:** It uses the closed-form place of the maximum of the displacement factor.

### `rayleigh_coefficients`
**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.  
**Call:** `ricemath.dynamics.rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega_i` | double or single | rad/s | First natural frequency | finite and > 0; differs from omega_j |
| `omega_j` | double or single | rad/s | Second natural frequency | finite and > 0; differs from omega_i |
| `zeta_i` | double or single | 1 | Damping at first frequency | finite and >= 0 |
| `zeta_j` | double or single | 1 | Damping at second frequency | finite and >= 0 |

**Result:** `[a0, a1]`: the mass and stiffness multipliers in C = a0 M + a1 K. Units: 1/s for a0; s for a1. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.rayleigh_coefficients(2, 6, 0.05, 0.05);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.150000 0.012500
```
**Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `rayleigh_ratio`
**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.  
**Call:** `ricemath.dynamics.rayleigh_ratio(a0, a1, omega)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | double or single | 1/s | Mass multiplier for Rayleigh damping | finite |
| `a1` | double or single | s | Stiffness multiplier for Rayleigh damping | finite |
| `omega` | double or single | rad/s | Natural frequencies | finite and > 0 |

**Result:** a real array with the shape of the inputs. Units: dimensionless. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.rayleigh_ratio(0.15, 0.0125, 4);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.043750
```
**Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `zeta_from_decay`
**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.  
**Call:** `ricemath.dynamics.zeta_from_decay(u_first, u_last, cycles)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `u_first` | double or single | m | First positive peak | finite and > 0 |
| `u_last` | double or single | m | Later positive peak | finite; 0 < u_last <= u_first |
| `cycles` | double or single whole number | 1 | Full cycles between peaks | 1 through 4294967295 |

**Result:** a real array with the shape of the inputs. Units: dimensionless. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.zeta_from_decay(0.01, 0.005, 2);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.055075
```
**Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `zeta_from_half_power`
**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.  
**Call:** `ricemath.dynamics.zeta_from_half_power(f1, f2)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f1` | double or single | Hz | Lower half-power frequency | finite and > 0 |
| `f2` | double or single | Hz | Upper half-power frequency | finite and > f1 |

**Result:** a real array with the shape of the inputs. Units: dimensionless. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.zeta_from_half_power(1.8, 2.2);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.097590
```
**Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `cqc_correlation`
**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.  
**Call:** `ricemath.dynamics.cqc_correlation(beta, zeta)`. This is an elementwise function. beta and zeta must be positive.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beta` | double or single | 1 | Ratio of modal frequencies | finite and > 0 |
| `zeta` | double or single | 1 | Damping ratio | finite and > 0 |

**Result:** a real array with the shape of the inputs. Units: dimensionless. The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.cqc_correlation(1.1, 0.05);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.523215
```
**Method:** It uses the closed-form CQC formula for equal damping.

### `sdof_period`
**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.  
**Call:** `ricemath.dynamics.sdof_period(sys)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |

**Result:** a real array with the shape of the inputs. Units: s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.sdof_period(sys);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 3.141593
```
**Method:** It divides 2 pi by `omega`.

### `sdof_damped_omega`
**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.  
**Call:** `ricemath.dynamics.sdof_damped_omega(sys)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |

**Result:** a real array with the shape of the inputs. Units: rad/s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.sdof_damped_omega(sys);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 1.997498
```
**Method:** It multiplies `omega` by the square root of 1 minus `zeta` squared, or gives 0 if `zeta` is 1 or more.

### `free_response`
**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.  
**Call:** `ricemath.dynamics.free_response(sys, u0, v0, t)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `u0` | double or single | m | Initial displacement | finite |
| `v0` | double or single | m/s | Initial velocity | finite |
| `t` | double or single | s | Time since load or motion starts | finite and >= 0 |

**Result:** u, v, a along the last dimension. Units: m, m/s, m/s². The numeric result uses the input shape, with fields in the last dimension.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.free_response(sys, 0.01, 0, 0.7);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.002061 -0.018394 -0.004564
```
**Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `step_response`
**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.  
**Call:** `ricemath.dynamics.step_response(sys, t)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `t` | double or single | s | Time since load or motion starts | finite and >= 0 |

**Result:** normalized displacement u, velocity v along the last dimension. Units: dimensionless u; 1/s for v, both per unit static deflection. The numeric result uses the input shape, with fields in the last dimension. Multiply u and v by the reference force divided by stiffness to obtain m and m/s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.step_response(sys, 0.7);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.793930 1.839397
```
**Method:** It adds 1 to the free response that starts at minus 1.

### `rectangular_pulse_response`
**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.  
**Call:** `ricemath.dynamics.rectangular_pulse_response(sys, td, t)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | double or single | s | Pulse duration | finite and > 0 |
| `t` | double or single | s | Time since load or motion starts | finite and >= 0 |

**Result:** normalized displacement u, velocity v along the last dimension. Units: dimensionless u; 1/s for v, both per unit static deflection. The numeric result uses the input shape, with fields in the last dimension. Multiply u and v by the reference force divided by stiffness to obtain m and m/s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.rectangular_pulse_response(sys, 0.2, 0.7);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.348922 0.237817
```
**Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `ramp_step_response`
**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.  
**Call:** `ricemath.dynamics.ramp_step_response(sys, tr, t)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `tr` | double or single | s | Load rise time | finite and > 0 |
| `t` | double or single | s | Time since load or motion starts | finite and >= 0 |

**Result:** normalized displacement u, velocity v along the last dimension. Units: dimensionless u; 1/s for v, both per unit static deflection. The numeric result uses the input shape, with fields in the last dimension. Multiply u and v by the reference force divided by stiffness to obtain m and m/s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.ramp_step_response(sys, 0.2, 0.7);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.615498 1.744609
```
**Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `rayleigh_damping_matrix`
**In plain words:** Builds the damping matrix from the mass and stiffness matrices. Use it when you know the two Rayleigh coefficients.  
**Call:** `ricemath.dynamics.rayleigh_damping_matrix(a0, a1, m, k, n)`. This is a buffer function. m and k have n*n entries. The result is the flat matrix in row order.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a0` | scalar (double or single) | 1/s | Mass multiplier for Rayleigh damping | finite |
| `a1` | scalar (double or single) | s | Stiffness multiplier for Rayleigh damping | finite |
| `m` | vector; see call notes (double or single) | kg | Mass or flat mass matrix | finite; see call notes |
| `k` | vector; see call notes (double or single) | N/m | Stiffness or flat stiffness matrix | finite; see call notes |
| `n` | scalar whole number (double or single) | 1 | Matrix order | >= 1; sizes must fit available memory |

**Result:** n*n values of the damping matrix c. Units: N s/m. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.rayleigh_damping_matrix(0.15, 0.0125, [1000 0 0 1000], [4000 0 0 9000], 2);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 200.000000 0.000000 0.000000 262.500000
```
**Method:** It forms C = a0 M + a1 K.

### `modal_damping_matrix`
**In plain words:** Builds a damping matrix from the damping ratio of each mode. Use it with mass-normalized mode shapes.  
**Call:** `ricemath.dynamics.modal_damping_matrix(m, phi, omega2, zeta, n)`. This is a buffer function. m and phi have n*n entries. omega2 and zeta have n entries. Each mode must be mass-normalized.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | vector; see call notes (double or single) | kg | Mass or flat mass matrix | finite; see call notes |
| `phi` | vector (double or single) | 1/sqrt(kg) | Mass-normalized mode shapes | finite; n or n*n entries as stated |
| `omega2` | n-vector (double or single) | rad²/s² | Squared natural frequencies | finite and > 0 |
| `zeta` | vector; see call notes (double or single) | 1 | Damping ratio | finite and >= 0 |
| `n` | scalar whole number (double or single) | 1 | Matrix order | >= 1; sizes must fit available memory |

**Result:** n*n values of the damping matrix c. Units: N s/m. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.modal_damping_matrix([1000 0 0 1000], [1 0 0 1]/sqrt(1000), [4 9], [0.05 0.05], 2);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 200.000000 0.000000 0.000000 300.000000
```
**Method:** It forms C = (M Phi) diag(2 zeta sqrt(omega2)) (M Phi) transpose.

### `modal_damping_ratios`
**In plain words:** Finds the damping ratio of each mode from a damping matrix. Use it to check the damping in a model.  
**Call:** `ricemath.dynamics.modal_damping_ratios(c, phi, omega2, n)`. This is a buffer function. c and phi have n*n entries. omega2 has n entries. Each mode must be mass-normalized.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | vector; see call notes (double or single) | N s/m | Damping coefficient or flat damping matrix | finite; see call notes |
| `phi` | vector (double or single) | 1/sqrt(kg) | Mass-normalized mode shapes | finite; n or n*n entries as stated |
| `omega2` | n-vector (double or single) | rad²/s² | Squared natural frequencies | finite and > 0 |
| `n` | scalar whole number (double or single) | 1 | Matrix order | >= 1; sizes must fit available memory |

**Result:** n modal damping ratios zeta. Units: dimensionless. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.modal_damping_ratios([200 0 0 300], [1 0 0 1]/sqrt(1000), [4 9], 2);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.050000 0.050000
```
**Method:** It divides phi transpose C phi by twice the natural frequency for each mode.

### `newmark_bilinear`
**In plain words:** Calculates motion when a spring yields and then has a different stiffness. Use it for a spring with elastic unloading and a known yield force.  
**Call:** `ricemath.dynamics.newmark_bilinear(sys, yield_force, hardening, dt, p)`. This is a buffer function. The spring starts from rest. Supply -ag as p for a ground record. yield_force is force per unit mass, not force in N.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `yield_force` | scalar (double or single) | m/s² | Yield force per unit mass | finite and > 0 |
| `hardening` | scalar (double or single) | 1 | Post-yield to initial stiffness ratio | finite; 0 through 1 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `p` | h-vector (double or single) | m/s² | Force per unit mass at each sample | nonempty and finite |

**Result:** 4h values: interleaved u, v, a, restoring force. Units: m, m/s, m/s², m/s² per sample. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.newmark_bilinear(sys, 0.03, 0.05, 0.1, -ag);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 0.000000 -0.000000 0.000000 -0.001961 -0.039216 -0.784314 -0.007843 -0.006747 -0.056517 0.438293 -0.026990 -0.011705 -0.042634 -0.160632 -0.030841 -0.016266 -0.048592 0.041472 -0.031753
```
**Method:** It uses average-acceleration Newmark with an exact solution of each bilinear spring branch.

### `newmark_mdof`
**In plain words:** Calculates the motion of several connected masses under sampled forces. Use it when you have mass, damping and stiffness matrices.  
**Call:** `ricemath.dynamics.newmark_mdof(m, c, k, n, dt, p, u0, v0)`. This is a buffer function. m, c and k have n*n entries and must be symmetric. M and K+2C/dt+4M/dt² must be positive definite. p contains force in N in successive n-entry sample blocks. u0 and v0 have n entries. Each output sample contains n displacements, then n velocities, then n accelerations.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | vector; see call notes (double or single) | kg | Mass or flat mass matrix | finite; see call notes |
| `c` | vector; see call notes (double or single) | N s/m | Damping coefficient or flat damping matrix | finite; see call notes |
| `k` | vector; see call notes (double or single) | N/m | Stiffness or flat stiffness matrix | finite; see call notes |
| `n` | scalar whole number (double or single) | 1 | Matrix order | >= 1; sizes must fit available memory |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `p` | h*n-vector (double or single) | N | Sample force blocks | nonempty, finite; length a multiple of n |
| `u0` | n-vector (double or single) | m | Initial displacement | finite |
| `v0` | n-vector (double or single) | m/s | Initial velocity | finite |

**Result:** 3*h*n values. Each sample has n displacements, n velocities and n accelerations, in that order. Units: m, m/s, m/s². The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. `ricemath:dynamics:not_positive_definite` for a failed matrix factorization; correct the mass or effective stiffness matrix. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.newmark_mdof([1000 0 0 1000], [200 0 0 300], [4000 0 0 9000], 2, 0.1, [0 0 800 400 -400 0], [0 0], [0 0]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 0.000000 0.000000 0.000000 0.000000 0.000000 0.001961 0.000964 0.039216 0.019277 0.784314 0.385542 0.006747 0.003744 0.056517 0.036325 -0.438293 -0.044593
```
**Method:** It uses average-acceleration Newmark with Cholesky solves.

### `energy_history`
**In plain words:** Calculates kinetic, damping, strain and input energy during ground motion. Use it to check how energy changes with time.  
**Call:** `ricemath.dynamics.energy_history(sys, dt, ag)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |

**Result:** 4h values, in `[kinetic, damping, strain, input]` groups. These are energy of motion, energy lost in damping, stored spring energy and work from ground motion, all per unit mass. Units: J/kg, or m²/s², for all four energies. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.energy_history(sys, 0.1, ag);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 0.000000 0.000000 0.000000 0.000784 0.000016 0.000004 0.001584 0.001613 0.000064 0.000103 0.002032 0.000886 0.000114 0.000270 0.001317 0.001041 0.000152 0.000524 0.001738
```
**Method:** It uses the piecewise-exact response and trapezoidal integration of energy rates.

### `input_energy_spectrum`
**In plain words:** Finds the largest input energy for each natural period. It also gives the speed with the same kinetic energy.  
**Call:** `ricemath.dynamics.input_energy_spectrum(ag, dt, zeta, periods)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `periods` | q-vector (double or single) | s | Natural periods to evaluate | nonempty; finite and > 0 |

**Result:** 2q values, in `[maximum input energy, equivalent velocity]` groups. The velocity is sqrt(2 times the maximum input energy per unit mass). Units: J/kg and m/s per period. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.input_energy_spectrum(ag, 0.1, 0.05, [0.5 1]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.002663 0.072980 0.002238 0.066906
```
**Method:** It runs the energy history for each period and sets equivalent velocity to sqrt(2 times maximum input energy).

### `modal_time_history`
**In plain words:** Calculates movement at one coordinate by adding the response of each mode to ground motion. Use it with known modes and participation factors.  
**Call:** `ricemath.dynamics.modal_time_history(omega2, phi, gamma, zeta, ag, dt, dof)`. This is a buffer function. n is inferred from omega2. phi has n*n entries. gamma has n entries. zeta is a scalar. dof uses zero-based numbering in both MATLAB and Octave.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | n-vector (double or single) | rad²/s² | Squared natural frequencies | finite and > 0 |
| `phi` | vector (double or single) | 1/sqrt(kg) | Mass-normalized mode shapes | finite; n or n*n entries as stated |
| `gamma` | n-vector (double or single) | sqrt(kg) | Participation factors for mass-normalized modes | finite |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `dof` | scalar whole number (double or single) | 1 | Output coordinate, counted from zero | 0 through n-1 |

**Result:** h displacement values at zero-based dof. Units: m. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.modal_time_history([4 9], [1 0 0 1]/sqrt(1000), [1 1]*sqrt(1000), 0.05, ag, 0.1, 0);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.000000 -0.001324 -0.007167 -0.011623 -0.016192
```
**Method:** It adds signed piecewise-exact modal histories.

### `modal_force_frf`
**In plain words:** Calculates the steady motion of each coordinate under a harmonic force. It gives the real and imaginary parts of the response.  
**Call:** `ricemath.dynamics.modal_force_frf(omega2, phi, zeta, force, w)`. This is a buffer function. n is inferred from omega2. phi has n*n entries. force has n entries. Avoid w equal to a natural frequency when zeta is zero.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | n-vector (double or single) | rad²/s² | Squared natural frequencies | finite and > 0 |
| `phi` | vector (double or single) | 1/sqrt(kg) | Mass-normalized mode shapes | finite; n or n*n entries as stated |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `force` | n-vector (double or single) | N | Harmonic force amplitudes | finite |
| `w` | scalar (double or single) | rad/s | Harmonic excitation frequency | finite and >= 0 |

**Result:** 2n values: interleaved real, imaginary response at each DOF. Units: m. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. Undamped resonance also gives `invalid_input`; use positive damping or change the frequency. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.modal_force_frf([4 9], [1 0 0 1]/sqrt(1000), 0.05, [100 200], 1);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.033186 -0.002212 0.024965 -0.000936
```
**Method:** It sums modal transfer functions for a force proportional to exp(i w t).

### `modal_ground_frf`
**In plain words:** Calculates the steady movement relative to the ground under harmonic ground acceleration. The result is per unit ground acceleration.  
**Call:** `ricemath.dynamics.modal_ground_frf(omega2, phi, gamma, zeta, w)`. This is a buffer function. n is inferred from omega2. phi has n*n entries. gamma has n entries. Avoid undamped resonance.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `omega2` | n-vector (double or single) | rad²/s² | Squared natural frequencies | finite and > 0 |
| `phi` | vector (double or single) | 1/sqrt(kg) | Mass-normalized mode shapes | finite; n or n*n entries as stated |
| `gamma` | n-vector (double or single) | sqrt(kg) | Participation factors for mass-normalized modes | finite |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `w` | scalar (double or single) | rad/s | Harmonic excitation frequency | finite and >= 0 |

**Result:** 2n values: interleaved real, imaginary response at each DOF. Units: s², displacement per ground acceleration. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. Undamped resonance also gives `invalid_input`; use positive damping or change the frequency. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
y = ricemath.dynamics.modal_ground_frf([4 9], [1 0 0 1]/sqrt(1000), [1 1]*sqrt(1000), 0.05, 1);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 -0.331858 0.022124 -0.124824 0.004681
```
**Method:** It sums the negative modal participation factors times the modal transfer functions.

### `response_spectrum_total`
**In plain words:** Finds the largest relative speed and total acceleration for each period under a ground record. Total acceleration includes the ground acceleration.  
**Call:** `ricemath.dynamics.response_spectrum_total(ag, dt, zeta, periods)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `periods` | q-vector (double or single) | s | Natural periods to evaluate | nonempty; finite and > 0 |

**Result:** 2q values: relative velocity SV, absolute acceleration SA. Units: m/s and m/s² per period. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.response_spectrum_total(ag, 0.1, 0.05, [0.5 1]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.051906 0.690677 0.039724 0.308742
```
**Method:** It takes sampled maxima of relative velocity and absolute acceleration from the piecewise-exact response.

### `ductility_demand`
**In plain words:** Finds the largest movement divided by the movement at first yield. Use it to check how far a yielding spring moves beyond its elastic range.  
**Call:** `ricemath.dynamics.ductility_demand(sys, yield_force, hardening, dt, ag)`. This is a buffer function. Supply the ground acceleration record. The calculation starts from rest.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `yield_force` | scalar (double or single) | m/s² | Yield force per unit mass | finite and > 0 |
| `hardening` | scalar (double or single) | 1 | Post-yield to initial stiffness ratio | finite; 0 through 1 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |

**Result:** one ductility demand. Units: dimensionless. The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.ductility_demand(sys, 0.03, 0.05, 0.1, ag);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 2.168826
```
**Method:** It divides the sampled bilinear peak displacement by yield_force / omega squared.

### `yield_strength_for_ductility`
**In plain words:** Finds the yield force per unit mass for a target movement beyond first yield. Use it to estimate strength for a selected ductility.  
**Call:** `ricemath.dynamics.yield_strength_for_ductility(sys, mu, hardening, dt, ag)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct with scalar double or single fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `mu` | scalar (double or single) | 1 | Target peak to yield displacement ratio | finite and >= 1 |
| `hardening` | scalar (double or single) | 1 | Post-yield to initial stiffness ratio | finite; 0 through 1 |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |

**Result:** one yield strength. Units: m/s². The numeric result is a column vector.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. `ricemath:dynamics:not_converged` for a zero response or no target crossing; check the record and choose a reachable target. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.yield_strength_for_ductility(sys, 2, 0.05, 0.1, ag);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.032474
```
**Method:** It scans 199 strength levels and bisects the first target crossing.

### `constant_ductility_spectrum`
**In plain words:** Finds yield strength, yield movement and strength reduction for each period at a target ductility. Use it to compare yielding systems under one ground record.  
**Call:** `ricemath.dynamics.constant_ductility_spectrum(ag, dt, zeta, mu, hardening, periods)`. This is a buffer function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ag` | h-vector (double or single) | m/s² | Ground acceleration at each sample | nonempty and finite |
| `dt` | scalar (double or single) | s | Sample time step | finite and > 0 |
| `zeta` | scalar (double or single) | 1 | Damping ratio | finite and >= 0 |
| `mu` | scalar (double or single) | 1 | Target peak to yield displacement ratio | finite and >= 1 |
| `hardening` | scalar (double or single) | 1 | Post-yield to initial stiffness ratio | finite; 0 through 1 |
| `periods` | q-vector (double or single) | s | Natural periods to evaluate | nonempty; finite and > 0 |

**Result:** 3q values: interleaved yield strength fy, yield displacement fy/omega², reduction factor f0/fy. Units: m/s², m, dimensionless per period. The numeric result is a column vector. The three fields are yield force per unit mass, yield displacement and the elastic strength divided by the yield strength.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. `ricemath:dynamics:not_converged` for a zero response or no target crossing; check the record and choose a reachable target. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
ag = [0 0.8 -0.4 0.2 0];
y = ricemath.dynamics.constant_ductility_spectrum(ag, 0.1, 0.05, 2, 0.05, [0.5 1]);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.289746 0.001835 1.742700 0.174492 0.004420 1.698673
```
**Method:** It finds the yield strength for each period, then computes yield displacement and elastic strength divided by yield strength.

### `half_sine_pulse_response`
**In plain words:** Calculates movement under a pulse shaped as half a sine wave. Use it for a smooth shock of known duration.  
**Call:** `ricemath.dynamics.half_sine_pulse_response(sys, td, t)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | double or single | s | Pulse duration | finite and > 0 |
| `t` | double or single | s | Time since load or motion starts | finite and >= 0 |

**Result:** normalized displacement u, velocity v along the last dimension. Units: dimensionless u; 1/s for v, both per unit static deflection. The numeric result uses the input shape, with fields in the last dimension. Multiply u and v by the reference force divided by stiffness to obtain m and m/s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.half_sine_pulse_response(sys, 0.2, 0.7);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.222794 0.151703
```
**Method:** It uses the forced half-sine solution during the pulse and free vibration after the pulse.

### `triangular_pulse_response`
**In plain words:** Calculates movement under a pulse that rises to a peak and then falls to zero. The peak is at half the duration.  
**Call:** `ricemath.dynamics.triangular_pulse_response(sys, td, t)`. This is an elementwise function. Use the input limits below. All numeric inputs must be finite.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sys` | struct, scalar or array fields | rad/s; ratio | System from an sdof constructor | omega finite, normal and > 0; zeta finite and >= 0 |
| `td` | double or single | s | Pulse duration | finite and > 0 |
| `t` | double or single | s | Time since load or motion starts | finite and >= 0 |

**Result:** normalized displacement u, velocity v along the last dimension. Units: dimensionless u; 1/s for v, both per unit static deflection. The numeric result uses the input shape, with fields in the last dimension. Multiply u and v by the reference force divided by stiffness to obtain m and m/s.  
**Errors:** `ricemath:dynamics:invalid_argument` for wrong input count, class or shape; use the types and shapes above. `ricemath:dynamics:invalid_input` for a value outside these limits or an invalid system; correct the named field. See [Errors](#errors) for `try`/`catch`, the two-output form, and gateway faults.  
**Example:**
```matlab
sys = ricemath.dynamics.sdof_from_mass_stiffness(1000, 4000, 200);
y = ricemath.dynamics.triangular_pulse_response(sys, 0.2, 0.7);
fprintf(' %.6f', y); fprintf('\n');
```
```text
 0.175065 0.119185
```
**Method:** It combines three shifted ramp responses.

### `version`
**In plain words:** Gives the version of the loaded library. Use it when you report a result or ask for help.  
**Call:** `ricemath.dynamics.version()`. No inputs are needed.  
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| none | — | — | No inputs | — |

**Result:** Character row vector with the loaded library version. Units: no unit.  
**Errors:** No numeric input or core status errors. Use exactly zero inputs.  
**Example:**
```matlab
y = ricemath.dynamics.version();
fprintf('%s\n', y);
```
```text
0.1.2
```
**Method:** It returns the library version string.

## Numbers with an uncertainty
Plain calls do not change: same arguments, same results, same speed. A measured number is a scalar struct with the fields `value` and `std_dev`. Give one struct for each input, in the order of the plain function; plain numbers can be mixed in and are exact.
```matlab
plain = ricemath.dynamics.resonance_peak(0.05);
measured = ricemath.dynamics.resonance_peak(struct('value', 0.05, 'std_dev', 0.002));
```
The measured call returns, for each output, a struct with `value` (the same bits as the plain value), `std_dev` and `gradient`. The result also has `unavailable`, which maps an output name to the reason; that output is `NaN`.

The inputs count as independent. If they are not, use the gradient with your own correlation matrix: the variance is the sum over i and j of `g(i) * g(j) * u(i) * u(j) * r(i,j)`.

If the nominal value plus or minus 2 standard deviations leaves the range of an input, the call gives the full result and calls `warning` with the identifier `ricemath:dynamics:near_limit`; the message names the input. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. An array of structs is not in scope and gives an error. An `Uncertain` object of the RiceMath uncertain library is a handle in a plain double and cannot be recognized: do not pass it.

## Errors

With one output, a nonzero C status throws `ricemath:dynamics:<kind_name>`.
Catch it with `try`/`catch` as in Quick start. Read `caught.identifier` and `caught.message`.
With two outputs, use `[value, err] = ricemath.dynamics.sdof_new(-2, 0.05)`.
A C failure gives `value = []` and an error struct. Success gives `err = []`.
Wrong MATLAB types, shapes or argument counts still throw `ricemath:dynamics:invalid_argument`
in both forms. Both MATLAB and Octave use these identifiers.

| Error kind | Cause | Action |
| --- | --- | --- |
| `invalid_argument` | Wrong gateway input type, shape or count | Use full real double or single inputs with the documented shape |
| `invalid_input` | A core value is outside its limits | Read the field and reason; correct that input |
| `unstable` | Central difference step is too large | Use dt less than 2/omega |
| `not_positive_definite` | Matrix factorization has a nonpositive pivot | Correct the mass or effective stiffness model |
| `not_converged` | The mode solver or strength search did not settle | Check conditioning, record and target |
| `null_pointer` | Internal C pointer is null | Rebuild matching wrappers and gateway; report the call if it persists |
| `panic` | Internal Rust failure caught at the boundary | Report the inputs and loaded version |

The last two kinds are gateway faults, not normal numeric-input failures.
Fallible calls can pass these faults through using the same identifier prefix.
The error struct always has `status`, `kind_name` and `message`.
Optional fields are `field`, `reason`, `expected`, `found`, `index`, `expected_value`
and `found_value`. A field is present only when the library sets it.
The low eight bits of status give the error kind. Higher bits identify the C argument.
`field` keeps the core field name. Indices in error details count from zero.

## Number types

Use full real `double` or `single` values. Integer, logical, complex and sparse arrays are not accepted.
A single input selects the single-precision C call. Otherwise the call uses double precision.
This includes the numeric fields of a system struct. Use one numeric class throughout a call.
Counts such as `n`, `dof` and `cycles` are whole numbers stored as double or single.
A numeric result uses the selected class. Version text is a character vector.

## Accuracy

The MEX gateway calls the same C library in MATLAB and Octave.
For the same input bits and number class, results have the bits of the Rust core.
Single precision has less range and precision than double precision.
The printed examples round to six decimal places; they do not promise six correct decimals for every input.
Time-step methods still have discretization error. Reduce dt to check convergence.
Piecewise exact is exact for a load that varies linearly between samples, within rounding error.
Spectrum peaks are taken at sample times. A peak between samples can be larger.
Modal results assume the supplied modes and their normalization are correct.

## Release notes

The current source package is version 0.1.1.
It includes elementwise calls, history and matrix calls, and both error forms.
See [CHANGELOG.md](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md) for changes.

## Help

Use the [function guide](pages/functions.md) for the common mathematical terms.
Report a problem through the [issue tracker](https://github.com/ricemath/ricemath-dynamics/issues).
Include the call, numeric class, environment version and `ricemath.dynamics.version()`.
Include the error identifier and message when a call fails.

## Technical notes

One MEX gateway connects the package functions to the C library.
Work memory is allocated inside the gateway. The core does not read files or retain error state.
Rebuild the gateway when you change the C library. Use a MEX file built for your environment.
MATLAB cannot load an Octave MEX binary. The documented source calls are the same in both environments.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
