import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/dynamics.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as x from "../src/functions.ts";
import { bitsOf, hexList, readResults, readTsv } from "./lib/fixtures.ts";

type Value = number | number[][];

const NUM = "#NUM!";
const VALUE = "#VALUE!";

/** The value at flat argument `i`; a missing value is NaN. */
const at = (a: readonly number[], i: number): number => a[i] ?? Number.NaN;
/** A range (one column) of `len` values from flat argument `from`; no length: to the end. */
const rng = (a: readonly number[], from: number, len?: number): number[][] =>
  a.slice(from, len === undefined ? undefined : from + len).map((v) => [v]);
/** Length of a square block of dimension `n`; a bad dimension gives 0. */
const sq = (n: number): number => (Number.isInteger(n) && n > 0 ? n * n : 0);
const vec = (n: number): number => (Number.isInteger(n) && n > 0 ? n : 0);

/** Each bound custom function over the flat call arguments of the results file. */
const BOUND: Record<string, (a: readonly number[]) => Value> = {
  free_response: (a) => x.free(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4)),
  central_difference: (a) => x.central(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), rng(a, 5)),
  rayleigh_coefficients: (a) => x.rayleighCoefficients(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  rayleigh_ratio: (a) => x.rayleighRatio(at(a, 0), at(a, 1), at(a, 2)),
  zeta_from_decay: (a) => x.zetaFromDecay(at(a, 0), at(a, 1), at(a, 2)),
  zeta_from_half_power: (a) => x.zetaFromHalfPower(at(a, 0), at(a, 1)),
  sdof_from_period: (a) => x.sdofFromPeriod(at(a, 0), at(a, 1)),
  sdof_from_mass_stiffness: (a) => x.sdofFromMassStiffness(at(a, 0), at(a, 1), at(a, 2)),
  sdof_period: (a) => x.sdofPeriod(at(a, 0), at(a, 1)),
  sdof_damped_omega: (a) => x.sdofDampedOmega(at(a, 0), at(a, 1)),
  rayleigh_damping_matrix: (a) => {
    const n = at(a, 2);
    return x.rayleighDampingMatrix(
      at(a, 0),
      at(a, 1),
      n,
      rng(a, 3, sq(n)),
      rng(a, 3 + sq(n), sq(n)),
    );
  },
  modal_damping_matrix: (a) => {
    const n = at(a, 0);
    const [s, v] = [sq(n), vec(n)];
    return x.modalDampingMatrix(
      n,
      rng(a, 1, s),
      rng(a, 1 + s, s),
      rng(a, 1 + 2 * s, v),
      rng(a, 1 + 2 * s + v, v),
    );
  },
  modal_damping_ratios: (a) => {
    const n = at(a, 0);
    const [s, v] = [sq(n), vec(n)];
    return x.modalDampingRatios(n, rng(a, 1, s), rng(a, 1 + s, s), rng(a, 1 + 2 * s, v));
  },
  harmonic_response: (a) => x.harmonicResponse(at(a, 0), at(a, 1)),
  resonance_peak: (a) => x.resonancePeak(at(a, 0)),
  modes_work_len: (a) => x.modesWorkLen(at(a, 0)),
  modes: (a) => {
    const s = sq(at(a, 0));
    return x.modes(at(a, 0), rng(a, 1, s), rng(a, 1 + s, s));
  },
  newmark: (a) =>
    x.newmark(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), at(a, 5), at(a, 6), rng(a, 7)),
  newmark_bilinear: (a) =>
    x.newmarkBilinear(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), rng(a, 5)),
  newmark_mdof_work_len: (a) => x.newmarkMdofWorkLen(at(a, 0)),
  newmark_mdof: (a) => {
    const n = at(a, 0);
    const [s, v] = [sq(n), vec(n)];
    return x.newmarkMdof(
      n,
      at(a, 1),
      rng(a, 2, s),
      rng(a, 2 + s, s),
      rng(a, 2 + 2 * s, s),
      rng(a, 2 + 3 * s, v),
      rng(a, 2 + 3 * s + v, v),
      rng(a, 2 + 3 * s + 2 * v),
    );
  },
  piecewise_exact: (a) =>
    x.piecewiseExact(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), rng(a, 5)),
  piecewise_peak: (a) => x.piecewisePeak(at(a, 0), at(a, 1), at(a, 2), rng(a, 3)),
  energy_history: (a) => x.energyHistory(at(a, 0), at(a, 1), at(a, 2), rng(a, 3)),
  input_energy_spectrum: (a) => {
    const c = at(a, 2);
    return x.inputEnergySpectrum(at(a, 0), at(a, 1), rng(a, 3, vec(c)), rng(a, 3 + vec(c)));
  },
};
// Shapes: scalar prefix, then 0 = n values, -1 = n*n, -2 = the remaining values.
const EXTRA: Record<string, number[]> = {
  participation: [1, -1, 0, 0],
  srss: [0, -2],
  cqc_correlation: [2],
  cqc: [1, 0, 0],
  modal_time_history: [4, 0, -1, 0, -2],
  modal_force_frf: [3, 0, -1, 0],
  modal_ground_frf: [3, 0, -1, 0],
  step_response: [3],
  rectangular_pulse_response: [4],
  ramp_step_response: [4],
  half_sine_pulse_response: [4],
  triangular_pulse_response: [4],
  response_spectrum: [2, 0, -2],
  response_spectrum_total: [2, 0, -2],
  ductility_demand: [5, -2],
  yield_strength_for_ductility: [5, -2],
  constant_ductility_spectrum: [4, 0, -2],
};
for (const [name, shape] of Object.entries(EXTRA)) {
  const member = name.replace(/_([a-z])/gu, (_m, c: string): string => c.toUpperCase());
  BOUND[name] = (a): Value => {
    const prefix = shape[0] ?? 0;
    const counted = name === "cqc" || name.includes("spectrum");
    const n = counted ? at(a, prefix) : at(a, name === "participation" ? 0 : 2);
    let offset = prefix + (counted ? 1 : 0);
    const args: (number | number[][])[] = a.slice(0, prefix);
    for (const size of shape.slice(1)) {
      const len = size === -2 ? a.length - offset : size === -1 ? sq(n) : vec(n);
      args.push(rng(a, offset, len));
      offset += len;
    }
    return Reflect.apply(x[member as keyof typeof x], x, args) as Value;
  };
}
function requireBindings(names: readonly string[], bound: typeof BOUND): void {
  for (const name of names) assert.ok(bound[name], `missing custom function for ${name}`);
}
await test("missing wrapper binding fails and names the member", () => {
  assert.throws(() => {
    requireBindings(["srss"], {});
  }, /srss/u);
});
await test("every f64 wrapper member has exactly one custom function", async () => {
  const names = await engineLoaded();
  requireBindings(names, BOUND);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/gu)].map((m) => m[1]);
  for (const name of names) {
    const aliases: Record<string, string> = {
      free_response: "FREE",
      central_difference: "CENTRAL",
    };
    const id = aliases[name] ?? name.toUpperCase();
    assert.equal(ids.filter((v) => v === id).length, 1, name);
  }
  assert.equal(ids.length, names.length);
});

/** The Excel error that a C status gives (the mapping of `call`). */
function excelError(status: number): string {
  const code = status & 255;
  return code === 1 || code === 4 ? NUM : VALUE;
}

function flatten(v: Value): number[] {
  return typeof v === "number" ? [v] : v.flat();
}

async function engineLoaded(): Promise<readonly string[]> {
  const path = process.env.RICEMATH_DYNAMICS_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_DYNAMICS_WASM is not set");
  const module = await load(await readFile(path));
  setEngine(module);
  const members = module.functionNames.map((name) =>
    name.replace(/_([a-z])/gu, (_m, c: string): string => c.toUpperCase()),
  );
  // Named forms have no cell binding: cells carry binary64 numbers, and scalar
  // worksheet functions already apply to ranges. Derive the exact list from the index.
  const index = await readFile(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8");
  const excluded = new Set<string>();
  for (const line of index.trim().split("\n").slice(1)) {
    const [, raw, f64, f32, , ratio, integer] = line.split("\t");
    if (raw === undefined || f64 === "-") continue;
    const name = raw.replace(/_([a-z])/gu, (_m, c: string): string => c.toUpperCase());
    if (raw.endsWith("_batch")) excluded.add(name);
    if (f32 !== "-") excluded.add(name + "F32");
    if (ratio !== "-") excluded.add(name + "Ratio");
    if (integer !== "-") excluded.add(name + "I64");
  }
  for (const name of excluded) {
    assert.equal(typeof (module.f64 as unknown as Record<string, unknown>)[name], "function", name);
  }
  assert.deepEqual(
    Object.keys(module.f64)
      .filter((name) => name !== "call" && !excluded.has(name))
      .sort(),
    members.sort(),
  );
  return module.functionNames;
}

const FIXTURES = new URL("../../tests/", import.meta.url).pathname;

await test("the fixture files have their row counts", async (): Promise<void> => {
  const counts: Record<string, number> = {
    "fixtures/cases.tsv": 1935,
    "fixtures/cases_f32.tsv": 1935,
    "fixtures/records.tsv": 4,
    "data/damping_matrix.tsv": 13,
  };
  for (const [file, n] of Object.entries(counts)) {
    assert.equal((await readTsv(`${FIXTURES}${file}`)).length, n, file);
  }
});

await test("every result line of a bound function replays with equal bits", async (): Promise<void> => {
  const path = process.env.RICEMATH_DYNAMICS_RESULTS;
  assert.ok(path !== undefined && path !== "", "RICEMATH_DYNAMICS_RESULTS is not set");
  const names = await engineLoaded();
  const tables = new Map<string, Awaited<ReturnType<typeof readTsv>>>();
  let replayed = 0;
  const seen = new Set<string>();
  requireBindings(names, BOUND);
  for (const line of await readResults(path)) {
    const name = names[line.fn] ?? `#${String(line.fn)}`;
    const bound = BOUND[name];
    if (bound === undefined) {
      assert.fail(`missing custom function for ${name}`);
    }
    const [file = "", row = ""] = line.label.split(":");
    if (!tables.has(file) && file !== "work_len") {
      tables.set(file, await readTsv(`${FIXTURES}${file}`));
    }
    if (file !== "work_len") {
      assert.equal(tables.get(file)?.[Number(row) - 1]?.function, name, line.label);
    }
    if (line.status === 0) {
      assert.deepEqual(flatten(bound(line.args)).map(bitsOf), line.out.map(bitsOf), line.label);
    } else {
      assert.throws(
        () => bound(line.args),
        (e: unknown): boolean =>
          e instanceof Error && e.message.startsWith(excelError(line.status)),
        line.label,
      );
    }
    seen.add(name);
    replayed += 1;
  }
  console.log(`replayed ${String(replayed)} f64 lines`);
  // The four SDOF functions have no fixture row (the fixture rows of sdof use a constructor): they are
  // checked against tests/data/uncertain_reference.tsv and by the test below.
  const noRow = new Set([
    "sdof_from_period",
    "sdof_from_mass_stiffness",
    "sdof_period",
    "sdof_damped_omega",
  ]);
  assert.deepEqual(
    [...seen].sort(),
    Object.keys(BOUND)
      .filter((name) => !noRow.has(name))
      .sort(),
    "every binding must replay",
  );
  assert.equal(replayed, 3743, "bound f64 result line count");
});

await test("integer arguments reject invalid values through the Excel error factory", async () => {
  await engineLoaded();
  const marker = new Error("mapped integer error");
  setErrorFactory((code) => {
    assert.equal(code, NUM);
    return marker;
  });
  try {
    for (const n of [-1, 0.5, NaN, Infinity, 16777217, 2 ** 53]) {
      const invocations: (() => Value)[] = [
        (): Value => x.participation(n, [], [], []),
        (): Value => x.modalTimeHistory(0, 1, 1, n, [[4]], [[1]], [[1]], [[0]]),
        (): Value => x.modalForceFrf(0, 1, n, [], [], []),
        (): Value => x.modalGroundFrf(0, 1, n, [], [], []),
        (): Value => x.zetaFromDecay(2, 1, n),
        (): Value => x.modesWorkLen(n),
        (): Value => x.newmarkMdofWorkLen(n),
        (): Value => x.rayleighDampingMatrix(0, 0, n, [], []),
        (): Value => x.modalDampingMatrix(n, [], [], [], []),
        (): Value => x.modalDampingRatios(n, [], [], []),
        (): Value => x.modes(n, [], []),
        (): Value => x.newmarkMdof(n, 0.1, [], [], [], [], [], []),
      ];
      for (const invoke of invocations) {
        assert.throws(invoke, (e: unknown) => e === marker);
      }
    }
  } finally {
    setErrorFactory((code, message) => new Error(`${code} ${message}`));
  }
});

await test("absent result fields and signed zero decode without losing bits", () => {
  assert.deepEqual(hexList("-"), []);
  assert.deepEqual(hexList(""), []);
  assert.deepEqual(hexList("0000000000000000,8000000000000000").map(bitsOf), [
    "0000000000000000",
    "8000000000000000",
  ]);
});

await test("matrix lists spill as columns with row-major range inputs", async () => {
  await engineLoaded();
  const m = [
    [2, 0],
    [0, 2],
  ];
  const phi = [
    [1, 0],
    [0, 1],
  ];
  const omega2 = [[4, 9]];
  const zeta = [[0.05, 0.1]];
  const c = x.rayleighDampingMatrix(0.1, 0.2, 2, m, m);
  assert.deepEqual(
    c.map((row) => row.length),
    [1, 1, 1, 1],
  );
  const modal = x.modalDampingMatrix(2, m, phi, omega2, zeta);
  assert.deepEqual(
    modal.map((row) => row.length),
    [1, 1, 1, 1],
  );
});

await test("Given the SDOF functions, when they run, then they match the formulas and refuse bad input", async () => {
  await engineLoaded();
  assert.ok(Math.abs(x.sdofPeriod(2, 0.05) - Math.PI) < 1e-12);
  assert.equal(x.sdofDampedOmega(2, 1), 0);
  assert.ok(Math.abs((x.sdofFromPeriod(1, 0.05)[0]?.[0] ?? 0) - 2 * Math.PI) < 1e-12);
  assert.ok(Math.abs((x.sdofFromMassStiffness(1.5, 6, 0.3)[0]?.[0] ?? 0) - 2) < 1e-12);
  assert.throws(() => x.sdofPeriod(-1, 0.05));
  assert.throws(() => x.sdofDampedOmega(2, -0.1));
  assert.throws(() => x.sdofFromPeriod(0, 0.05));
  assert.throws(() => x.sdofFromMassStiffness(1, 0, 0));
});
