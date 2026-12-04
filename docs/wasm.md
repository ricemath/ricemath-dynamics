# WebAssembly

The workspace member `wasm/` builds a module with a plain C ABI and no import.
It has one numbered call export for f64 and one for f32, and it calls 38 functions of the core.

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate `wasm/` with the call exports for all functions | done |
| 2 | JavaScript wrapper and types in `wasm/js/` | done |
| 3 | Checks of the wrapper in the gate | open |

Build the module:

```sh
cargo build -p ricemath-dynamics-wasm --release --target wasm32-unknown-unknown
```

## JavaScript wrapper

`wasm/js/dynamics.js` is an ES module for Node 22 and browsers. It has no `require`, no import and no network.
`wasm/js/dynamics.d.ts` has the declarations, and `wasm/js/package.json` names the package `@ricemath/dynamics` (private).
The wrapper computes nothing: every number comes from the module.

Exports:

- `STATUS`: frozen object with the C kinds (`OK` 0 to `UNKNOWN_ERROR` 7) and `BAD_CALL: 100`.
- `DynamicsError`: extends `Error`; fields `status`, `code` (name of the status), `input` (the field of the detail record) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It gives a promise of exactly
  `version`, `exports`, `functionNames`, `f64` and `f32`.

A function number is the index of its name in `functionNames`; the wrapper has no table of numbers.
Each precision object has `call(name, args)` and one camelCase member for each function. An unknown name throws
`DynamicsError` with status 100 and makes no call. The views of the memory are made after each export call, because the memory can grow.
A list argument (array or typed array) is flattened in order into the argument list of the module.
A function with a fixed result gives a frozen object with the field names below; a function with one number gives a number;
the others give a `Float64Array`.

| Member | Function | Result |
| --- | --- | --- |
| `freeResponse` | `free_response` | `{u, v, a}` |
| `centralDifference` | `central_difference` | list |
| `rayleighCoefficients` | `rayleigh_coefficients` | `{a0, a1}` |
| `rayleighRatio` | `rayleigh_ratio` | number |
| `zetaFromDecay` | `zeta_from_decay` | number |
| `zetaFromHalfPower` | `zeta_from_half_power` | number |
| `rayleighDampingMatrix` | `rayleigh_damping_matrix` | list |
| `modalDampingMatrix` | `modal_damping_matrix` | list |
| `modalDampingRatios` | `modal_damping_ratios` | list |
| `harmonicResponse` | `harmonic_response` | `{rd, phase, rv, ra, tr}` |
| `resonancePeak` | `resonance_peak` | `{r, rd}` |
| `modesWorkLen` | `modes_work_len` | number |
| `modes` | `modes` | list |
| `newmark` | `newmark` | list |
| `newmarkBilinear` | `newmark_bilinear` | list |
| `newmarkMdofWorkLen` | `newmark_mdof_work_len` | number |
| `newmarkMdof` | `newmark_mdof` | list |
| `piecewiseExact` | `piecewise_exact` | list |
| `piecewisePeak` | `piecewise_peak` | number |
| `energyHistory` | `energy_history` | list |
| `inputEnergySpectrum` | `input_energy_spectrum` | list |
| `participation` | `participation` | `{gamma, mEff}` |
| `srss` | `srss` | number |
| `cqcCorrelation` | `cqc_correlation` | number |
| `cqc` | `cqc` | number |
| `modalTimeHistory` | `modal_time_history` | list |
| `modalForceFrf` | `modal_force_frf` | list |
| `modalGroundFrf` | `modal_ground_frf` | list |
| `stepResponse` | `step_response` | `{u, v}` |
| `rectangularPulseResponse` | `rectangular_pulse_response` | `{u, v}` |
| `rampStepResponse` | `ramp_step_response` | `{u, v}` |
| `halfSinePulseResponse` | `half_sine_pulse_response` | `{u, v}` |
| `triangularPulseResponse` | `triangular_pulse_response` | `{u, v}` |
| `responseSpectrum` | `response_spectrum` | list |
| `responseSpectrumTotal` | `response_spectrum_total` | list |
| `ductilityDemand` | `ductility_demand` | number |
| `yieldStrengthForDuctility` | `yield_strength_for_ductility` | number |
| `constantDuctilitySpectrum` | `constant_ductility_spectrum` | list |

Example:

```js
import { readFile } from 'node:fs/promises';
import { load, DynamicsError } from './wasm/js/dynamics.js';

const m = await load(await readFile('target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm'));
console.log(m.f64.resonancePeak(0.05));
try {
  m.f64.stepResponse(-1, 0.05, 1);
} catch (e) {
  if (e instanceof DynamicsError) console.log(e.status, e.code, e.input, e.reason);
}
```
