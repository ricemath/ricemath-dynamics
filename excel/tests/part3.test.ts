import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/dynamics.js";
import { setEngine } from "../src/engine.ts";
import * as x from "../src/functions.ts";
import { bitsOf } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_DYNAMICS_WASM;
assert.ok(path, "RICEMATH_DYNAMICS_WASM is not set");
const f = (await load(await readFile(path))).f64;
setEngine(await load(await readFile(path)));
const col = (a: ArrayLike<number>): number[][] => Array.from(a, (v) => [v]);

for (const z of [0.05, 0.1]) {
  await test(`part 3 functions match wrapper bits at damping ${String(z)}`, () => {
    const ag = [
      [0, 1],
      [-1, 0],
    ];
    const specs: [keyof typeof x & keyof typeof f, (number | number[][])[]][] = [
      [
        "participation",
        [
          2,
          [
            [2, 0],
            [0, 3],
          ],
          [[1, z]],
          [[1, 1]],
        ],
      ],
      [
        "srss",
        [
          [
            [3, z],
            [4, 0],
          ],
        ],
      ],
      ["cqcCorrelation", [0.8, z]],
      ["cqc", [z, [[3, 4]], [[2, 3]]]],
      [
        "modalTimeHistory",
        [
          z,
          0.1,
          2,
          1,
          [[4, 9]],
          [
            [1, 0],
            [0, 1],
          ],
          [[1, 2]],
          ag,
        ],
      ],
      [
        "modalForceFrf",
        [
          z,
          1,
          2,
          [[4, 9]],
          [
            [1, 0],
            [0, 1],
          ],
          [[2, 3]],
        ],
      ],
      [
        "modalGroundFrf",
        [
          z,
          1,
          2,
          [[4, 9]],
          [
            [1, 0],
            [0, 1],
          ],
          [[1, 2]],
        ],
      ],
      ["responseSpectrum", [0.1, z, [[1, 2]], ag]],
      ["responseSpectrumTotal", [0.1, z, [[1, 2]], ag]],
      ["ductilityDemand", [2, z, 1, 0, 0.1, ag]],
      ["yieldStrengthForDuctility", [2, z, 1, 0, 0.1, ag]],
      ["constantDuctilitySpectrum", [0.1, z, 1, 0, [[1, 2]], ag]],
      ["stepResponse", [2, z, z === 0.05 ? 0 : 1]],
      ["rectangularPulseResponse", [2, z, 0.5, z === 0.05 ? 0.2 : 1]],
      ["rampStepResponse", [2, z, 0.5, z === 0.05 ? 0.2 : 1]],
      ["halfSinePulseResponse", [2, z, 0.5, z === 0.05 ? 0.2 : 1]],
      ["triangularPulseResponse", [2, z, 0.5, z === 0.05 ? 0.2 : 1]],
    ];
    for (const [name, args] of specs) {
      const native = args.map((a) => (typeof a === "number" ? a : a.flat()));
      if (name === "cqc") native.splice(1, 0, 2);
      if (name === "responseSpectrum" || name === "responseSpectrumTotal") native.splice(2, 0, 2);
      if (name === "constantDuctilitySpectrum") native.splice(4, 0, 2);
      const r: unknown = Reflect.apply(f[name], f, native);
      const expected =
        typeof r === "number"
          ? r
          : r instanceof Float64Array
            ? col(r)
            : [Object.values(r as Record<string, number>)];
      const actual: unknown = Reflect.apply(x[name], x, args);
      assert.deepEqual(actual, expected, name);
      const bits = (v: unknown): string =>
        JSON.stringify(v, (_key, n: unknown): unknown => (typeof n === "number" ? bitsOf(n) : n));
      assert.equal(bits(actual), bits(expected), name);
    }
  });
}

await test("modal, pulse, and spectrum invalid inputs become Excel errors", () => {
  for (const invoke of [
    () => x.srss([]),
    () => x.stepResponse(-1, 0, 1),
    () => x.responseSpectrum(0, 0, [[1]], [[1]]),
  ]) {
    assert.throws(invoke, /^Error: #NUM!/u);
  }
  for (const n of [NaN, Infinity, -1, 0.5, 16777217, 2 ** 53]) {
    assert.throws(() => x.participation(n, [], [], []), /^Error: #NUM!/u);
    assert.throws(
      () => x.modalTimeHistory(0, 1, 1, n, [[4]], [[1]], [[1]], [[0]]),
      /^Error: #NUM!/u,
    );
    assert.throws(() => x.modalForceFrf(0, 1, n, [], [], []), /^Error: #NUM!/u);
    assert.throws(() => x.modalGroundFrf(0, 1, n, [], [], []), /^Error: #NUM!/u);
  }
});
