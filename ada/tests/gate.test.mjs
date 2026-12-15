// Given no gprbuild, all Ada checks must skip without invoking other tools.
import assert from "node:assert/strict";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync("tools/gate.sh", "utf8");
const start = gate.indexOf('export RICEMATH_ADA_OBJ=');
const end = gate.indexOf('step "XLL:', start);
assert.ok(start >= 0 && end > start, "Ada gate section exists");
const section = gate.slice(start, end);
const tools = ["gprbuild", "gnatformat", "gnatcheck", "gnatprove", "gprbuild or AUnit"];

for (const otherToolsPresent of [false, true]) {
  test(`no gprbuild, other Ada tools present: ${otherToolsPresent}`, () => {
    mkdirSync("target/ada/gate-tests", { recursive: true });
    const bin = mkdtempSync(resolve("target/ada/gate-tests/bin-"));
    const stub = (name, body) => {
      const file = resolve(bin, name);
      writeFileSync(file, `#!/bin/bash\n${body}\n`);
      chmodSync(file, 0o755);
    };
    stub("mkdir", "exit 0");
    if (otherToolsPresent) {
      for (const tool of ["gnatformat", "gnatcheck", "gnatprove"]) {
        stub(tool, "echo unexpected Ada tool invocation >&2; exit 73");
      }
    }
    const result = spawnSync("/bin/bash", ["-c",
      'set -euo pipefail\nJ="-j 2"\nstep() { :; }\n' + section +
      'printf "GATE GREEN\\n"\n'],
    { env: { PATH: bin }, encoding: "utf8" });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.deepEqual(result.stdout.trim().split("\n"),
      [...tools.map((tool) => `SKIPPED: ${tool}`), "GATE GREEN"]);
  });
}
