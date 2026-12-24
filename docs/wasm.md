# WebAssembly

The workspace member `wasm/` builds a module with a plain C ABI and no import.
It has one numbered call export for f64 and one for f32, and it calls 38 functions of the core.

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate `wasm/` with the call exports for all functions | done |
| 2 | JavaScript wrapper and types in `wasm/js/` | done |
| 3 | Checks of the wrapper in the gate | done |
| 4 | Documentation and Node example checked by the gate | done |

## Install from npm

The package is on npm. Install it with:

```sh
npm install @ricemath/dynamics
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/dynamics.
The sections below tell how to build the module from source.

## Build

From the repository root, build with the installed Rust toolchain. Installing the
WebAssembly target is an owner step (the gate never installs it):

```sh
rustup target add wasm32-unknown-unknown
```

Build the module:

```sh
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-dynamics-wasm --release --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm`.

## Use from Node

Use Node 22 or later. From the repository root, run the complete example:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm
```

Read the bytes with `readFile` from `node:fs/promises`, pass them to `load` from
`wasm/js/dynamics.js`, and call a member of `f64` or `f32` on the returned object.
The `.mjs` extension selects ES modules in Node; no package installation is needed.

## JavaScript wrapper

`wasm/js/dynamics.js` is an ES module for Node 22 and browsers. It has no `require` and no static import.
`wasm/js/dynamics.d.ts` has the declarations, and `wasm/js/package.json` names the npm package `@ricemath/dynamics`
(`npm install @ricemath/dynamics`). The wrapper computes nothing: every number comes from the module.

`wasm/build-npm.sh` builds the module and copies it to `wasm/js/dynamics.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE`
and `NOTICE`; these copies are git-ignored. `wasm/tests/package.mjs` packs the package with `npm pack`, installs the
tarball in a temporary folder and checks `load()` against the fixture results. `.github/workflows/npm.yml` publishes
on a tag `npm-v*` with npm trusted publishing (OIDC), without a token secret.

Exports:

- `STATUS`: frozen object with the C kinds (`OK` 0 to `UNKNOWN_ERROR` 7) and `BAD_CALL: 100`.
- `DynamicsError`: extends `Error`; fields `status`, `code` (name of the status), `input` (the field of the detail record) and `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. With no argument, it loads the
  `dynamics.wasm` file next to `dynamics.js` (`readFile` in Node, `fetch` in a browser). It gives a promise of exactly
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

Focused checks (Node 22, from the repository root):

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, STATUS, DynamicsError } from './wasm/js/dynamics.js';
const bytes = await readFile('target/wasm32-unknown-unknown/release/ricemath_dynamics_wasm.wasm');
const m = await load(bytes);
assert.deepEqual(Object.keys(m), ['version', 'exports', 'functionNames', 'f64', 'f32']);
for (const f of [m.f64, m.f32]) {
  assert.deepEqual(f.freeResponse(2, 0.05, 1, 0, 0), {u: 1, v: 0, a: -4});
  assert.equal(f.srss([3, 4]), 5);
  assert(Object.isFrozen(f.stepResponse(2, 0.05, 0)));
  assert.throws(() => f.stepResponse(-1, 0.05, 1),
    e => e instanceof DynamicsError && e.status === STATUS.INVALID_INPUT &&
      e.fullCode === 257 && e.code === 'invalid_input' && e.input === 'omega' && !!e.reason);
  const before = m.exports.rm_dynamics_wasm_result_len();
  assert.throws(() => f.call('unknown', []),
    e => e instanceof DynamicsError && e.status === STATUS.BAD_CALL);
  assert.equal(m.exports.rm_dynamics_wasm_result_len(), before);
}
const types = await readFile('wasm/js/dynamics.d.ts', 'utf8');
const body = types.match(/export interface Functions \{([\s\S]*?)\n\}/)[1];
const members = [...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]);
assert.deepEqual(members.sort(), Object.keys(m.f64).sort());
for (const source of [await WebAssembly.compile(bytes),
  bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
  new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)]) {
  assert.equal((await load(source)).f64.srss([3, 4]), 5);
}
assert.deepEqual([...m.f64.call('srss', {0: 3, 1: 4, length: 2})], [5]);
const saved = m.f64.call('srss', [3, 4]);
m.exports.memory.grow(1);
assert.equal(m.f64.srss(new Float64Array(100000).fill(1)), Math.sqrt(100000));
assert.deepEqual([...saved], [5]);
assert.throws(() => m.f64.call('free_response', []),
  e => e instanceof DynamicsError && e.status === STATUS.BAD_CALL);
console.log(m.f64.freeResponse(2, 0.05, 1, 0, 0), m.f32.srss([3, 4]));
console.log('errors, declarations, load sources and memory growth: OK');
JS
```

Raw `call` accepts a function name and an array-like list of scalar or list arguments.
The named members use the argument order in the wrapper table; counts precede lists
where needed to separate two variable-length inputs. Returned arrays are copies, so
later calls and memory growth do not change earlier results.

## Numbers with an uncertainty
Plain calls do not change: same arguments, same results, same speed. A measured number is a record `{ value, stdDev }`. Give one record for each input, in the order of the plain function; plain numbers can be mixed in and are exact.
```js
const plain = m.f64.resonancePeak(0.05);
const measured = m.f64.resonancePeak({ value: 0.05, stdDev: 0.002 });
```
The measured call returns, for each output, `{ value, stdDev, gradient }`; `value` has the same bits as the plain value. The result also has `warnings` and `unavailable`.

The inputs count as independent. If they are not, use the gradient with your own correlation matrix: the variance is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`.

If the nominal value plus or minus 2 standard deviations leaves the range of an input, the call gives the full result, a `near_limit` entry in `warnings` that names the input, and a `console.warn` message. An output that the core cannot give is `null`, and `unavailable` maps its name to the reason. A `stdDev` that is negative, infinite or NaN throws an error that names `std_dev`. An `Uncertain` object of the RiceMath uncertain library throws an error, because its correlations would be lost. Arrays of samples are not in scope.

## Tests and proof of equal bits

The gate builds the module when Node and `wasm32-unknown-unknown` are installed;
otherwise it prints `SKIPPED:`. `check-types.mjs` compares runtime exports,
declarations and precision members and checks the private, dependency-free package.
`fixture_results` includes all 20 fixture tables and the four input records, checks
expected errors, and emits 7,486 `R` lines followed by `END 7486`. Four lines exercise
the two work-length helpers, which have no standalone fixture. Each `R` line holds
the precision, function number, source case, argument bits, result bits, full error
code and detail field (`-` when empty); numbers use 16 hex digits of f64 `to_bits`.
The f32 calls round inputs and widen results exactly as the module does.

The native check lists and enforces 156 skipped rows: 94 constructors/short buffers
in the main tables, 2 elastoplastic, 4 energy, 8 frequency response, 12 modal history,
and 36 MDOF rows with slice lengths or counts the protocol cannot express.
`replay.mjs` requires no imports, equal status, fields and every result bit (including
NaNs), complete counts and coverage of every function in both precisions. It also
compares three named members with `call`; at most 20 differences are printed.
Run the commands in the WebAssembly fixture replay step of `tools/gate.sh` for a focused check.

## Rules

- Use one module instance per thread (one `load` call per worker). Calls use
  instance-owned argument, result and error buffers; do not share an instance
  between calls in progress. Separate instances keep their state separate.
- The WebAssembly import list is empty: `WebAssembly.Module.imports(module)`
  returns `[]`. The wrapper instantiates it with `{}` and needs no WASI imports.
- JavaScript numbers and the ABI buffers are f64. The `f32` calls round inputs to
  f32 before computation and widen f32 results to JavaScript numbers. Counts must
  remain exact whole numbers after rounding. Returned lists are `Float64Array`
  copies in both precisions.
- The value limit is 16,777,216 scalar values per list; derived buffer sizes must
  also fit this limit. Oversized lists or invalid call shapes give `BAD_CALL`
  (status 100); allocation can still fail below the limit if memory is exhausted.
- Core validation failures throw `DynamicsError`. A panic traps and surfaces as
  `WebAssembly.RuntimeError`; it is not converted to `DynamicsError`.
- The package `@ricemath/dynamics` is on npm. To use the files of this checkout, build them
  as in the section Build.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) calls free vibration, harmonic
response, Rayleigh damping, a step response and f32 modal combination, then prints
one input error. Every result number comes from the module. The gate runs this
example and compares its output with the following block.

<!-- expected output of wasm/js/example.mjs -->
```text
free: {"u":-0.003332489860805094,"v":-0.16494745589282336,"a":1.6628908561076843}
harmonic: {"rd":10,"phase":1.5707963267948966,"rv":10,"ra":10,"tr":10.04987562112089}
rayleigh: {"a0":0.6666666666666666,"a1":0.0033333333333333335}
step: {"u":1.3332489860805095,"v":16.494745589282335}
srss_f32: 5
error: status=1 code=invalid_input input=omega reason=must be finite and greater than 0
```
