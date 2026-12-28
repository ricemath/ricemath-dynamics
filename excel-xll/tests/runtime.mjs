// Given a checkout path, when the Wine runtime is prepared, then its socket fits.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { test } from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf("mkdir -p target/xll/runtime target/xll/tmp");
const end = gate.indexOf('\nstep "Kotlin package tests"', start);
assert.ok(start >= 0 && end > start);
mkdirSync("target/xll", { recursive: true });

for (const length of [1, 140]) {
  test(`Wine runtime in a checkout with ${length} extra path characters`, () => {
    const root = mkdtempSync(resolve("target/xll/runtime-test-"));
    const checkout = join(root, "x".repeat(length));
    mkdirSync(checkout);
    const checker = join(root, "check.mjs");
    writeFileSync(checker, `
import assert from 'node:assert/strict';
import { realpathSync, statSync } from 'node:fs';
import { createServer } from 'node:net';
const runtime = process.env.XDG_RUNTIME_DIR;
assert.equal(realpathSync(runtime), process.cwd() + '/target/xll/runtime');
assert.equal(realpathSync(process.env.TMPDIR), process.cwd() + '/target/xll/tmp');
assert.equal(statSync(runtime).mode & 0o777, 0o700);
const socket = runtime + '/wayland-0';
assert.ok(Buffer.byteLength(socket) + 1 <= 108, socket);
const server = createServer();
server.listen(socket, () => server.close());
`);
    const result = spawnSync("bash", ["-c", `
set -euo pipefail
wine() { node "$XLL_RUNTIME_CHECK"; }
${gate.slice(start, end)}
`], {
      cwd: checkout,
      env: { ...process.env, XLL_RUNTIME_CHECK: checker },
      encoding: "utf8",
      timeout: 5000,
    });
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
}
