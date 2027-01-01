// Given wasm/js/README.md, when the gate runs, then the section order and the links are right, the
// Node examples print the lines that their comments give, and each function example prints the
// text block that follows it. Run: node --test wasm/tests/readme.mjs. The module is
// wasm/js/dynamics.wasm, or else target/wasm/ricemath_dynamics_wasm.wasm of the gate.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const lines = readFileSync(join(root, 'wasm', 'js', 'README.md'), 'utf8').split('\n');

const SECTIONS = ['# @ricemath/dynamics, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help'];
const OLD_NAME = 'ricemath-dynamics-' + 'rust';

/** Reads the fenced blocks as objects with lang, body and at, in page order. */
function blocks() {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    const m = /^```(\w*)$/.exec(lines[i]);
    if (!m) continue;
    const end = lines.indexOf('```', i + 1);
    out.push({ lang: m[1], body: lines.slice(i + 1, end), at: i });
    i = end;
  }
  return out;
}

/** Runs source in a temporary folder with the built package and returns its output. */
function run(source) {
  const wasm = [join(root, 'wasm', 'js', 'dynamics.wasm'), join(root, 'target', 'wasm', 'ricemath_dynamics_wasm.wasm')]
    .find(p => existsSync(p));
  assert(wasm, 'a built .wasm file exists');
  const tmp = mkdtempSync(join(tmpdir(), 'dyn-readme-'));
  try {
    copyFileSync(join(root, 'wasm', 'js', 'dynamics.js'), join(tmp, 'dynamics.js'));
    copyFileSync(wasm, join(tmp, 'dynamics.wasm'));
    writeFileSync(join(tmp, 'example.mjs'), source.replace("'@ricemath/dynamics'", "'./dynamics.js'"));
    return execFileSync(process.execPath, [join(tmp, 'example.mjs')], { encoding: 'utf8' });
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

test('the sections come in order', () => {
  let last = -1;
  for (const s of SECTIONS) {
    const at = lines.indexOf(s);
    assert(at > last, `${s} exists and comes in order`);
    last = at;
  }
});

test('every link is absolute or inside the page, and no line names the old repository', () => {
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]}`);
    }
    assert(!line.includes(OLD_NAME), `line ${i + 1} names the old repository`);
  });
});

test('the Node quick start examples print the lines of their comments', () => {
  const start = lines.indexOf('## Quick start');
  const stop = lines.indexOf('### Browser');
  const code = blocks().filter(b => b.lang === 'js' && b.at > start && b.at < stop);
  assert.equal(code.length, 2, 'one result example and one error example');
  for (const b of code) {
    const expected = b.body.filter(l => l.startsWith('// > ')).map(l => l.slice(5));
    assert(expected.length >= 1, 'the example has expected output comments');
    assert.deepEqual(run(b.body.join('\n')).trimEnd().split('\n'), expected);
  }
});

test('each function example prints the text block that follows it', () => {
  const start = lines.indexOf('## Functions');
  const stop = lines.indexOf('## Errors');
  const all = blocks();
  const pairs = [];
  all.forEach((b, i) => {
    const next = all[i + 1];
    if (b.lang === 'js' && b.at > start && b.at < stop && next && next.lang === 'text') pairs.push([b, next]);
  });
  assert(pairs.length >= 21, `the page has an example for each function (found ${pairs.length})`);
  const source = ["import { load } from '@ricemath/dynamics';", 'const m = await load();',
    ...pairs.map(([b], i) => `console.log('@@${i}');\n{\n${b.body.join('\n')}\n}`)].join('\n');
  const parts = run(source).split(/^@@\d+\n/m).slice(1);
  assert.equal(parts.length, pairs.length);
  pairs.forEach(([, text], i) => {
    assert.equal(parts[i].trimEnd(), text.body.join('\n').trimEnd(), `example ${i + 1}`);
  });
});

// Number forms need their own executable examples because the function table stays unchanged.
test('number type examples print their stated outputs', () => {
  const start = lines.indexOf('## Number types');
  const stop = lines.indexOf('## Accuracy');
  const code = blocks().filter(b => b.lang === 'js' && b.at > start && b.at < stop);
  assert.equal(code.length, 1);
  const expected = code[0].body.map(line => line.split(' // ')[1]);
  assert.equal(expected.length, 4);
  assert(expected.every(line => line !== undefined));
  const source = "import { load } from '@ricemath/dynamics';\nconst m = await load();\n" + code[0].body.join('\n');
  assert.deepEqual(run(source).trimEnd().split('\n'), expected);
});
