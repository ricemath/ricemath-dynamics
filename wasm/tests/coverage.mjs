// Given the C header, when each function name is looked up in the module, then the test fails and names
// every function that the module lacks. Run: node wasm/tests/coverage.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/dynamics.js';

// Names of the C header that have no function here, each with its reason.
const EXCEPTIONS = new Map([
  ['sdof_new', 'the module takes omega and zeta as the system, so there is no constructor'],
  ['error_kind', 'a helper of the C error record: the module gives each error as a DynamicsError with a code'],

]);
const header = await readFile(new URL('../../capi/include/ricemath_dynamics.h', import.meta.url), 'utf8');
const wanted = [...header.matchAll(/^(?:int32_t|size_t)\s+rm_dynamics_(\w+)\(/gmu)].map((m) => m[1])
  .filter((name) => !name.endsWith('_f32'));
assert.ok(wanted.length > 40, 'the header lists the functions');
const m = await load(await readFile(process.argv[2]));
const camel = name => name.replace(/_([a-z])/gu, (_, c) => c.toUpperCase());
const have = new Set(wanted.filter(name => typeof m.f64[camel(name.replace(/_i64$/u, '_ratio'))] === 'function'));
for (const name of m.functionNames) have.add(name);
const missing = wanted.filter((name) => !have.has(name) && !EXCEPTIONS.has(name));
assert.deepEqual(missing, [], `functions of the C header that are not in wasm/: ${missing.join(', ')}`);
for (const [name, reason] of EXCEPTIONS) {
  assert.ok(wanted.includes(name) && reason.length > 10 && !have.has(name), `${name}: exception is current`);
}
console.log(`wasm coverage: ${wanted.length} header functions, ${EXCEPTIONS.size} exceptions`);
