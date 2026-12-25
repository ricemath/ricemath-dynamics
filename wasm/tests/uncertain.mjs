// Given tests/data/uncertain_reference.tsv, when records { value, stdDev } go to the JavaScript
// functions, then value, std_dev and gradient agree with it, also for an input with std_dev 0.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, DynamicsError } from '../js/dynamics.js';

const m = await load(await readFile(process.argv[2]));
const tsv = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
const memberOf = (name) => name.replace(/_([a-z])/gu, (_, c) => c.toUpperCase());
const keys = {
  free_response: ['u', 'v', 'a'], rayleigh_coefficients: ['a0', 'a1'],
  harmonic_response: ['rd', 'phase', 'rv', 'ra', 'tr'], resonance_peak: ['r', 'rd'],
};
const close = (a, b, tol) => Math.abs(a - b) <= tol * Math.max(Math.abs(a), Math.abs(b), 1e-12);
let rows = 0;
for (const line of tsv.split('\n')) {
  if (line === '' || line.startsWith('#')) continue;
  const [name, index, inputText, valueText, gradText] = line.split('\t');
  const x = inputText.split(',').map(Number);
  const grad = gradText.split(',').map(Number);
  let fn = name;
  let args = x;
  if (name.startsWith('zeta_from_decay_')) { fn = 'zeta_from_decay'; args = [...x, Number(name.split('_').pop())]; }
  if (name === 'sdof_new') continue; // the module takes omega and zeta as the system itself
  const member = memberOf(fn);
  if (typeof m.f64[member] !== 'function') continue;
  const n = x.length;
  const plain = m.f64[member](...args);
  const pick = (r) => (keys[fn] ? r[keys[fn][Number(index)]] : (typeof r === 'number' ? r : Object.values(r)[Number(index)]));
  const plainValue = pick(plain);
  // All inputs exact: std_dev 0, gradient of the reference, value with the bits of the plain call.
  const exact = args.map((a, i) => (i < n ? { value: a, stdDev: 0 } : a));
  const e = m.f64[member](...exact);
  const out = keys[fn] || typeof plain === 'object' ? e[keys[fn] ? keys[fn][Number(index)] : Object.keys(plain)[Number(index)]] : e;
  assert.equal(Object.is(out.value, plainValue), true, `${line}: value bits`);
  assert.equal(out.stdDev, 0, `${line}: std_dev of exact inputs`);
  out.gradient.forEach((g, i) => assert.ok(close(g, grad[i], 1e-9) || Math.abs(g - grad[i]) < 1e-12, `${line}: gradient ${i}`));
  // Independent inputs: std_dev = sqrt(sum (g u)^2).
  const sd = x.map((a) => Math.abs(a) * 1e-4);
  const uncertain = () => m.f64[member](...args.map((a, i) => (i < n ? { value: a, stdDev: sd[i] } : a)));
  if (name === 'sdof_damped_omega' && x[1] >= 1) {
    // At critical or over damping the kink has no slope: the call with a std_dev says unavailable.
    assert.throws(uncertain, (e) => e instanceof DynamicsError && e.code === 'unavailable', `${line}: kink`);
    rows += 1;
    continue;
  }
  const u = uncertain();
  const o = keys[fn] || typeof plain === 'object' ? u[keys[fn] ? keys[fn][Number(index)] : Object.keys(plain)[Number(index)]] : u;
  if (o !== null) {
    const want = Math.sqrt(grad.reduce((s, g, i) => s + (g * sd[i]) ** 2, 0));
    assert.ok(close(o.stdDev, want, 1e-6), `${line}: std_dev ${o.stdDev} ${want}`);
  }
  rows += 1;
}
assert.ok(rows > 15, 'reference rows were used');

// Plain numbers still give plain results; mixed arguments are accepted.
assert.equal(typeof m.f64.rayleighRatio(0.1, 0.01, 4), 'number');
const mixed = m.f64.rayleighRatio(0.1, { value: 0.01, stdDev: 0.001 }, 4);
assert.ok(mixed.stdDev > 0 && mixed.gradient.length === 3);

// An Uncertain object of the RiceMath uncertain library is refused.
class Uncertain { constructor() { this.value = 1; } }
assert.throws(() => m.f64.resonancePeak(new Uncertain()), /Uncertain object/u);
// A bad std_dev names std_dev; an exact input outside its range is an error as in the plain call.
for (const bad of [-1, Infinity, NaN]) {
  assert.throws(() => m.f64.resonancePeak({ value: 0.05, stdDev: bad }), (e) => e instanceof DynamicsError && /std_dev/u.test(e.message));
}
assert.throws(() => m.f64.resonancePeak({ value: -0.05, stdDev: 0.001 }), DynamicsError);
// near_limit: the full result, a warning that names the input, never silent.
const warned = [];
const original = console.warn;
console.warn = (text) => warned.push(text);
const near = m.f64.resonancePeak({ value: 0.05, stdDev: 0.03 });
console.warn = original;
assert.equal(near.warnings[0].input, 'zeta');
assert.equal(warned.length >= 1, true);
assert.ok(Number.isFinite(near.r.value));
// An array of records is not in scope.
assert.throws(() => m.f64.srss([{ value: 1, stdDev: 0 }]), DynamicsError);
console.log(`uncertain: ${rows} reference rows ok`);
