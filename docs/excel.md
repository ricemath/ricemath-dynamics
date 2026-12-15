# Excel add-in (Office.js)

The folder `excel/` holds an Office.js add-in with custom functions. Each function calls the WebAssembly module of
[docs/wasm.md](wasm.md); the add-in computes nothing itself. For the XLL add-in, see [excel-xll.md](excel-xll.md).

## Status

Nothing is published: the add-in is not in AppSource, and no npm package or release exists for it.
The functions, the generated `functions.json`, the manifest, the shared runtime page and the build are done.
The XLL chain follows in a separate row. The URLs in the manifest are placeholders.

## Functions

All functions are in the namespace `DYNAMICS`, so a cell formula is `=DYNAMICS.<ID>(...)`.
The numbers are double precision only; there is no single precision form. A range argument is read row by row.
Units must be consistent: the functions do not convert units. Matrix and vector results spill into the cells
below and to the right of the formula cell.

| Excel name | Arguments (unit, range) | Rust function |
| --- | --- | --- |
| `DYNAMICS.FREE` | omega (rad/s, above 0), zeta (0 or more), u0 (length), v0 (length/s), t (s, 0 or more) | `free_response` |
| `DYNAMICS.CENTRAL` | omega (rad/s, above 0), zeta (0 or more), dt (s, above 0), u0, v0, p (load per unit mass, length/s2, range) | `central_difference` |
| `DYNAMICS.RAYLEIGH_COEFFICIENTS` | omegaI, omegaJ (rad/s, above 0), zetaI, zetaJ (dimensionless) | `rayleigh_coefficients` |
| `DYNAMICS.RAYLEIGH_RATIO` | a0 (1/s), a1 (s), omega (rad/s, above 0) | `rayleigh_ratio` |
| `DYNAMICS.ZETA_FROM_DECAY` | uFirst (above 0), uLast (above 0, at most uFirst), cycles (whole, 1 to 16777216) | `zeta_from_decay` |
| `DYNAMICS.ZETA_FROM_HALF_POWER` | f1 (Hz, above 0), f2 (Hz, above f1) | `zeta_from_half_power` |
| `DYNAMICS.RAYLEIGH_DAMPING_MATRIX` | a0 (1/s), a1 (s), n (whole, 1 to 16777216), m (mass, n by n range), k (force/length, n by n range) | `rayleigh_damping_matrix` |
| `DYNAMICS.MODAL_DAMPING_MATRIX` | n, m (n by n range), phi (1/sqrt(mass), n by n range), omega2 (rad2/s2, n values above 0), zeta (n values, 0 or more) | `modal_damping_matrix` |
| `DYNAMICS.MODAL_DAMPING_RATIOS` | n, c (mass/s, n by n range), phi (n by n range), omega2 (rad2/s2, n values above 0) | `modal_damping_ratios` |
| `DYNAMICS.HARMONIC_RESPONSE` | zeta (0 or more), r (frequency ratio, 0 or more) | `harmonic_response` |
| `DYNAMICS.RESONANCE_PEAK` | zeta (above 0) | `resonance_peak` |
| `DYNAMICS.MODES_WORK_LEN` | n (whole, 1 to 16777216) | `modes_work_len` |
| `DYNAMICS.MODES` | n, k (force/length, n by n range), m (mass, n by n range) | `modes` |
| `DYNAMICS.NEWMARK` | omega (rad/s, above 0), zeta, gamma, beta (above 0), dt (s, above 0), u0, v0, p (range) | `newmark` |
| `DYNAMICS.NEWMARK_BILINEAR` | omega, zeta, yieldForce (above 0), hardening (0 to 1), dt (s, above 0), p (range) | `newmark_bilinear` |
| `DYNAMICS.NEWMARK_MDOF_WORK_LEN` | n (whole, 1 to 16777216) | `newmark_mdof_work_len` |
| `DYNAMICS.NEWMARK_MDOF` | n, dt (s, above 0), m, c, k (n by n ranges), u0, v0 (n values), p (force history, n values per step) | `newmark_mdof` |
| `DYNAMICS.PIECEWISE_EXACT` | omega (rad/s, above 0), zeta, dt (s, above 0), u0, v0, p (range) | `piecewise_exact` |
| `DYNAMICS.PIECEWISE_PEAK` | omega (rad/s, above 0), zeta, dt (s, above 0), p (range) | `piecewise_peak` |
| `DYNAMICS.ENERGY_HISTORY` | omega (rad/s, above 0), zeta, dt (s, above 0), ag (length/s2, range) | `energy_history` |
| `DYNAMICS.INPUT_ENERGY_SPECTRUM` | dt (s, above 0), zeta, periods (s, above 0, range), ag (length/s2, range) | `input_energy_spectrum` |
| `DYNAMICS.PARTICIPATION` | n (modes), m (n by n range), phi (n values), iota (n values) | `participation` |
| `DYNAMICS.SRSS` | r (modal responses, nonempty range) | `srss` |
| `DYNAMICS.CQC_CORRELATION` | beta (frequency ratio, above 0), zeta (above 0) | `cqc_correlation` |
| `DYNAMICS.CQC` | zeta (above 0), r (modal responses, range), omega (rad/s, above 0, same count as r) | `cqc` |
| `DYNAMICS.MODAL_TIME_HISTORY` | zeta, dt (s, above 0), n, dof (0 to n minus 1), omega2 (n values), phi (n by n), gamma (n values), ag (range) | `modal_time_history` |
| `DYNAMICS.MODAL_FORCE_FRF` | zeta, w (rad/s, 0 or more), n, omega2 (n values), phi (n by n), force (n values) | `modal_force_frf` |
| `DYNAMICS.MODAL_GROUND_FRF` | zeta, w (rad/s, 0 or more), n, omega2 (n values), phi (n by n), gamma (n values) | `modal_ground_frf` |
| `DYNAMICS.STEP_RESPONSE` | omega (rad/s, above 0), zeta, t (s, 0 or more) | `step_response` |
| `DYNAMICS.RECTANGULAR_PULSE_RESPONSE` | omega, zeta, td (s, above 0), t (s, 0 or more) | `rectangular_pulse_response` |
| `DYNAMICS.RAMP_STEP_RESPONSE` | omega, zeta, tr (s, above 0), t (s, 0 or more) | `ramp_step_response` |
| `DYNAMICS.HALF_SINE_PULSE_RESPONSE` | omega, zeta, td (s, above 0), t (s, 0 or more) | `half_sine_pulse_response` |
| `DYNAMICS.TRIANGULAR_PULSE_RESPONSE` | omega, zeta, td (s, above 0), t (s, 0 or more) | `triangular_pulse_response` |
| `DYNAMICS.RESPONSE_SPECTRUM` | dt (s, above 0), zeta, periods (s, above 0, range), ag (length/s2, range) | `response_spectrum` |
| `DYNAMICS.RESPONSE_SPECTRUM_TOTAL` | dt (s, above 0), zeta, periods (s, above 0, range), ag (length/s2, range) | `response_spectrum_total` |
| `DYNAMICS.DUCTILITY_DEMAND` | omega, zeta, yieldForce (above 0), hardening (0 to 1), dt (s, above 0), ag (range) | `ductility_demand` |
| `DYNAMICS.YIELD_STRENGTH_FOR_DUCTILITY` | omega, zeta, mu (at least 1), hardening (0 to 1), dt (s, above 0), ag (range) | `yield_strength_for_ductility` |
| `DYNAMICS.CONSTANT_DUCTILITY_SPECTRUM` | dt (s, above 0), zeta, mu (at least 1), hardening (0 to 1), periods (s, above 0, range), ag (range) | `constant_ductility_spectrum` |

The JSDoc comment of each function in `excel/src/functions.ts` is the source of the text in `excel/generated/functions.json`;
the hover text of an argument in Excel is that text. Arguments named `n` must be whole numbers.

## Errors

A failed call shows an Excel error in the cell, with a message that Excel shows on hover.

| Cause | Excel error | Hover message |
| --- | --- | --- |
| Invalid input (C status 1) | `#NUM!` | `invalid input <argument>: <reason>` |
| Not converged (C status 4) | `#NUM!` | `invalid input <argument>: <reason>` |
| Any other C status (unstable, not positive definite, and so on) | `#VALUE!` | the reason of the C detail record, which can be empty |

The example below has both kinds: `FREE` with a negative frequency gives `#NUM!` with its message, and `MODES` with a mass
matrix that is not positive definite gives `#VALUE!`.

## How it works

- One shared runtime page (`excel/src/functions.html`) loads `register.ts`. It fetches the wasm module once,
  gives it to `setEngine`, and associates every function id with its implementation.
- `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` by
  `node excel/tools/addin.mjs functions-json`. The gate checks that the file is current (`--check`).
- The Rust bits: every function is one call of the module `ricemath_dynamics_wasm.wasm`, which calls the Rust function
  of the last column of the table. The JavaScript wrapper `wasm/js/dynamics.js` turns a failed status into a
  `DynamicsError`, and `call` in `excel/src/engine.ts` turns that error into the Excel error above.

## Build and sideload

These steps are owner steps. The gate does not run them, and the URLs are placeholders.

1. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000` (Office needs a trusted certificate).
3. In Excel, use Insert > Add-ins > Upload My Add-in, and choose the manifest in `target/excel/dist`.
4. Validate the manifest online with `office-addin-manifest validate`. This is an owner check; the gate only runs
   `node excel/tools/addin.mjs check-manifest`.

## Lint and tests

The gate runs these steps, in this order:

1. `node excel/tools/addin.mjs functions-json --check`: `functions.json` matches the JSDoc.
2. `tsc` with `--strict --noEmit` on `excel/`.
3. `eslint` (typescript-eslint strict, `--max-warnings 0`) and `prettier --check` on `excel/`.
4. `node excel/tools/addin.mjs check-manifest`.
5. `node --experimental-strip-types --test excel/tests/*.test.ts` over the wasm module. No Excel is needed.
6. `node excel/tools/addin.mjs build target/excel/dist`.

On a host, install the tools with this prefix (the gate reads it from `RICEMATH_JS_TOOLS`):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

A lint exception must be on the line before the code and must give a reason after two hyphens:

```ts
// eslint-disable-next-line @typescript-eslint/no-explicit-any -- the reason
```

`docs.test.ts` keeps this document and the example equal: the output block, the `ts` block and the function ids.

## Example

`excel/examples/example.ts` loads the module from its first argument, calls `setEngine`, and prints formulas with the
text that a cell shows (12 significant digits). Run it from the repository root:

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
