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
