/* The _U functions against tests/data/uncertain_reference.tsv and the plain functions. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/dynamics.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as u from "../src/uncertain.ts";

const path =
  process.env.RICEMATH_DYNAMICS_WASM ??
  new URL("../../target/wasm/ricemath_dynamics_wasm.wasm", import.meta.url).pathname;
assert.ok(path, "RICEMATH_DYNAMICS_WASM is not set");
setEngine(await load(await readFile(path)));
const table = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);

type Call = (...a: number[]) => u.Cell[][];
// Reference name to the _U function; cycles is an exact input that sits after the measured ones.
const CALLS: Record<string, [Call, number[]]> = {
  rayleigh_coefficients: [u.rayleighCoefficientsU, []],
  rayleigh_ratio: [u.rayleighRatioU, []],
  zeta_from_decay_3: [u.zetaFromDecayU, [3]],
  zeta_from_half_power: [u.zetaFromHalfPowerU, []],
  harmonic_response: [u.harmonicResponseU, []],
  resonance_peak: [u.resonancePeakU, []],
  cqc_correlation: [u.cqcCorrelationU, []],
  sdof_from_period: [u.sdofFromPeriodU, []],
  sdof_from_mass_stiffness: [u.sdofFromMassStiffnessU, []],
  sdof_period: [u.sdofPeriodU, []],
  sdof_damped_omega: [u.sdofDampedOmegaU, []],
};
const close = (a: number, b: number, tol: number): boolean =>
  Math.abs(a - b) <= tol * Math.max(1, Math.abs(a), Math.abs(b));

await test("Given the reference table, when the _U functions run, then value and std_dev agree", () => {
  let rows = 0;
  for (const line of table.split("\n").filter((l) => l !== "" && !l.startsWith("#"))) {
    const f = line.split("\t");
    const entry = CALLS[f[0] ?? ""];
    if (entry === undefined) continue; // sdof_new has no function: omega and zeta are the system
    const [fn, exact] = entry;
    const x = (f[2] ?? "").split(",").map(Number);
    const grad = (f[4] ?? "").split(",").map(Number);
    const dev = x.map((v) => 1e-7 * (Math.abs(v) + 1));
    const args = exact.length === 0 ? [...x, ...dev] : [...x, ...exact, ...dev];
    if (f[0] === "sdof_damped_omega" && x[1] === 1) {
      // At critical damping the kink has no slope: a standard deviation gives an error.
      assert.throws(() => fn(...args), /slope/u);
      rows++;
      continue;
    }
    const cells = fn(...args)[Number(f[1])];
    assert.ok(cells !== undefined, line);
    const want = Math.sqrt(grad.reduce((s, g, i) => s + (g * (dev[i] ?? 0)) ** 2, 0));
    assert.ok(close(cells[0] as number, Number(f[3]), 1e-9), `${line}: value ${String(cells[0])}`);
    assert.ok(
      close(cells[1] as number, want, 1e-8),
      `${line}: std_dev ${String(cells[1])} ${String(want)}`,
    );
    rows++;
  }
  assert.ok(rows > 30);
});

await test("the value of a _U result has the bits of the plain result; exact inputs give 0", () => {
  const exact = u.harmonicResponseU(0.05, 0.5, 0, 0);
  const p = plain.harmonicResponse(0.05, 0.5)[0];
  assert.ok(p !== undefined);
  exact.forEach((r, i) => {
    assert.equal(r[0], p[i]);
    assert.equal(r[1], 0);
    assert.equal(r[2], "");
  });
  const empty = u.rayleighRatioU(0.5, 0.002, 10, null as never, "" as never, undefined as never);
  const first = empty[0];
  assert.ok(first !== undefined);
  assert.equal(first[0], plain.rayleighRatio(0.5, 0.002, 10));
  assert.equal(first[1], 0);
});

await test("a result has one row for each output and a near_limit note names the input", () => {
  assert.equal(u.freeU(6, 0.05, 1, 0, 1, 0, 0, 0, 0, 0).length, 3);
  const near = u.cqcCorrelationU(1, 0.01, 0, 0.006);
  assert.match(String(near[0]?.[2]), /^near_limit: zeta /);
  assert.ok(Number.isFinite(near[0]?.[0]));
});

await test("a bad std_dev is refused with a text that names std_dev", () => {
  for (const bad of [-1, Number.POSITIVE_INFINITY, Number.NaN]) {
    assert.throws(() => u.zetaFromHalfPowerU(9, 11, bad, 0), /std_dev/);
  }
  assert.throws(() => u.zetaFromDecayU(1, 0.5, 2.5, 0, 0), /cycles/);
});

await test("a value outside its range is an error, as in the plain call", () => {
  assert.throws(() => plain.zetaFromHalfPower(11, 9));
  assert.throws(() => u.zetaFromHalfPowerU(11, 9, 0.1, 0.1), /#NUM!/);
});
