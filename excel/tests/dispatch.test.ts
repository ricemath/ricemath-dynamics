import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/dynamics.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { central, free, rayleighCoefficients, rayleighRatio } from "../src/functions.ts";

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/u);
});

await test("functions equal the wrapper f64 members bit for bit", async (): Promise<void> => {
  const path = process.env.RICEMATH_DYNAMICS_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_DYNAMICS_WASM is not set");
  const module = await load(await readFile(path));
  setEngine(module);
  const f = module.f64;

  const s = f.freeResponse(20, 0.05, 0.01, 0, 0.1);
  assert.deepEqual(free(20, 0.05, 0.01, 0, 0.1), [[s.u, s.v, s.a]]);

  const p = [
    [1, 2],
    [3, 4],
  ];
  const c = f.centralDifference(20, 0.05, 0.01, 0, 0, [1, 2, 3, 4]);
  assert.deepEqual(
    central(20, 0.05, 0.01, 0, 0, p),
    Array.from(c, (x) => [x]),
  );

  const r = f.rayleighCoefficients(10, 20, 0.05, 0.05);
  assert.deepEqual(rayleighCoefficients(10, 20, 0.05, 0.05), [[r.a0, r.a1]]);
  assert.equal(rayleighRatio(r.a0, r.a1, 15), f.rayleighRatio(r.a0, r.a1, 15));
});

await test("an invalid input throws #NUM! naming the input", async (): Promise<void> => {
  const path = process.env.RICEMATH_DYNAMICS_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_DYNAMICS_WASM is not set");
  setEngine(await load(await readFile(path)));
  assert.throws(
    () => call(() => free(-1, 0.05, 0, 0, 1)),
    (e: unknown): boolean =>
      e instanceof Error && e.message.startsWith("#NUM!") && e.message.includes("omega"),
  );
});
