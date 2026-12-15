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

for (const z of [0, 0.1]) {
  await test(`part 3 functions match wrapper bits at damping ${String(z)}`, () => {
    const ag = [[0, 1], [-1, 0]];
    const pairs: [unknown, unknown][] = [
      [x.participation(2, [[2, 0], [0, 3]], [[1, 0]], [[1, 1]]), [[...Object.values(f.participation(2, [2, 0, 0, 3], [1, 0], [1, 1]))]]],
      [x.srss([[3, z], [4, 0]]), f.srss([3, z, 4, 0])],
      [x.cqcCorrelation(0.8, z), f.cqcCorrelation(0.8, z)],
      [x.cqc(z, [[3, 4]], [[2, 3]]), f.cqc(z, 2, [3, 4], [2, 3])],
      [x.modalTimeHistory(z, 0.1, 2, 1, [[4, 9]], [[1, 0], [0, 1]], [[1, 2]], ag), col(f.modalTimeHistory(z, 0.1, 2, 1, [4, 9], [1, 0, 0, 1], [1, 2], ag.flat()))],
      [x.modalForceFrf(z, 1, 2, [[4, 9]], [[1, 0], [0, 1]], [[2, 3]]), col(f.modalForceFrf(z, 1, 2, [4, 9], [1, 0, 0, 1], [2, 3]))],
      [x.modalGroundFrf(z, 1, 2, [[4, 9]], [[1, 0], [0, 1]], [[1, 2]]), col(f.modalGroundFrf(z, 1, 2, [4, 9], [1, 0, 0, 1], [1, 2]))],
      [x.responseSpectrum(0.1, z, [[1, 2]], ag), col(f.responseSpectrum(0.1, z, 2, [1, 2], ag.flat()))],
      [x.responseSpectrumTotal(0.1, z, [[1, 2]], ag), col(f.responseSpectrumTotal(0.1, z, 2, [1, 2], ag.flat()))],
      [x.ductilityDemand(2, z, 1, 0, 0.1, ag), f.ductilityDemand(2, z, 1, 0, 0.1, ag.flat())],
      [x.yieldStrengthForDuctility(2, z, 1, 0, 0.1, ag), f.yieldStrengthForDuctility(2, z, 1, 0, 0.1, ag.flat())],
      [x.constantDuctilitySpectrum(0.1, z, 1, 0, [[1, 2]], ag), col(f.constantDuctilitySpectrum(0.1, z, 1, 0, 2, [1, 2], ag.flat()))],
    ];
    for (const pulse of ["stepResponse", "rectangularPulseResponse", "rampStepResponse", "halfSinePulseResponse", "triangularPulseResponse"] as const) {
      const a: [number, number, number, number] = [2, z, 0.5, z === 0 ? 0.2 : 1];
      const r = pulse === "stepResponse" ? f[pulse](2, z, a[3]) : f[pulse](...a);
      pairs.push([pulse === "stepResponse" ? x[pulse](2, z, a[3]) : x[pulse](...a), [[r.u, r.v]]]);
    }
    for (const [actual, expected] of pairs) {
      assert.deepEqual(actual, expected);
      const numbers = (v: unknown): string => JSON.stringify(v, (_key, n: unknown): unknown => typeof n === "number" ? bitsOf(n) : n);
      assert.equal(numbers(actual), numbers(expected));
    }
  });
}

await test("modal, pulse, and spectrum invalid inputs become Excel errors", () => {
  for (const invoke of [() => x.srss([]), () => x.stepResponse(-1, 0, 1), () => x.responseSpectrum(0, 0, [[1]], [[1]])]) {
    assert.throws(invoke, /^Error: #NUM!/u);
  }
  for (const n of [NaN, Infinity, -1, 0.5, 16777217, 2 ** 53]) {
    assert.throws(() => x.participation(n, [], [], []), /^Error: #NUM!/u);
    assert.throws(() => x.modalTimeHistory(0, 1, 1, n, [[4]], [[1]], [[1]], [[0]]), /^Error: #NUM!/u);
    assert.throws(() => x.modalForceFrf(0, 1, n, [], [], []), /^Error: #NUM!/u);
    assert.throws(() => x.modalGroundFrf(0, 1, n, [], [], []), /^Error: #NUM!/u);
  }
});
