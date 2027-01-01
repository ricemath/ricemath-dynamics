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
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
    if (row[column] === '-') continue;
    assert.equal(typeof m.f64[member + suffix], 'function', `${member + suffix} is required by the shared index`);
  }
}
assert.throws(() => m.f64.rayleighRatioBatchRatio([2n ** 53n + 1n], [1n], [1n]), DynamicsError);
assert.throws(() => m.f64.rayleighRatioBatchRatio([{ num: 1n, den: 0n }], [1n], [1n]), DynamicsError);
assert.throws(() => m.f64.rayleighRatioBatchRatio([2n ** 63n], [1n], [1n]), DynamicsError);
assert.throws(() => m.f64.rayleighRatioF32(1e40, 1, 1), DynamicsError);
console.log('number forms: coverage and input boundaries passed');
