// Given the shared number index, every enabled form is callable and keeps the precision contract.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, DynamicsError } from '../js/dynamics.js';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_dynamics_wasm.wasm'));
const index = (await readFile(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')).trim().split('\n');
const keys = index.shift().split('\t');
const rows = index.map(line => Object.fromEntries(line.split('\t').map((v, i) => [keys[i], v])));
const camel = name => name.replace(/_([a-z])/gu, (_, c) => c.toUpperCase());
for (const row of rows) {
  if (row.f64 === '-') continue;
  const member = camel(row.function);
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
    if (row[column] === '-') {
      assert.equal(m.f64[member + suffix], undefined, `${member + suffix}: disabled in shared index`);
      continue;
    }
    assert.equal(typeof m.f64[member + suffix], 'function', `${member + suffix} is required by the shared index`);
  }
}
assert.throws(() => m.f64.rayleighRatioBatchRatio([2n ** 53n + 1n], [1n], [1n]), DynamicsError);
assert.throws(() => m.f64.rayleighRatioBatchRatio([{ num: 1n, den: 0n }], [1n], [1n]), DynamicsError);
assert.throws(() => m.f64.rayleighRatioBatchRatio([2n ** 63n], [1n], [1n]), DynamicsError);
assert.throws(() => m.f64.cqcCorrelationF32(1e40, 1), DynamicsError);
console.log('number forms: coverage and input boundaries passed');
assert.throws(() => m.f64.cqcCorrelationF32(1), DynamicsError);
assert.throws(() => m.f64.cqcCorrelationF32({ value: 1, stdDev: 0 }, 1), DynamicsError);

// Inputs are the shared list's examples, expanded from Rust system and slice arguments.
const examples = {
  rayleighRatioBatch: [[0.1], [0.2], [1]],
  cqcCorrelationBatch: [[1], [0.05]],
  centralDifference: [2, 0.05, 0.01, 0, 0, [0, 0]],
  rayleighCoefficients: [2, 6, 0.05, 0.03],
  zetaFromDecay: [1, 0.5, 1],
  zetaFromHalfPower: [0.9, 1.1],
  rayleighDampingMatrix: [0.1, 0.2, 1, [1], [4]],
  modalDampingMatrix: [1, [4], [0.5], [9], [0.05]],
  modalDampingRatios: [1, [1.2], [0.5], [9]],
  freeResponse: [2, 0.05, 1, 0, 0.5],
  harmonicResponse: [0.05, 0],
  resonancePeak: [0.05],
  participation: [1, [2], [1], [1]],
  srss: [[3, 4]],
  cqcCorrelation: [1, 0.05],
  cqc: [0.05, 1, [3], [2]],
  modalTimeHistory: [0.05, 0.01, 1, 0, [4], [1], [1], [0, 0]],
  modalForceFrf: [0.05, 0, 1, [4], [1], [1]],
  modalGroundFrf: [0.05, 0, 1, [4], [1], [1]],
  modes: [1, [4], [1]],
  newmark: [2, 0.05, 0.5, 0.25, 0.01, 0, 0, [0, 0]],
  newmarkBilinear: [2, 0.05, 1, 0, 0.01, [0, 0]],
  newmarkMdof: [1, 0.01, [1], [0.2], [4], [0], [0], [0, 0]],
  piecewiseExact: [2, 0.05, 0.01, 0, 0, [0, 0]],
  piecewisePeak: [2, 0.05, 0.01, [0, 0]],
  energyHistory: [2, 0.05, 0.01, [0, 0]],
  inputEnergySpectrum: [0.01, 0.05, 1, [1], [0, 0]],
  stepResponse: [2, 0.05, 0.5],
  rectangularPulseResponse: [2, 0.05, 1, 0.5],
  rampStepResponse: [2, 0.05, 1, 0.5],
  halfSinePulseResponse: [2, 0.05, 1, 0.5],
  triangularPulseResponse: [2, 0.05, 1, 0.5],
  responseSpectrum: [0.01, 0.05, 1, [1], [0, 0]],
  responseSpectrumTotal: [0.01, 0.05, 1, [1], [0, 0]],
  ductilityDemand: [2, 0.05, 1, 0, 0.01, [0, 0]],
  yieldStrengthForDuctility: [2, 0.05, 1, 0, 0.01, [1, 1, 1]],
  constantDuctilitySpectrum: [0.01, 0.05, 1, 0, 1, [1], [1, 1, 1]],
};
const map = (a, fn) => Array.isArray(a) ? a.map(fn) : fn(a);
for (const row of rows) {
  if (row.f64 === '-') continue;
  const name = camel(row.function);
  const args = examples[name];
  assert.ok(args, `${name}: example of the shared list is exercised`);
  for (const precision of [m.f64, m.f32]) {
    if (row.f32 !== '-') {
      const result = precision[name + 'F32'](...args);
      assert.deepEqual(result, m.f32[name](...args.map(a => map(a, Math.fround))), name);
      const numbers = typeof result === 'number' ? [result] : Object.values(result);
      for (const number of numbers) assert.equal(number, Math.fround(number), `${name}: single result`);
    }
    if (row.ratio !== '-') {
      const exact = args.map(a => map(a, x => Number.isInteger(x) ? BigInt(x) : { num: BigInt(Math.round(x * 100)), den: 100n }));
      assert.deepEqual(precision[name + 'Ratio'](...exact), precision[name](...args), `${name}: mixed ratio inputs`);
      const integers = args.map(a => map(a, () => 1n));
      assert.deepEqual(precision[name + 'I64'](...integers), precision[name](...args.map(a => map(a, () => 1))));
    }
  }
}
for (const name of ['rayleighRatioBatch', 'cqcCorrelationBatch']) {
  for (const suffix of ['Ratio', 'I64']) {
    const count = name === 'rayleighRatioBatch' ? 3 : 2;
    for (const bad of [2n ** 53n + 1n, -(2n ** 53n + 1n), 2n ** 63n, -(2n ** 63n) - 1n]) {
      const args = Array.from({ length: count }, () => [1n]);
      args[0] = [bad];
      assert.throws(() => m.f64[name + suffix](...args), DynamicsError);
    }
  }
}
assert.deepEqual(m.f64.cqcCorrelationBatchRatio([], []), new Float64Array());
assert.throws(() => m.f64.cqcCorrelationBatchRatio([1n], []), DynamicsError);
assert.throws(() => m.f64.cqcCorrelationBatchRatio([1], [1n]), DynamicsError);
assert.throws(() => m.f64.cqcCorrelationBatchI64([{ num: 1n, den: 1n }], [1n]), DynamicsError);
// Division must round once, even when both integer parts need more than 53 bits.
const n = 9007199254740993n;
const d = 9007199254740995n;
const expected = 1 - 2 ** -52;
assert.deepEqual(m.f64.rayleighRatioBatchRatio([{ num: n, den: d }], [0n], [1n]), m.f64.rayleighRatioBatch([expected], [0], [1]));
console.log('number forms: all shared examples and edge cases passed');

assert.throws(() => m.f64.srssF32([3e38, 3e38]), DynamicsError);
assert.throws(() => m.f64.cqcCorrelationBatchRatio([{ num: 1n, den: 2n ** 63n }], [1n]), DynamicsError);
assert.throws(() => m.f64.cqcCorrelationBatchRatio([{ num: 1n, den: -1n - 2n ** 63n }], [1n]), DynamicsError);
