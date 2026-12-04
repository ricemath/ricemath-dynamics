// Regression tests for the prerequisite block and the workflow pin step of tools/gate.sh.
// Each case runs a copy of the gate in a temporary tree with a bin folder of stub tools.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const GATE = resolve("tools/gate.sh");
const TOOLS = [
  "c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go", "gofumpt", "goimports",
  "golangci-lint", "nm", "node", "perl", "perlcritic", "perltidy", "podchecker", "prove",
  "python3", "ruff", "rustup", "staticcheck", "tsc",
];
const TARGETS = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown"];
const SHA = "0123456789abcdef0123456789abcdef01234567";
const GREP = spawnSync("/bin/bash", ["-c", "command -p -v grep"], { encoding: "utf8" });
assert.equal(GREP.status, 0, "gate regression tests require grep");

function stub(bin, name, body) {
  const file = join(bin, name);
  writeFileSync(file, `#!/bin/bash\n${body}\n`);
  chmodSync(file, 0o755);
}

// Build a temporary tree and run the gate in it. Options: missingTool, missingTarget,
// rustupFails, missingPerlModule, localPerlModules, perl5lib, missingPython, workflow.
function runGate(opts = {}) {
  const root = mkdtempSync(join(tmpdir(), "gate-prereq-"));
  const bin = join(root, "bin");
  mkdirSync(bin);
  mkdirSync(join(root, "tools"));
  copyFileSync(GATE, join(root, "tools", "gate.sh"));
  // Use real grep so the workflow pin checks run inside the isolated PATH.
  copyFileSync(GREP.stdout.trim(), join(bin, "grep"));
  for (const tool of TOOLS) {
    if (tool === opts.missingTool) continue;
    stub(bin, tool, "exit 0");
  }
  if (opts.missingTool !== "cargo") {
    stub(
      bin,
      "cargo",
      'if [ "$2" = "--version" ] && { [ "$1" = fmt ] || [ "$1" = clippy ]; }; then exit 0; fi\n' +
        "echo 'unexpected cargo invocation'\nexit 73",
    );
  }
  const installed = TARGETS.filter((t) => t !== opts.missingTarget).join("\n");
  if (opts.missingTool !== "rustup") {
    stub(bin, "rustup", opts.rustupFails ? "exit 9" : `printf '${installed}\n'`);
  }
  if (opts.missingTool !== "perl") {
    stub(
      bin,
      "perl",
      opts.missingPerlModule
        ? `case "$*" in *-M${opts.missingPerlModule}*) exit 2;; esac\nexit 0`
        : opts.localPerlModules
          ? '[ "${PERL5LIB-}" = "$GATE_EXPECTED_PERL5LIB" ]'
          : "exit 0",
    );
  }
  if (opts.missingTool !== "python3") {
    stub(bin, "python3", opts.missingPython ? "exit 2" : "exit 0");
  }
  if (opts.workflow !== undefined) {
    mkdirSync(join(root, ".github", "workflows"), { recursive: true });
    writeFileSync(join(root, ".github", "workflows", "ci.yml"), opts.workflow);
  }
  const r = spawnSync("/bin/bash", [join(root, "tools", "gate.sh")], {
    env: {
      HOME: root,
      PATH: bin,
      ...(opts.perl5lib !== undefined ? { PERL5LIB: opts.perl5lib } : {}),
      GATE_EXPECTED_PERL5LIB: `${root}/perl5/lib/perl5${opts.perl5lib ? `:${opts.perl5lib}` : ""}`,
    },
    encoding: "utf8",
  });
  return { status: r.status, out: `${r.stdout}${r.stderr}` };
}

function assertRefused(r, message) {
  assert.equal(r.status, 1);
  assert.ok(r.out.includes(`gate: ERROR: ${message}`), r.out);
  assert.ok(!r.out.includes("SKIPPED"), r.out);
  assert.ok(!r.out.includes("GATE GREEN"), r.out);
  assert.ok(!r.out.includes("unexpected cargo invocation"), r.out);
}

for (const tool of TOOLS) {
  test(`missing tool ${tool}`, () => {
    assertRefused(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target}`, () => {
    assertRefused(
      runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}

test("failing rustup", () => {
  assertRefused(runGate({ rustupFails: true }), "cannot list installed Rust targets");
});

for (const mod of ["FFI::Platypus", "Test2::V0"]) {
  test(`missing Perl module ${mod}`, () => {
    assertRefused(runGate({ missingPerlModule: mod }), `required Perl module ${mod} is missing`);
  });
}

test("missing Python module pytest", () => {
  assertRefused(runGate({ missingPython: true }), "required Python module pytest is missing");
});

test("unpinned workflow action fails", () => {
  const r = runGate({ workflow: "steps:\n  - uses: actions/checkout@v4\n" });
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes("not pinned by full commit hash"), r.out);
  assert.ok(!r.out.includes("GATE GREEN"), r.out);
});

test("pinned workflow action passes the pin step", () => {
  const r = runGate({ workflow: `steps:\n  - uses: actions/checkout@${SHA} # v4\n` });
  assert.ok(!r.out.includes("not pinned"), r.out);
  assert.ok(r.out.includes("== workflow actions are pinned by full commit hash"), r.out);
  assert.equal(r.status, 73, r.out); // the stub cargo stops the gate right after the pin step
});

for (const perl5lib of [undefined, "", "/extra/perl/lib:/another/perl/lib"]) {
  test(`local Perl modules with PERL5LIB ${JSON.stringify(perl5lib)}`, () => {
    // Given local Perl modules, when prerequisites run, then the local and inherited paths are ready.
    const r = runGate({ localPerlModules: true, perl5lib });
    assert.equal(r.status, 73, r.out);
    assert.ok(r.out.includes("unexpected cargo invocation"), r.out);
    assert.ok(!r.out.includes("required Perl module"), r.out);
  });
}
