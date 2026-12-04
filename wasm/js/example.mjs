// Run from the repository root with the compiled .wasm path as the first argument.
import { readFile } from 'node:fs/promises';
import { load, DynamicsError } from './dynamics.js';

const m = await load(await readFile(process.argv[2]));
console.log('free:', JSON.stringify(m.f64.freeResponse(20, 0.05, 0.01, 0, 0.1)));
console.log('harmonic:', JSON.stringify(m.f64.harmonicResponse(0.05, 1)));
console.log('rayleigh:', JSON.stringify(m.f64.rayleighCoefficients(10, 20, 0.05, 0.05)));
console.log('step:', JSON.stringify(m.f64.stepResponse(20, 0.05, 0.1)));
console.log('srss_f32:', m.f32.srss([3, 4]));
try {
  m.f64.stepResponse(-1, 0.05, 1);
} catch (e) {
  if (!(e instanceof DynamicsError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
