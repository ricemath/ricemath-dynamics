// Given wasm/js/README.md, when the first Node example runs on the built package, then it prints
// the lines that its comments give (comment lines that start with "// > "); the section order and
// the links are checked, and no line names the old repository name.
// Run: node --test wasm/tests/readme.mjs. The module is wasm/js/dynamics.wasm, or else
// target/wasm/ricemath_dynamics_wasm.wasm of the gate.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const lines = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8').split('\n');

const SECTIONS = ['# @ricemath/dynamics', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];
const OLD_NAME = 'ricemath-dynamics-' + 'rust';

function firstNodeExample() {
  const start = lines.indexOf('## Example (Node)');
  assert(start >= 0, 'section Example (Node) exists');
  const open = lines.indexOf('```js', start);
  const close = lines.indexOf('```', open + 1);
  assert(open > start && close > open, 'a js block follows the section');
  return lines.slice(open + 1, close);
}

test('the first Node example prints the output of its comments', () => {
  const code = firstNodeExample();
  const expected = code.filter(l => l.startsWith('// > ')).map(l => l.slice(5));
  assert(expected.length >= 2, 'the example has expected output comments');
  const wasm = [join(root, 'wasm', 'js', 'dynamics.wasm'), join(root, 'target', 'wasm', 'ricemath_dynamics_wasm.wasm')]
    .find(p => existsSync(p));
  assert(wasm, 'a built .wasm file exists');
  const tmp = mkdtempSync(join(tmpdir(), 'dyn-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'dynamics.js'), join(tmp, 'dynamics.js'));
    copyFileSync(wasm, join(tmp, 'dynamics.wasm'));
    const source = code.join('\n').replace("'@ricemath/dynamics'", "'./dynamics.js'");
    assert(source.includes("'./dynamics.js'"), 'the import was rewritten');
    writeFileSync(join(tmp, 'example.mjs'), source);
    const out = execFileSync(process.execPath, [join(tmp, 'example.mjs')], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test('the sections are in the order of the row', () => {
  const found = lines.filter(l => /^#{1,2} /u.test(l));
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/gu))
      assert(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]} does not start with https://`);
    assert(!line.includes(OLD_NAME), `line ${i + 1} names the old repository: ${line}`);
  });
});
