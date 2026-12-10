# @ricemath/dynamics

This package calculates the structural dynamics of single-degree-of-freedom and multi-degree-of-freedom systems.
It has free vibration, damping, harmonic and pulse response, Newmark integration, modes, response spectra and modal combination.
The JavaScript code computes nothing. Every number comes from the packaged .wasm file.

## Install

```sh
npm install @ricemath/dynamics
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load, DynamicsError } from '@ricemath/dynamics';

const m = await load(); // loads the packaged dynamics.wasm
console.log(JSON.stringify(m.f64.freeResponse(20, 0.05, 0.01, 0, 0.1)));
// > {"u":-0.003332489860805094,"v":-0.16494745589282336,"a":1.6628908561076843}
console.log(JSON.stringify(m.f64.stepResponse(20, 0.05, 0.1)));
// > {"u":1.3332489860805095,"v":16.494745589282335}
try {
  m.f64.stepResponse(-1, 0.05, 1);
} catch (e) {
  if (e instanceof DynamicsError) console.log(e.code, e.input);
}
// > invalid_input omega
```

## Example (browser)

Call `load()` with no argument. It looks for the file `dynamics.wasm` next to `dynamics.js`.
In a browser it reads the file with `fetch`. In Node it reads the file with `readFile`.

A bundler can move the .wasm file. In that case, give the bytes to `load`:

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

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has the members below. `call(name, args)` calls a function by its snake_case name.

| Member | Use |
| --- | --- |
| `freeResponse` | Free vibration state `{u, v, a}` at a time. |
| `centralDifference` | Central difference time history. |
| `rayleighCoefficients`, `rayleighRatio`, `rayleighDampingMatrix` | Rayleigh damping. |
| `zetaFromDecay`, `zetaFromHalfPower` | Damping ratio from a decay or a half-power band. |
| `modalDampingMatrix`, `modalDampingRatios` | Modal damping. |
| `harmonicResponse`, `resonancePeak` | Harmonic response and resonance peak. |
| `modesWorkLen`, `modes` | Modes of a system with mass and stiffness matrices. |
| `newmark`, `newmarkBilinear` | Newmark integration, linear and bilinear. |
| `newmarkMdofWorkLen`, `newmarkMdof` | Newmark integration with many degrees of freedom. |
| `piecewiseExact`, `piecewisePeak` | Exact response to a piecewise load. |
| `energyHistory`, `inputEnergySpectrum` | Energy history and input energy spectrum. |
| `participation` | Modal participation `{gamma, mEff}`. |
| `srss`, `cqcCorrelation`, `cqc` | Modal combination. |
| `modalTimeHistory`, `modalForceFrf`, `modalGroundFrf` | Modal time history and frequency response. |
| `stepResponse`, `rectangularPulseResponse`, `rampStepResponse`, `halfSinePulseResponse`, `triangularPulseResponse` | Response to a pulse `{u, v}`. |
| `responseSpectrum`, `responseSpectrumTotal` | Response spectra of a ground motion. |
| `ductilityDemand`, `yieldStrengthForDuctility`, `constantDuctilitySpectrum` | Ductility. |

## Errors

A failed check throws `DynamicsError`. It extends `Error`.
Its fields are `status`, `code`, `input`, `reason` and `fullCode`.
`STATUS` holds the status numbers: `OK` 0, `INVALID_INPUT` 1, `UNSTABLE` 2, `NOT_POSITIVE_DEFINITE` 3,
`NOT_CONVERGED` 4, `NULL_POINTER` 5, `PANIC` 6, `UNKNOWN_ERROR` 7 and `BAD_CALL` 100.
`BAD_CALL` means an unknown function name, a list that is too long or a wrong call shape.
A panic in the module traps. It gives `WebAssembly.RuntimeError`, not `DynamicsError`.

## Numbers and accuracy

JavaScript numbers are f64. `f64` calls compute in f64.
`f32` calls round the inputs to f32, compute in f32 and widen the results to JavaScript numbers.
A count must stay a whole number after rounding.
A list result is a `Float64Array` copy. A list argument is flattened in order.
One list can hold at most 16,777,216 values.
Use one instance for each thread. Do not share an instance between calls in progress.
The results are the same bits as the native Rust build. The tests of the repository check this on fixture data.
These are fixture measurements. They are not accuracy guarantees for every input.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-dynamics/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
