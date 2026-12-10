// Given the npm package built by wasm/build-npm.sh, when packed with npm pack and installed
// from the tarball, then load() with no argument and load(bytes) both give the recorded results.
// Run: node --test wasm/tests/package.mjs (from anywhere). Optional env DYN_FIXTURE_RESULTS:
// the fixture_results.tsv of the wasm example; without it, target/wasm/fixture_results.tsv is
// used and generated with cargo when missing.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { readFile, rm } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { homedir, tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm', 'js');
// Child processes also find a rustup cargo that is not on PATH.
const env = { ...process.env, PATH: `${process.env.PATH ?? ''}:${join(homedir(), '.cargo', 'bin')}` };
const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));

const view = new DataView(new ArrayBuffer(8));
const decode = hex => { view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const bits = x => { view.setFloat64(0, x, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };

function fixtureRows() {
  let path = process.env.DYN_FIXTURE_RESULTS || join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (!existsSync(path)) {
    mkdirSync(join(root, 'target', 'wasm'), { recursive: true });
    const out = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-dynamics-wasm',
      '--example', 'fixture_results'], { cwd: root, env, maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'ignore'] });
    writeFileSync(path, out);
  }
  return readFileSync(path, 'utf8').split('\n').filter(l => l.startsWith('R\t'))
    .map(l => l.split('\t'))
    .filter(([, type, , , , expected, status]) => type === 'f64' && status === '0' && expected !== '-');
}

test('package.json is publishable and matches the root Cargo.toml', () => {
  assert.equal('private' in pkg, false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, /^version = "([^"]+)"/mu.exec(cargo)?.[1]);
  assert.equal(pkg.name, '@ricemath/dynamics');
  for (const f of ['dynamics.wasm', 'dynamics.js', 'dynamics.d.ts', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'])
    assert(pkg.files.includes(f), `files lists ${f}`);
  assert.equal(pkg.publishConfig.access, 'public');
});

test('package.json repository fields name the repository in the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repo = /^repository = "([^"]+)"/mu.exec(cargo)?.[1];
  assert(repo, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${repo}.git`, 'repository.url');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'repository.directory');
  assert(pkg.homepage?.startsWith(repo), 'homepage starts with the repository field');
  assert(pkg.bugs?.url?.startsWith(repo), 'bugs.url starts with the repository field');
  assert(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords is a non-empty list');
  assert(pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'keywords has webassembly and wasm');
});

test('npm pack tarball installs and load() works with and without bytes', { timeout: 60_000 }, async () => {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { env, stdio: ['ignore', 'ignore', 'inherit'] });
  for (const f of ['dynamics.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'])
    assert(existsSync(join(pkgDir, f)), `build-npm.sh wrote wasm/js/${f}`);
  const ignored = execFileSync('git', ['-C', root, 'check-ignore', 'wasm/js/dynamics.wasm',
    'wasm/js/LICENSE-MIT', 'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], { encoding: 'utf8' });
  assert.equal(ignored.trim().split('\n').length, 4, 'copied files are git-ignored');

  const tmp = mkdtempSync(join(tmpdir(), 'dyn-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', tmp],
      { cwd: pkgDir, encoding: 'utf8' }))[0];
    const listed = packed.files.map(f => f.path).sort();
    assert.deepEqual(listed, [...pkg.files, 'package.json'].sort(), 'tarball holds exactly the files list');

    const app = join(tmp, 'app');
    const target = join(app, 'node_modules', '@ricemath', 'dynamics');
    mkdirSync(target, { recursive: true });
    execFileSync('tar', ['-xzf', join(tmp, packed.filename), '-C', target, '--strip-components=1']);
    writeFileSync(join(app, 'package.json'), '{"type":"module"}\n');
    const resolved = createRequire(join(app, 'index.js')).resolve('@ricemath/dynamics');
    assert(resolved.startsWith(target), 'resolved from the installed tarball');
    const { load } = await import(pathToFileURL(resolved).href);

    const rows = fixtureRows();
    assert(rows.length > 0, 'fixture rows with results');
    const fromFile = await load();
    const fromBytes = await load(await readFile(join(target, 'dynamics.wasm')));
    for (const m of [fromFile, fromBytes]) {
      for (const [, , number, label, args, expected] of rows.slice(0, 5)) {
        const name = m.functionNames[Number(number)];
        const got = [...m.f64.call(name, args === '-' ? [] : args.split(',').map(decode))].map(bits).join(',');
        assert.equal(got, expected, `${name} ${label}`);
      }
    }
    assert.equal(fromFile.version, fromBytes.version);

    for (const f of listed) {
      const text = readFileSync(join(target, f), 'latin1');
      assert(!text.includes('ricemath-dynamics-rust'), `tarball file ${f} must not name ricemath-dynamics-rust`);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
