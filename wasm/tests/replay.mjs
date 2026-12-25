// Given native fixture results, require identical module status, detail and result bits.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createReadStream } from 'node:fs';
import { createInterface } from 'node:readline';
import { load, DynamicsError } from '../js/dynamics.js';

const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const buffer = new ArrayBuffer(8);
const view = new DataView(buffer);
const decode = hex => { assert.match(hex, /^[0-9a-f]{16}$/u); view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits = x => { view.setFloat64(0, x, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
let count = 0;
let end;
let differences = 0;
const seen = new Set();
const members = new Set();
const objects = {
  free_response: ['u', 'v', 'a'], rayleigh_coefficients: ['a0', 'a1'],
  harmonic_response: ['rd', 'phase', 'rv', 'ra', 'tr'], resonance_peak: ['r', 'rd'],
  participation: ['gamma', 'mEff'],
  ...Object.fromEntries(['step_response', 'rectangular_pulse_response', 'ramp_step_response',
    'half_sine_pulse_response', 'triangular_pulse_response'].map(n => [n, ['u', 'v']])),
};
const scalars = new Set(['rayleigh_ratio', 'zeta_from_decay', 'zeta_from_half_power',
  'modes_work_len', 'newmark_mdof_work_len', 'piecewise_peak', 'srss', 'cqc_correlation',
  'cqc', 'ductility_demand', 'yield_strength_for_ductility']);
// The four SDOF constructors and readers have no native fixture row (the fixture rows of `sdof` use a
// constructor): they are proved against tests/data/uncertain_reference.tsv and by the checks below.
const noRow = new Set(['sdof_from_period', 'sdof_from_mass_stiffness', 'sdof_period', 'sdof_damped_omega']);
objects.sdof_from_period = ['omega', 'zeta'];
objects.sdof_from_mass_stiffness = ['omega', 'zeta'];
scalars.add('sdof_period');
scalars.add('sdof_damped_omega');
const memberOf = name => name.replace(/_([a-z])/gu, (_, c) => c.toUpperCase());
const resultValues = (name, result) => {
  if (objects[name]) {
    assert(Object.isFrozen(result));
    assert.deepEqual(Object.keys(result), objects[name]);
    return Object.values(result);
  }
  if (scalars.has(name)) { assert.equal(typeof result, 'number'); return [result]; }
  assert(result instanceof Float64Array);
  return [...result];
};
for await (const line of createInterface({ input: createReadStream(process.argv[3]), crlfDelay: Infinity })) {
  assert.equal(end, undefined, 'END must be last');
  if (line.startsWith('END ')) { end = Number(line.slice(4)); continue; }
  const fields = line.split('\t');
  assert.equal(fields.length, 8);
  const [tag, type, number, label, args, expected, status, field] = fields;
  assert.equal(tag, 'R');
  assert(['f64', 'f32'].includes(type));
  const name = m.functionNames[Number(number)];
  assert(name, `unknown function ${number}`);
  seen.add(`${type}:${number}`);
  let actual = '-';
  let code = 0;
  let input = '-';
  try { actual = [...m[type].call(name, args === '-' ? [] : args.split(',').map(decode))].map(bits).join(',') || '-'; }
  catch (e) { if (!(e instanceof DynamicsError)) throw e; code = e.fullCode; input = e.input || '-'; }
  // Given each native row, when its named convenience member runs, then its shape,
  // status and bits agree with the generic operation and the native result.
  try {
    const result = m[type][memberOf(name)](...(args === '-' ? [] : args.split(',').map(decode)));
    assert.equal(resultValues(name, result).map(bits).join(',') || '-', expected, `${type} ${name} member`);
    assert.equal(Number(status), 0);
    members.add(`${type}:${name}`);
  } catch (e) {
    if (!(e instanceof DynamicsError)) throw e;
    assert.equal(e.fullCode, Number(status));
    assert.equal(e.input || '-', field);
    assert.equal(e.fullCode, code);
  }
  if (actual !== expected || code !== Number(status) || input !== field) {
    differences += 1;
    if (differences <= 20) console.error(`${type} ${number} ${label}: status ${code}/${status}, field ${input}/${field}, bits equal: ${actual === expected}`);
  }
  count += 1;
}
assert.equal(count, end, 'row count must equal END');
for (const type of ['f64', 'f32']) {
  for (let i = 0; i < m.functionNames.length; i += 1) assert(seen.has(`${type}:${i}`) || noRow.has(m.functionNames[i]), `${type}: no row for function ${i}`);
  for (const name of m.functionNames) assert(members.has(`${type}:${name}`) || noRow.has(name), `no successful member: ${type}:${name}`);
  const f = m[type];
  // Given the four SDOF functions, when they run, then they agree with the generic call and the maths.
  assert.deepEqual(Object.values(f.sdofFromPeriod(1, 0.05)), [...f.call('sdof_from_period', [1, 0.05])]);
  assert.deepEqual(Object.values(f.sdofFromMassStiffness(1.5, 6, 0.3)), [...f.call('sdof_from_mass_stiffness', [1.5, 6, 0.3])]);
  assert.equal(f.sdofPeriod(2, 0.05), f.call('sdof_period', [2, 0.05])[0]);
  assert.equal(f.sdofDampedOmega(2, 1), 0);
  assert(Math.abs(f.sdofPeriod(2, 0.05) - Math.PI) < 1e-6);
  assert(Math.abs(f.sdofFromMassStiffness(1.5, 6, 0.3).omega - 2) < 1e-6);
  for (const bad of [() => f.sdofFromPeriod(0, 0.05), () => f.sdofFromMassStiffness(1, 0, 0), () => f.sdofPeriod(-1, 0.05),
    () => f.sdofDampedOmega(2, -0.1)])
    assert.throws(bad, e => e instanceof DynamicsError && e.code === 'invalid_input');
  assert.deepEqual(Object.values(f.freeResponse(2, 0.05, 1, 0, 0)), [...f.call('free_response', [2, 0.05, 1, 0, 0])]);
  assert.equal(f.srss([3, 4]), f.call('srss', [3, 4])[0]);
  assert.deepEqual(Object.values(f.resonancePeak(0.05)), [...f.call('resonance_peak', [0.05])]);
}
assert.equal(differences, 0, 'fixture differences');
console.log(`wasm replay: ${count} fixture rows with equal bits`);

// Given malformed public calls, when refused, then only reachable transport failures are asserted.
const bad = (f, reason) => assert.throws(f, e => e instanceof DynamicsError &&
  e.status === 100 && e.fullCode === 100 && e.code === 'bad_call' && e.reason === reason);
for (const type of ['f64', 'f32']) {
  const f = m[type];
  bad(() => f.call('missing', []), 'unknown function name: missing');
  bad(() => f.freeResponse(2), 'too few values');
  bad(() => f.resonancePeak(0.05, 1), 'too many values');
  for (const n of [-1, 1.5, NaN, Infinity, 16777218])
    bad(() => f.modesWorkLen(n), 'a count is not a whole number up to 16777216');
  bad(() => f.modes(4097), 'a size is above 16777216');
  const ex = m.exports;
  ex.rm_dynamics_wasm_args(0);
  assert.equal(ex[type === 'f64' ? 'rm_dynamics_wasm_call' : 'rm_dynamics_wasm_call_f32'](42), 100);
  assert.equal(ex.rm_dynamics_wasm_result_len(), 0);
  assert.equal(ex.rm_dynamics_wasm_args(16777217), 0);
  for (const [ag, mu, sweeps] of [[[0, 0, 0], 2, 0], [[0, 1, -0.5, 0.25], 1000000, 199]]) {
    assert.throws(() => f.yieldStrengthForDuctility(2, 0.05, mu, 1, 0.1, ag),
      e => e instanceof DynamicsError && e.status === 4 && e.fullCode === 4 &&
        e.code === 'not_converged' && e.input === '' && e.reason === '');
    const want = new Uint8Array(208);
    const detail = new DataView(want.buffer);
    detail.setInt32(0, 4, true);
    detail.setUint32(4, 2, true);
    detail.setBigUint64(16, BigInt(sweeps), true);
    assert.deepEqual(new Uint8Array(ex.memory.buffer, ex.rm_dynamics_wasm_error_ptr(), 208), want);
    assert.equal(ex.rm_dynamics_wasm_result_len(), 0);
  }
}
assert.equal(m.functionNames.length, 42);
assert.match(m.version, /^0\.1\.2/u);

// Given fresh independent O rows (f32-exact inputs), compare five points for each
// covered operation using 64 eps scale + min-normal, as in tests/sverif.rs.
const freshCounts = new Map();
const fresh = await readFile(new URL('../../tests/sverif/generated/fresh_points.tsv', import.meta.url), 'utf8');
for (const line of fresh.split('\n').filter(l => l && !l.startsWith('#'))) {
  const [name, input, oracle] = line.split('\t');
  if (!['free_response', 'harmonic_response', 'resonance_peak'].includes(name)) continue;
  const args = input.split(',').map(Number);
  const want = oracle.split(',').map(Number);
  let scales = want.map(() => Math.max(...want.map(Math.abs)));
  if (name === 'free_response') {
    const [w, z, u, v, t] = args;
    const base = (Math.abs(u) + Math.abs(v) / w) * (1 + w * t);
    scales = [base, base * (w + 2 * z * w), base * (w*w + 2*z*w*w)];
  }
  for (const type of ['f64', 'f32']) {
    const got = resultValues(name, m[type][memberOf(name)](...args));
    assert.equal(got.length, want.length);
    got.forEach((v, i) => assert(Math.abs(v - want[i]) <=
      64 * (type === 'f64' ? Number.EPSILON : 2**-23) * scales[i] +
      (type === 'f64' ? 2**-1022 : 2**-126), `${type} fresh ${name} ${i}`));
  }
  freshCounts.set(name, (freshCounts.get(name) || 0) + 1);
}
assert.equal(freshCounts.size, 3);
for (const [name, n] of freshCounts) assert(n >= 5, `${name}: only ${n} fresh points`);
console.log('wasm: all 42 members in both precisions, reachable bad calls, NotConverged and fresh O bounds');
