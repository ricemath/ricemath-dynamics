// Check require_tools of tools/gate.sh: a PATH that lacks tools makes it fail and name them all.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const start = gate.indexOf("require_tools() {");
const end = gate.indexOf("# The line below is the end", start);
assert.ok(start >= 0 && end > start, "require_tools exists at the start of the gate");
const func = gate.slice(start, end);
assert.ok(gate.indexOf("require_tools $GATE_TOOLS") < gate.indexOf('step "'), "the check runs before any step");

function run(present, wanted) {
  const bin = mkdtempSync(join(tmpdir(), "gate-tools-"));
  for (const name of present) {
    const file = join(bin, name);
    writeFileSync(file, "#!/bin/bash\nexit 0\n");
    chmodSync(file, 0o755);
  }
  return spawnSync("/bin/bash", ["-c", `${func}\nrequire_tools ${wanted.join(" ")}`], {
    env: { PATH: bin },
    encoding: "utf8",
  });
}

test("every tool present: the function passes", () => {
  // Given all tools on the PATH, when require_tools runs, then it exits 0 and prints nothing.
  const r = run(["alpha", "beta"], ["alpha", "beta"]);
  assert.equal(r.status, 0, r.stderr);
  assert.equal(r.stderr, "");
});

test("one tool missing: exit 1 and the name", () => {
  // Given a PATH without beta, when require_tools runs, then it exits 1 and names beta.
  const r = run(["alpha"], ["alpha", "beta"]);
  assert.equal(r.status, 1);
  assert.equal(r.stderr, "MISSING TOOL: beta\n");
});

test("several tools missing: all are named at one time", () => {
  const r = run(["alpha"], ["beta", "alpha", "gamma"]);
  assert.equal(r.status, 1);
  assert.equal(r.stderr, "MISSING TOOL: beta\nMISSING TOOL: gamma\n");
});

test("no gate script prints SKIPPED for a missing tool", () => {
  assert.ok(!/SKIPPED/.test(gate), "tools/gate.sh has no SKIPPED line");
  for (const f of ["../tools/ada_uncertain_check.sh", "../tools/sverif/fresh_points.py"]) {
    assert.ok(!/SKIPPED/.test(readFileSync(new URL(f, import.meta.url), "utf8")), f);
  }
});
