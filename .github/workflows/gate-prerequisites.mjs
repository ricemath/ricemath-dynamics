// Regression tests for the prerequisite block, the workflow pin step and the release-file
// step of tools/gate.sh. Each case runs a copy of the gate in a temporary tree with a bin
// folder of stub tools.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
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
const REAL_PYTHON = spawnSync("/bin/bash", ["-c", "command -v python3"], { encoding: "utf8" }).stdout.trim();
assert.ok(REAL_PYTHON.startsWith("/"), "release-file tests need python3");

function stub(bin, name, body) {
  const file = join(bin, name);
  writeFileSync(file, `#!/bin/bash\n${body}\n`);
  chmodSync(file, 0o755);
}

// Build a temporary tree and run the gate in it. Options: missingTool, missingTarget,
// rustupFails, missingPerlModule, localPerlModules, perl5lib, missingPython, workflow,
// pythonBody, citation, zenodo. pythonBody replaces the python3 stub. A release-file case
// points that stub at real python3 only for `python3 -I -` and supplies both metadata files.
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
    stub(bin, "python3", opts.pythonBody ?? (opts.missingPython ? "exit 2" : "exit 0"));
  }
  if (opts.workflow !== undefined) {
    mkdirSync(join(root, ".github", "workflows"), { recursive: true });
    writeFileSync(join(root, ".github", "workflows", "ci.yml"), opts.workflow);
  }
  if (opts.citation !== undefined) writeFileSync(join(root, "CITATION.cff"), opts.citation);
  if (opts.zenodo !== undefined) writeFileSync(join(root, ".zenodo.json"), opts.zenodo);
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

function releasePythonBody() {
  // The isolated gate stubs every tool. This stub runs the real interpreter only for the
  // release-file heredoc (`python3 -I -`) and leaves the later python steps as no-ops.
  return [
    'if [ "${1-}" = "-I" ] && [ "${2-}" = "-" ]; then',
    `  exec ${REAL_PYTHON} "$@"`,
    "fi",
    "exit 0",
  ].join("\n");
}

function runRelease(citation, zenodo) {
  return runGate({ pythonBody: releasePythonBody(), citation, zenodo });
}

function assertReleaseFailed(r, needle) {
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes("== release files: CITATION.cff and .zenodo.json"), r.out);
  assert.ok(r.out.includes(needle), r.out);
  assert.ok(r.out.includes("gate: ERROR: release files:"), r.out);
  assert.ok(!r.out.includes("GATE GREEN"), r.out);
  assert.ok(!r.out.includes("unexpected cargo invocation"), r.out);
}

function assertReleasePassed(r) {
  assert.equal(r.status, 73, r.out);
  assert.ok(r.out.includes("== release files: CITATION.cff and .zenodo.json"), r.out);
  assert.ok(r.out.includes("unexpected cargo invocation"), r.out);
  assert.ok(!r.out.includes("gate: ERROR: release files"), r.out);
  assert.ok(!r.out.includes("GATE GREEN"), r.out);
}

const REAL_CITATION = readFileSync("CITATION.cff", "utf8");
const REAL_ZENODO = readFileSync(".zenodo.json", "utf8");

test("real release files pass", () => {
  // Given the real CITATION.cff and .zenodo.json, when the release-files step runs, then it passes.
  assertReleasePassed(runRelease(REAL_CITATION, REAL_ZENODO));
});

test("filled doi in .zenodo.json fails the release-files step", () => {
  // Given a copy whose .zenodo.json doi is filled, when the release-files step runs, then it fails.
  const zenodo = REAL_ZENODO.replace('"doi": ""', '"doi": "FILLED"');
  assert.notEqual(zenodo, REAL_ZENODO);
  assertReleaseFailed(runRelease(REAL_CITATION, zenodo), ".zenodo.json doi must be an empty string");
});

test("filled doi in CITATION.cff fails the release-files step", () => {
  // Given a copy whose CITATION.cff doi is filled, when the release-files step runs, then it fails.
  const citation = `${REAL_CITATION.replace(/\s*$/, "")}\ndoi: "FILLED"\n`;
  assertReleaseFailed(runRelease(citation, REAL_ZENODO), "doi is not empty");
});

test("empty doi in CITATION.cff passes the release-files step", () => {
  // Given a CITATION.cff doi of "", when the release-files step runs, then the owner field stays empty and the step passes.
  const citation = `${REAL_CITATION.replace(/\s*$/, "")}\ndoi: ""\n`;
  assertReleasePassed(runRelease(citation, REAL_ZENODO));
});

test("filled date-released in CITATION.cff fails the release-files step", () => {
  // Given a filled date-released, when the release-files step runs, then the step fails.
  const citation = `${REAL_CITATION.replace(/\s*$/, "")}\ndate-released: "FILLED"\n`;
  assertReleaseFailed(runRelease(citation, REAL_ZENODO), "date-released is not empty");
});

test("filled orcid in CITATION.cff fails the release-files step", () => {
  // Given a filled author orcid, when the release-files step runs, then the step fails.
  const citation = REAL_CITATION.replace(
    'given-names: "Kevin J."',
    'given-names: "Kevin J."\n    orcid: "FILLED"',
  );
  assert.notEqual(citation, REAL_CITATION);
  assertReleaseFailed(runRelease(citation, REAL_ZENODO), "orcid is not empty");
});

test("filled publication_date in .zenodo.json fails the release-files step", () => {
  // Given a filled publication_date, when the release-files step runs, then the step fails.
  const zenodo = REAL_ZENODO.replace('"publication_date": ""', '"publication_date": "FILLED"');
  assert.notEqual(zenodo, REAL_ZENODO);
  assertReleaseFailed(
    runRelease(REAL_CITATION, zenodo),
    ".zenodo.json publication_date must be an empty string",
  );
});

test("filled creator orcid in .zenodo.json fails the release-files step", () => {
  // Given a filled creator orcid, when the release-files step runs, then the step fails.
  const zenodo = REAL_ZENODO.replace('"orcid": ""', '"orcid": "FILLED"');
  assert.notEqual(zenodo, REAL_ZENODO);
  assertReleaseFailed(
    runRelease(REAL_CITATION, zenodo),
    ".zenodo.json creators[0] orcid must be an empty string",
  );
});

test("mismatched release title fails the release-files step", () => {
  // Given a .zenodo.json title that differs from CITATION.cff, when the release-files step runs, then the step fails.
  const zenodo = REAL_ZENODO.replace('"title": "ricemath-dynamics"', '"title": "other-title"');
  assert.notEqual(zenodo, REAL_ZENODO);
  assertReleaseFailed(
    runRelease(REAL_CITATION, zenodo),
    ".zenodo.json title does not equal the title of CITATION.cff",
  );
});

test("ci workflow runs the gate and pins each action", () => {
  // Given ci.yml, when it is read, then push and pull_request run setup, the prerequisite test and the gate, and each uses line is a 40-character pin.
  const text = readFileSync(".github/workflows/ci.yml", "utf8");
  assert.match(text, /^name: gate$/m);
  assert.match(text, /^on: \[push, pull_request\]$/m);
  assert.match(text, /^permissions:\n  contents: read$/m);
  assert.match(text, /^    runs-on: ubuntu-24\.04$/m);
  assert.match(text, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n/);
  assert.match(text, /rustup default 1\.100\.1\n/);
  assert.match(text, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(text, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(text, /nice -n 10 tools\/gate\.sh/);
  const uses = text.split("\n").filter((line) => /^\s*(- )?uses:/.test(line));
  assert.deepEqual(uses, [
    "      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
    "      - uses: actions/setup-node@49933ea5288caeca8642d1e84afbd3f7d6820020 # v4.4.0",
    "      - uses: actions/setup-go@0a12ed9d6a96ab950c8f026ed9f722fe0da7ef32 # v5.0.2",
  ]);
  const r = runGate({ workflow: text });
  assert.equal(r.status, 73, r.out);
  assert.ok(r.out.includes("== workflow actions are pinned by full commit hash"), r.out);
  assert.ok(!r.out.includes("not pinned"), r.out);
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
