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
const BOUND: Readonly<Record<string, (a: readonly number[]) => Value>> = {
  free_response: (a) => x.free(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4)),
  central_difference: (a) => x.central(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), rng(a, 5)),
  rayleigh_coefficients: (a) => x.rayleighCoefficients(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  rayleigh_ratio: (a) => x.rayleighRatio(at(a, 0), at(a, 1), at(a, 2)),
  zeta_from_decay: (a) => x.zetaFromDecay(at(a, 0), at(a, 1), at(a, 2)),
  zeta_from_half_power: (a) => x.zetaFromHalfPower(at(a, 0), at(a, 1)),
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
  participation: (a) => {
    const n = at(a, 0),
      s = sq(n),
      v = vec(n);
    return x.participation(n, rng(a, 1, s), rng(a, 1 + s, v), rng(a, 1 + s + v, v));
  },
  srss: (a) => x.srss(rng(a, 0)),
  cqc_correlation: (a) => x.cqcCorrelation(at(a, 0), at(a, 1)),
  cqc: (a) => x.cqc(at(a, 0), rng(a, 2, vec(at(a, 1))), rng(a, 2 + vec(at(a, 1)))),
  modal_time_history: (a) => {
    const n = at(a, 2),
      v = vec(n),
      s = sq(n);
    return x.modalTimeHistory(
      at(a, 0),
      at(a, 1),
      n,
      at(a, 3),
      rng(a, 4, v),
      rng(a, 4 + v, s),
      rng(a, 4 + v + s, v),
      rng(a, 4 + 2 * v + s),
    );
  },
  modal_force_frf: (a) => modalFrf(a, x.modalForceFrf),
  modal_ground_frf: (a) => modalFrf(a, x.modalGroundFrf),
  step_response: (a) => x.stepResponse(at(a, 0), at(a, 1), at(a, 2)),
  rectangular_pulse_response: (a) =>
    x.rectangularPulseResponse(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  ramp_step_response: (a) => x.rampStepResponse(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  half_sine_pulse_response: (a) => x.halfSinePulseResponse(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  triangular_pulse_response: (a) =>
    x.triangularPulseResponse(at(a, 0), at(a, 1), at(a, 2), at(a, 3)),
  response_spectrum: (a) =>
    x.responseSpectrum(at(a, 0), at(a, 1), rng(a, 3, vec(at(a, 2))), rng(a, 3 + vec(at(a, 2)))),
  response_spectrum_total: (a) =>
    x.responseSpectrumTotal(
      at(a, 0),
      at(a, 1),
      rng(a, 3, vec(at(a, 2))),
      rng(a, 3 + vec(at(a, 2))),
    ),
  ductility_demand: (a) =>
    x.ductilityDemand(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), rng(a, 5)),
  yield_strength_for_ductility: (a) =>
    x.yieldStrengthForDuctility(at(a, 0), at(a, 1), at(a, 2), at(a, 3), at(a, 4), rng(a, 5)),
  constant_ductility_spectrum: (a) =>
    x.constantDuctilitySpectrum(
      at(a, 0),
      at(a, 1),
      at(a, 2),
      at(a, 3),
      rng(a, 5, vec(at(a, 4))),
      rng(a, 5 + vec(at(a, 4))),
    ),
};

function modalFrf(a: readonly number[], invoke: typeof x.modalForceFrf): number[][] {
  const n = at(a, 2),
    v = vec(n),
    s = sq(n);
  return invoke(at(a, 0), at(a, 1), n, rng(a, 3, v), rng(a, 3 + v, s), rng(a, 3 + v + s, v));
}

function requireBindings(names: readonly string[], bound: typeof BOUND): void {
  for (const name of names) assert.ok(bound[name], `missing custom function for ${name}`);
}

await test("missing wrapper binding fails and names the member", () => {
  assert.throws(() => {
    requireBindings(["srss"], {});
  }, /missing custom function for srss/u);
});

await test("every f64 wrapper member has exactly one custom function", async () => {
  const names = await engineLoaded();
  requireBindings(names, BOUND);
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/gu)].map((m) => m[1]);
  for (const name of names) {
    const id =
      ({ free_response: "FREE", central_difference: "CENTRAL" } as Record<string, string>)[name] ??
      name.toUpperCase();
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
  assert.deepEqual([...seen].sort(), Object.keys(BOUND).sort(), "every binding must replay");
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
