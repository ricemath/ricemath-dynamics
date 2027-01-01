# @ricemath/dynamics, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.
Example: a tank on a tower has a natural period of 0.5 seconds and 5 percent damping. You give it a record of an earthquake. The library gives you the largest sideways movement of the tank.
The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.

This package is the JavaScript and TypeScript form of the library. The JavaScript code computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/dynamics
```

- Use Node 22 or later, or a browser with WebAssembly.
- The package is an ES module only. It has no `require` entry.
- It has type declarations for TypeScript.

```js
import { load, DynamicsError } from '@ricemath/dynamics';
```

## Quick start

### Node: get a result

```js
import { load } from '@ricemath/dynamics';

const m = await load(); // loads the packaged dynamics.wasm
console.log(JSON.stringify(m.f64.freeResponse(20, 0.05, 0.01, 0, 0.1)));
// > {"u":-0.003332489860805094,"v":-0.16494745589282336,"a":1.6628908561076843}
```

### Node: show an error

```js
import { load, DynamicsError } from '@ricemath/dynamics';

const m = await load();
try {
  m.f64.stepResponse(-1, 0.05, 1);
} catch (e) {
  if (e instanceof DynamicsError) console.log(e.code, e.input);
}
// > invalid_input omega
```

### Browser

Call `load()` with no argument. It looks for the file `dynamics.wasm` next to `dynamics.js`. In a browser it reads the file with `fetch`.

A bundler can move the `.wasm` file. In that case, give the bytes to `load`:

```js
const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

You can also give a compiled `WebAssembly.Module`:

```js
const module = await WebAssembly.compileStreaming(fetch(wasmUrl));
const m = await load(module);
```

`wasmUrl` is the address of `dynamics.wasm` after bundling.

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Each of `f64` and `f32` has the functions below. `call(name, args)` calls a function by its snake_case name.
A list argument is a JavaScript array or a typed array. It is flattened in order.

- [`freeResponse`](#freeresponse)
- [`stepResponse`](#stepresponse)
- [`rectangularPulseResponse`](#rectangularpulseresponse)
- [`rampStepResponse`](#rampstepresponse)
- [`harmonicResponse`](#harmonicresponse)
- [`resonancePeak`](#resonancepeak)
- [`piecewiseExact`](#piecewiseexact)
- [`piecewisePeak`](#piecewisepeak)
- [`newmark`](#newmark)
- [`centralDifference`](#centraldifference)
- [`responseSpectrum`](#responsespectrum)
- [`rayleighCoefficients`](#rayleighcoefficients)
- [`rayleighRatio`](#rayleighratio)
- [`zetaFromDecay`](#zetafromdecay)
- [`zetaFromHalfPower`](#zetafromhalfpower)
- [`modesWorkLen`](#modesworklen)
- [`modes`](#modes)
- [`participation`](#participation)
- [`srss`](#srss)
- [`cqcCorrelation`](#cqccorrelation)
- [`cqc`](#cqc)

These functions are also in the package. Their plain-words text is not written yet:

| Function | Use |
| --- | --- |
| `newmarkBilinear` | Newmark integration with a bilinear spring. |
| `newmarkMdofWorkLen`, `newmarkMdof` | Newmark integration with many degrees of freedom. |
| `rayleighDampingMatrix`, `modalDampingMatrix`, `modalDampingRatios` | Damping matrices and ratios. |
| `halfSinePulseResponse`, `triangularPulseResponse` | Response to a half-sine or a triangular pulse `{u, v}`. |
| `energyHistory`, `inputEnergySpectrum` | Energy history and input energy spectrum. |
| `modalTimeHistory`, `modalForceFrf`, `modalGroundFrf` | Modal time history and frequency response. |
| `responseSpectrumTotal` | Response spectrum of the total acceleration. |
| `ductilityDemand`, `yieldStrengthForDuctility`, `constantDuctilitySpectrum` | Ductility. |

The declarations of all of them are in `dynamics.d.ts` in the package.

### `freeResponse`

- **In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.
- **Call:** `m.f64.freeResponse(omega, zeta, u0, v0, t)`. For single precision, call `m.f32.freeResponse` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `u0` | number | length | start displacement, in length units. It must be finite. |
| `v0` | number | length/time | start speed, in length per time. It must be finite. |
| `t` | number | time | time after the start, in time units. It must be finite and 0 or more. |

- **Result:** `{u, v, a}`: displacement, speed and acceleration. Each is a number.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.freeResponse(20, 0.05, 0.01, 0, 0.1)));
```

```text
{"u":-0.003332489860805094,"v":-0.16494745589282336,"a":1.6628908561076843}
```

- **Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `stepResponse`

- **In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.
- **Call:** `m.f64.stepResponse(omega, zeta, t)`. For single precision, call `m.f32.stepResponse` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `t` | number | time | time after the load starts, in time units. It must be finite and 0 or more. |

- **Result:** `{u, v}`: displacement and speed per unit of static deflection.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.stepResponse(20, 0.05, 0.1)));
```

```text
{"u":1.3332489860805095,"v":16.494745589282335}
```

- **Method:** It adds 1 to the free response that starts at minus 1.

### `rectangularPulseResponse`

- **In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.
- **Call:** `m.f64.rectangularPulseResponse(omega, zeta, td, t)`. For single precision, call `m.f32.rectangularPulseResponse` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `td` | number | time | how long the load acts, in time units. It must be finite and greater than 0. |
| `t` | number | time | time after the load starts, in time units. It must be finite and 0 or more. |

- **Result:** `{u, v}`: displacement and speed per unit of static deflection.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.rectangularPulseResponse(20, 0.05, 0.2, 0.5)));
```

```text
{"u":1.2283172891031329,"v":-2.227705101714453}
```

- **Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `rampStepResponse`

- **In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.
- **Call:** `m.f64.rampStepResponse(omega, zeta, tr, t)`. For single precision, call `m.f32.rampStepResponse` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `tr` | number | time | the rise time, in time units. It must be finite and greater than 0. |
| `t` | number | time | time after the load starts, in time units. It must be finite and 0 or more. |

- **Result:** `{u, v}`: displacement and speed per unit of static deflection.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.rampStepResponse(20, 0.05, 0.2, 0.5)));
```

```text
{"u":0.9971383815438523,"v":6.1415864455156655}
```

- **Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `harmonicResponse`

- **In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.
- **Call:** `m.f64.harmonicResponse(zeta, r)`. For single precision, call `m.f32.harmonicResponse` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `r` | list | none | the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more. |

- **Result:** `{rd, phase, rv, ra, tr}`: the factors for displacement, speed and acceleration, the phase lag in radians and the transmissibility.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.harmonicResponse(0.05, 1)));
```

```text
{"rd":10,"phase":1.5707963267948966,"rv":10,"ra":10,"tr":10.04987562112089}
```

- **Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `resonancePeak`

- **In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.
- **Call:** `m.f64.resonancePeak(zeta)`. For single precision, call `m.f32.resonancePeak` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `zeta` | number | none | damping ratio, no unit. It must be finite and greater than 0. |

- **Result:** `{r, rd}`: the frequency ratio of the peak and the largest displacement factor.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.resonancePeak(0.05)));
```

```text
{"r":0.9974968671630001,"rd":10.012523486435176}
```

- **Method:** It uses the closed-form place of the maximum of the displacement factor.

### `piecewiseExact`

- **In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.
- **Call:** `m.f64.piecewiseExact(omega, zeta, dt, u0, v0, p)`. For single precision, call `m.f32.piecewiseExact` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `dt` | number | time | time step, in time units. It must be finite and greater than 0. |
| `u0` | number | length | start displacement, in length units. It must be finite. |
| `v0` | number | length/time | start speed, in length per time. It must be finite. |
| `p` | list | length/time² | the load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite. |

- **Result:** `Float64Array` with 3 values `[u, v, a]` for each sample, in time order.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(Array.from(m.f64.piecewiseExact(20, 0.05, 0.1, 0, 0, [0, 1, 2, 1, 0]))));
```

```text
[0,0,0,0.0013024222774097901,0.033331224652012735,0.4123686397320585,0.005575989016250997,0.039228417335354634,-0.3088524411711082,0.005123286876473225,-0.05914016105892829,-0.9310344284714336,-0.0021153847461333098,-0.052015766023734804,0.9501854305007935]
```

- **Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `piecewisePeak`

- **In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.
- **Call:** `m.f64.piecewisePeak(omega, zeta, dt, p)`. For single precision, call `m.f32.piecewisePeak` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `dt` | number | time | time step, in time units. It must be finite and greater than 0. |
| `p` | list | length/time² | the load per unit mass, in length per time squared. It must not be empty. Every value must be finite. |

- **Result:** A number: the largest absolute displacement at the sample times.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.piecewisePeak(20, 0.05, 0.1, [0, 1, 2, 1, 0])));
```

```text
0.005575989016250997
```

- **Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `newmark`

- **In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.
- **Call:** `m.f64.newmark(omega, zeta, gamma, beta, dt, u0, v0, p)`. For single precision, call `m.f32.newmark` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `gamma` | number | none | see the plain words above. |
| `beta` | number | none | Newmark beta number. It must be finite. |
| `dt` | number | time | time step, in time units. It must be finite and greater than 0. |
| `u0` | number | length | start displacement, in length units. It must be finite. |
| `v0` | number | length/time | start speed, in length per time. It must be finite. |
| `p` | list | length/time² | the load per unit mass, in length per time squared. It must not be empty. Every value must be finite. |

- **Result:** `Float64Array` with 3 values `[u, v, a]` for each sample, in time order.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(Array.from(m.f64.newmark(20, 0.05, 0.5, 0.25, 0.1, 0, 0, [0, 1, 2, 1, 0]))));
```

```text
[0,0,0,0.0011904761904761906,0.023809523809523808,0.47619047619047616,0.004761904761904762,0.04761904761904762,1.1102230246251565e-16,0.006065759637188208,-0.02154195011337872,-1.3832199546485269,0.0004535147392290215,-0.09070294784580499,1.5543122344752192e-15]
```

- **Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `centralDifference`

- **In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.
- **Call:** `m.f64.centralDifference(omega, zeta, dt, u0, v0, p)`. For single precision, call `m.f32.centralDifference` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omega` | number | rad/time | natural frequency, in radians per unit time. It must be finite, normal and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `dt` | number | time | time step, in time units. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2. |
| `u0` | number | length | start displacement, in length units. It must be finite. |
| `v0` | number | length/time | start speed, in length per time. It must be finite. |
| `p` | list | length/time² | the load per unit mass, in length per time squared. It must not be empty. Every value must be finite. |

- **Result:** `Float64Array` with 3 values `[u, v, a]` for each sample, in time order.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable"). Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(Array.from(m.f64.centralDifference(20, 0.05, 0.05, 0, 0, [0, 1, 2, 1, 0]))));
```

```text
[0,0,0,0,0.02380952380952381,0.9523809523809523,0.002380952380952381,0.07029478458049886,0.9070294784580496,0.007029478458049887,0.045405463772810704,-1.9026023107655758,0.006921498758233452,-0.06797579197967926,-2.632647919334022]
```

- **Method:** It uses the explicit central difference formulas.

### `responseSpectrum`

- **In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.
- **Call:** `m.f64.responseSpectrum(dt, zeta, count, periods, ag)`. For single precision, call `m.f32.responseSpectrum` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `dt` | number | time | time step of the record, in time units. It must be finite and greater than 0. |
| `zeta` | number | none | damping ratio, no unit. It must be finite and 0 or more. |
| `count` | number | count | number of values in `periods` (or `r`). It must match the list. |
| `periods` | list | time | the natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0. |
| `ag` | list | length/time² | the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite. |

- **Result:** `Float64Array` with 3 values `[SD, PSV, PSA]` for each period.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(Array.from(m.f64.responseSpectrum(0.02, 0.05, 2, [0.1, 0.5], [0, 0.1, 0.3, -0.2, 0.1, 0]))));
```

```text
[0.00007725582252375938,0.004854126489753587,0.3049937623961096,0.0003303194303443905,0.00415091638283161,0.05216195365587722]
```

- **Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `rayleighCoefficients`

- **In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.
- **Call:** `m.f64.rayleighCoefficients(omegaI, omegaJ, zetaI, zetaJ)`. For single precision, call `m.f32.rayleighCoefficients` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `omegaI` | number | rad/time | see the plain words above. |
| `omegaJ` | number | rad/time | second frequency, in radians per unit time. It must be finite and greater than 0. |
| `zetaI` | number | none | see the plain words above. |
| `zetaJ` | number | none | damping ratio at `omega_j`, no unit. It must be finite and 0 or more. |

- **Result:** `{a0, a1}`: the part of the mass (1/time) and the part of the stiffness (time).
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.rayleighCoefficients(20, 60, 0.05, 0.05)));
```

```text
{"a0":1.5,"a1":0.00125}
```

- **Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `rayleighRatio`

- **In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.
- **Call:** `m.f64.rayleighRatio(a0, a1, omega)`. For single precision, call `m.f32.rayleighRatio` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a0` | number | 1/time | the part of the mass, in 1/time. It must be finite. |
| `a1` | number | time | the part of the stiffness, in time. It must be finite. |
| `omega` | number | rad/time | the frequency, in radians per unit time. It must be finite and greater than 0. |

- **Result:** A number: the damping ratio, no unit.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.rayleighRatio(1.5, 0.00125, 20)));
```

```text
0.05
```

- **Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `zetaFromDecay`

- **In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.
- **Call:** `m.f64.zetaFromDecay(uFirst, uLast, cycles)`. For single precision, call `m.f32.zetaFromDecay` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `uFirst` | number | any | a peak at the start, in any unit. It must be finite and greater than 0. |
| `uLast` | number | same as u_first | a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`. |
| `cycles` | number | count | the number of full cycles between the two peaks, as a whole number of 1 or more. |

- **Result:** A number: the damping ratio, no unit.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.zetaFromDecay(1, 0.5, 3)));
```

```text
0.0367477628134938
```

- **Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `zetaFromHalfPower`

- **In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.
- **Call:** `m.f64.zetaFromHalfPower(f1, f2)`. For single precision, call `m.f32.zetaFromHalfPower` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `f1` | number | Hz or rad/time | the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0. |
| `f2` | number | same as f1 | the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`. |

- **Result:** A number: the damping ratio, no unit.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.zetaFromHalfPower(9.5, 10.5)));
```

```text
0.04969039798151648
```

- **Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `modesWorkLen`

- **In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.
- **Call:** `m.f64.modesWorkLen(n)`. For single precision, call `m.f32.modesWorkLen` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `n` | number | count | the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`. |

- **Result:** A number: the needed length of the work list.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when it never fails. For a very large `n` the answer is not valid, and `modes` rejects it. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.modesWorkLen(2)));
```

```text
12
```

- **Method:** It multiplies 3 by `n` by `n`.

### `modes`

- **In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.
- **Call:** `m.f64.modes(n, k, m)`. For single precision, call `m.f32.modes` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `n` | number | count | the number of masses. It must be 1 or more. |
| `k` | list | force/length | the stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite. |
| `m` | list | mass | the mass matrix, `n` by `n`, row by row, in mass units. It must be symmetric, finite and positive definite (a real physical mass matrix is). |

- **Result:** `Float64Array`: the `n` values of `omega2` (smallest first), then the `n` times `n` values of `phi`.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(Array.from(m.f64.modes(2, [2, -1, -1, 2], [1, 0, 0, 1]))));
```

```text
[0.9999999999999998,2.9999999999999996,0.7071067811865475,0.7071067811865475,0.7071067811865475,-0.7071067811865475]
```

- **Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `participation`

- **In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.
- **Call:** `m.f64.participation(n, m, phi, iota)`. For single precision, call `m.f32.participation` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `n` | number | count | the number of masses. It must be 1 or more. |
| `m` | list | mass | the mass matrix, `n` by `n`, in mass units. All entries must be finite. |
| `phi` | list | none | one mode shape of `n` finite values. |
| `iota` | list | none | the influence vector of `n` finite values (1 for each mass that moves with the ground). |

- **Result:** `{gamma, mEff}`: the participation factor and the effective modal mass.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.participation(2, [1, 0, 0, 1], [1, 0], [1, 1])));
```

```text
{"gamma":1,"mEff":1}
```

- **Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

### `srss`

- **In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.
- **Call:** `m.f64.srss(r)`. For single precision, call `m.f32.srss` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `r` | list | none | the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative. |

- **Result:** A number: the combined value.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `r` is empty or has a value that is not finite. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.srss([3, 4])));
```

```text
5
```

- **Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `cqcCorrelation`

- **In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.
- **Call:** `m.f64.cqcCorrelation(beta, zeta)`. For single precision, call `m.f32.cqcCorrelation` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `beta` | number | none | the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0. |
| `zeta` | number | none | the damping ratio of both modes, no unit. It must be finite and greater than 0. |

- **Result:** A number: the correlation, between 0 and 1.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `beta` or `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.cqcCorrelation(1, 0.05)));
```

```text
1
```

- **Method:** It uses the closed-form CQC formula for equal damping.

### `cqc`

- **In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.
- **Call:** `m.f64.cqc(zeta, count, r, omega)`. For single precision, call `m.f32.cqc` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `zeta` | number | none | one damping ratio for all modes, no unit. It must be finite and greater than 0. |
| `count` | number | count | number of values in `periods` (or `r`). It must match the list. |
| `r` | number or list | none | the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. |
| `omega` | number or list | rad/time | the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared. |

- **Result:** A number: the combined value.
- **Errors:** `DynamicsError` with code `invalid_input` when an input is wrong. The field `input` names it. It fails when `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**

```js
console.log(JSON.stringify(m.f64.cqc(0.05, 2, [3, 4], [10, 10.5])));
```

```text
6.661745171358532
```

- **Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

## Numbers with an uncertainty
Plain calls do not change: same arguments, same results, same speed. A measured number is a record `{ value, stdDev }`. Give one record for each input, in the order of the plain function; plain numbers can be mixed in and are exact.
```js
const plain = m.f64.resonancePeak(0.05);
const measured = m.f64.resonancePeak({ value: 0.05, stdDev: 0.002 });
```
The measured call returns, for each output, `{ value, stdDev, gradient }`; `value` has the same bits as the plain value. The result also has `warnings` and `unavailable`.

The inputs count as independent. If they are not, use the gradient with your own correlation matrix: the variance is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`.

If the nominal value plus or minus 2 standard deviations leaves the range of an input, the call gives the full result, a `near_limit` entry in `warnings` that names the input, and a `console.warn` message. An output that the core cannot give is `null`, and `unavailable` maps its name to the reason. A `stdDev` that is negative, infinite or NaN throws an error that names `std_dev`. An `Uncertain` object of the RiceMath uncertain library throws an error, because its correlations would be lost. Arrays of samples are not in scope.

The [guide page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, corners, unavailable outputs and correlated inputs.

## Errors

A failed check throws `DynamicsError`. It extends `Error`.

- `status`: the status number.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the input that failed.
- `reason`: a short text.
- `fullCode`: the full code from the library.

`STATUS` holds the status numbers: `OK` 0, `INVALID_INPUT` 1, `UNSTABLE` 2, `NOT_POSITIVE_DEFINITE` 3, `NOT_CONVERGED` 4, `NULL_POINTER` 5, `PANIC` 6, `UNKNOWN_ERROR` 7 and `BAD_CALL` 100.

- `invalid_input`: an input is not finite, is out of its range or has the wrong size. Correct the input that `input` names.
- `unstable`: the time step of `centralDifference` is too large. Use a step smaller than 2 divided by `omega`.
- `not_positive_definite`: the mass matrix is not positive definite. Correct the mass matrix.
- `not_converged`: an iteration did not end.
- `BAD_CALL`: an unknown function name, a list that is too long or a wrong call shape.

A panic in the module traps. It gives `WebAssembly.RuntimeError`, not `DynamicsError`.

## Number types

JavaScript numbers are f64. `f64` calls compute in f64.
`f32` calls round the inputs to f32, compute in f32 and widen the results to JavaScript numbers.
A count must stay a whole number after rounding.
A list result is a `Float64Array` copy. A list argument is flattened in order.
One list can hold at most 16,777,216 values.
Use one instance for each thread. Do not share an instance between calls in progress.

A name ending in `F32`, such as `m.f64.cqcCorrelationF32`, rounds each numeric
input with `Math.fround`, computes in single precision, and returns single precision
values as JavaScript numbers. A finite input or a result outside that range is an error.
Lists keep their existing layout; the wrapper owns their memory.

A name ending in `Ratio` takes integers as `bigint`, or fractions as
`{ num: bigint, den: bigint }`. You can mix these in a call or a list.
Both parts must fit a signed 64-bit integer. A zero denominator is an error.
An integer that binary64 cannot hold exactly, including `2n ** 53n + 1n`, is an
error. Fractions are rounded once to binary64, with ties rounded to even.
The optional `I64` ending accepts bigint inputs only and shares the integer checks.
These batch forms return a `Float64Array` of numbers; no exact-result form is
marked in the shared number list for this package.

```js
console.log(m.f64.cqcCorrelation(1, 0.05)); // 1
console.log(m.f64.cqcCorrelationF32(1, 0.05)); // 1
console.log(JSON.stringify([...m.f64.cqcCorrelationBatchRatio([1n], [{ num: 1n, den: 20n }])])); // [1]
console.log(JSON.stringify([...m.f64.cqcCorrelationBatchI64([1n], [1n])])); // [1]
```

Only `rayleighRatioBatchRatio` and `cqcCorrelationBatchRatio` have ratio and
integer forms: those are the only enabled entries in the shared number list.
The other functions have no ratio form because the list marks that form `-`.
`modesWorkLen` and `newmarkMdofWorkLen` count memory and have no real-number
forms. The system helpers (`sdofFromPeriod`, `sdofFromMassStiffness`, `sdofPeriod`,
`sdofDampedOmega`) and `rayleighRatio` have no named forms in that list; their
existing `f32` calls remain available. Array inputs of the listed forms are
supported without adding memory allocation inside the calculation library.

## Accuracy

The library is checked with reference values that were computed in high precision with mpmath, and with scipy and numpy.
The check covers 1935 rows in f64 and 1935 rows in f32.
Each result must stay inside a bound. The bound is a small multiple of the machine epsilon of the number type, times a scale of the result.
The report gives the largest error that was measured for each function. The bound itself is larger.
These measurements do not guarantee the accuracy for every input.
The [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json) lists the largest error of each function that has reference values.
The results are the same bits as the native Rust build.

## Release notes

- **JavaScript 0.1.1 (2026-12-11):** First release of the package `@ricemath/dynamics` on npm. It runs on WebAssembly with f64 and f32 numbers.
- Later changes: none that a JavaScript user can see.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

## Technical notes

The package has the files `dynamics.js`, `dynamics.d.ts` and `dynamics.wasm`. The `.wasm` file is built from the Rust crate `ricemath-dynamics` through a C layer. The build and the checks are in [docs/wasm.md](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/wasm.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
