// Check the runtime value exports and hand-written declarations without dependencies.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/dynamics.js';

const root = new URL('../js/', import.meta.url);
const source = await readFile(new URL('dynamics.js', root), 'utf8');
const declarations = await readFile(new URL('dynamics.d.ts', root), 'utf8');
const pkg = JSON.parse(await readFile(new URL('package.json', root), 'utf8'));
const names = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1]).sort();
assert(!/export\s*(?:\{|default\b)/u.test(source), 'use explicit named value exports');
const runtime = Object.keys(wrapper).sort();
assert.deepEqual(names(source, /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gmu), runtime);
assert.deepEqual(names(declarations, /^export\s+(?:declare\s+)?(?:const|let|var|class|function)\s+(\w+)/gmu), runtime);
const body = declarations.match(/export interface Functions \{([\s\S]*?)^\}/mu);
assert(body, 'Functions declaration exists');
const bytes = await readFile(process.argv[2] ?? 'target/wasm/ricemath_dynamics_wasm.wasm');
const m = await wrapper.load(bytes);
const members = [...new Set(names(body[1], /^  (\w+)\(/gmu))].sort();
assert.deepEqual(members, Object.keys(m.f64).sort());
assert.deepEqual(members, Object.keys(m.f32).sort());
assert.equal('private' in pkg, false, 'the npm package is publishable');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, `${key} must be empty`);
}
console.log(`types check: ${runtime.length} value exports, ${members.length} precision members`);
