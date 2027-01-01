// Given the C header, when each function is looked up in udf_list.h, then the test fails and names the
// missing function. Run: node --test excel-xll/tests/coverage.mjs
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';

// Names of the C header that have no worksheet function, each with its reason.
const EXCEPTIONS = {
  rayleigh_ratio_batch: 'the forms of this language come with its own task',
  rayleigh_ratio_batch_ratio: 'the forms of this language come with its own task',
  rayleigh_ratio_batch_i64: 'the forms of this language come with its own task',
  cqc_correlation_batch: 'the forms of this language come with its own task',
  cqc_correlation_batch_ratio: 'the forms of this language come with its own task',
  cqc_correlation_batch_i64: 'the forms of this language come with its own task',

  sdof_new: 'each function takes omega and zeta as the system, so there is no constructor',
  error_kind: 'a helper of the C error record: a cell shows the error text instead',
};

await test('every function of the C header is in the XLL list or has a reason', async () => {
  const header = await readFile(new URL('../../capi/include/ricemath_dynamics.h', import.meta.url), 'utf8');
  const list = await readFile(new URL('../src/udf_list.h', import.meta.url), 'utf8');
  const have = new Set([...list.matchAll(/^X\((\w+),/gmu)].map((m) => m[1]));
  const wanted = [...header.matchAll(/^(?:int32_t|size_t)\s+rm_dynamics_(\w+)\(/gmu)].map((m) => m[1])
    .filter((name) => !name.endsWith('_f32'));
  assert.ok(wanted.length > 40);
  const missing = wanted.filter((name) => !have.has(name) && !(name in EXCEPTIONS));
  assert.deepEqual(missing, [], `functions of the C header that are not in excel-xll/: ${missing.join(', ')}`);
});

await test('worksheet constructor forms have technical coverage reasons', async () => {
  const coverage = await readFile(new URL('../../docs/language-coverage.md', import.meta.url), 'utf8');
  for (const name of ['sdof_new', 'sdof_new_propagate', 'sdof_new_u']) {
    const row = coverage.split('\n').find((line) => line.startsWith(`| excel-xll | ${name} |`));
    assert.ok(row?.includes('takes omega and zeta directly'), name);
    assert.ok(row.includes('standard deviations and correlation directly'), name);
  }
});
