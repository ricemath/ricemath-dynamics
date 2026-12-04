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
  if (actual !== expected || code !== Number(status) || input !== field) {
    differences += 1;
    if (differences <= 20) console.error(`${type} ${number} ${label}: status ${code}/${status}, field ${input}/${field}, bits equal: ${actual === expected}`);
  }
  count += 1;
}
assert.equal(count, end, 'row count must equal END');
for (const type of ['f64', 'f32']) {
  for (let i = 0; i < m.functionNames.length; i += 1) assert(seen.has(`${type}:${i}`), `${type}: no row for function ${i}`);
  const f = m[type];
  assert.deepEqual(Object.values(f.freeResponse(2, 0.05, 1, 0, 0)), [...f.call('free_response', [2, 0.05, 1, 0, 0])]);
  assert.equal(f.srss([3, 4]), f.call('srss', [3, 4])[0]);
  assert.deepEqual(Object.values(f.resonancePeak(0.05)), [...f.call('resonance_peak', [0.05])]);
}
assert.equal(differences, 0, 'fixture differences');
console.log(`wasm replay: ${count} fixture rows with equal bits`);
