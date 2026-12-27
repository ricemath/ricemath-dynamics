// Regression tests for the prerequisite block, the workflow pin step and the release-file
// step of tools/gate.sh. Each case runs a copy of the gate in a temporary tree with a bin
// folder of stub tools.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

const GATE = resolve("tools/gate.sh");
const WHEELS = resolve(".github/workflows/wheels.yml");
const TOOLS = [
  "c++", "cargo", "cc", "clang-tidy", "cobc", "cppcheck", "dotnet", "g++", "gcc", "gfortran", "go", "gofumpt", "goimports",
  "golangci-lint", "java", "javac", "javadoc", "nm", "node", "perl", "perlcritic", "perltidy", "podchecker", "prove",
  "python3", "R", "ruff", "Rscript", "rustup", "staticcheck", "tsc",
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
        // A valid package list for the crates.io package step (it runs after the release files).
        "if [ \"$1\" = package ]; then printf 'Cargo.toml\\nREADME.md\\nLICENSE-MIT\\nLICENSE-APACHE\\nsrc/lib.rs\\n'; exit 0; fi\n" +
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
  // The wheels.yml step of the gate reads this file with real python3.
  mkdirSync(join(root, ".github", "workflows"), { recursive: true });
  copyFileSync(WHEELS, join(root, ".github", "workflows", "wheels.yml"));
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
    // The unpack-and-test step needs a real cargo; the stub cargo cannot make a .crate, so skip it.
    "  IFS= read -r -d '' script || true",
    '  case "$script" in *"Packs the crate, unpacks it"*) exit 0;; esac',
    `  printf '%s\\n' "$script" | ${REAL_PYTHON} "$@"; exit $?`,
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

const CI = readFileSync(".github/workflows/ci.yml", "utf8");
const IMAGE = "ghcr.io/ricemath/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046";

test("ci workflow runs the gate in the shared image", () => {
  // Given ci.yml, when it is read, then the gate job runs in the image pinned by digest, and the workflow name, triggers and concurrency are kept.
  assert.match(CI, /^name: gate$/m);
  assert.match(CI, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n/m);
  assert.match(CI, /^permissions:\n  contents: read$/m);
  assert.match(CI, /^  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: /m);
  assert.ok(CI.includes(`image: ${IMAGE}`), CI);
  assert.match(CI, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(CI, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(CI, /nice -n 10 tools\/gate\.sh/);
  const r = runGate({ workflow: CI });
  assert.equal(r.status, 73, r.out);
  assert.ok(r.out.includes("== workflow actions are pinned by full commit hash"), r.out);
  assert.ok(!r.out.includes("not pinned"), r.out);
});

test("ci gate job uses the image by digest, not by tag", () => {
  // Given the gate job of ci.yml, when it is read, then the image is a sha256 digest and has no mutable tag.
  const image = CI.match(/^      image: (\S+)$/m);
  assert.ok(image, "no container image in ci.yml");
  assert.match(image[1], /^ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/);
  assert.equal(image[1], IMAGE);
  assert.equal(CI.match(/ricemath-gate/g)?.length, 1, "the image must appear once");
});

test("ci checkout has fetch-depth 0 and the safe.directory line runs before the gate", () => {
  // Given the gate job of ci.yml, when it is read, then the checkout keeps full history and safe.directory is set before the gate steps.
  const checkout = CI.indexOf("      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n        with:\n          fetch-depth: 0\n");
  assert.ok(checkout >= 0, "checkout with fetch-depth 0 not found");
  const safe = CI.indexOf('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n');
  assert.ok(safe > checkout, "safe.directory line missing or before checkout");
  const setup = CI.indexOf("bash .github/workflows/gate-setup.sh");
  assert.ok(setup > safe, "gate-setup.sh must run after safe.directory");
  assert.ok(CI.indexOf("nice -n 10 tools/gate.sh") > setup, "gate must run last");
});

test("ci gate job installs no tool or language", () => {
  // Given the gate job of ci.yml, when it is read, then no step installs a tool, a toolchain or a language.
  assert.ok(!/rustup (toolchain|target) install/.test(CI), "rustup install in ci.yml");
  assert.ok(!/setup-(node|go|python)@/.test(CI), "language setup action in ci.yml");
  assert.ok(!/apt-get|pip |npm install|go install/.test(CI), "tool installation in ci.yml");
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

// The crates.io package step: its text is taken from tools/gate.sh and run in a temporary folder
// with a stub cargo that prints a file list.
const PACKAGE_STEP = (() => {
  const text = readFileSync(GATE, "utf8");
  const start = text.indexOf('step "crates.io package: file list and size"');
  const end = text.indexOf("\nPY\n", start);
  assert.ok(start >= 0 && end > start, "tools/gate.sh has no crates.io package step");
  return text.slice(start, end + 4);
})();
const CARGO_DIR = spawnSync("/bin/bash", ["-c", 'PATH="$HOME/.cargo/bin:$PATH" command -v cargo'], {
  encoding: "utf8",
}).stdout.trim();
assert.ok(CARGO_DIR.startsWith("/"), "crates.io package tests need cargo");
const REPO_LIST = (() => {
  const r = spawnSync(CARGO_DIR, ["package", "--list", "--allow-dirty", "--offline"], { encoding: "utf8" });
  assert.equal(r.status, 0, r.stderr);
  return r.stdout;
})();

function runPackageStep(list, cargoStatus = 0) {
  const root = mkdtempSync(join(tmpdir(), "gate-package-"));
  const bin = join(root, "bin");
  mkdirSync(bin);
  writeFileSync(join(root, "list.txt"), list);
  stub(bin, "cargo", `cat '${join(root, "list.txt")}'\nexit ${cargoStatus}`);
  const script = [
    "set -euo pipefail",
    "step() { printf '\\n== %s\\n' \"$*\"; }",
    "fail() { printf 'gate: ERROR: %s\\n' \"$*\" >&2; exit 1; }",
    PACKAGE_STEP,
  ].join("\n");
  const r = spawnSync("/bin/bash", ["-c", script], {
    cwd: root,
    env: { PATH: `${bin}:${dirname(REAL_PYTHON)}:/usr/bin:/bin` },
    encoding: "utf8",
  });
  return { status: r.status, out: `${r.stdout}${r.stderr}` };
}

test("crates.io package step passes the list of this repository", () => {
  // Given the cargo package list of this repository, when the step runs, then it passes and prints the count and size.
  const r = runPackageStep(REPO_LIST);
  assert.equal(r.status, 0, r.out);
  assert.match(r.out, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test("crates.io package step fails on an extra path", () => {
  // Given a list with tools/gate.sh, when the step runs, then it fails and names the path.
  const r = runPackageStep(`${REPO_LIST}tools/gate.sh\n`);
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes("not allowed: tools/gate.sh"), r.out);
  assert.ok(r.out.includes("gate: ERROR: crates.io package: file list and size"), r.out);
});

test("crates.io package step fails without LICENSE-MIT", () => {
  // Given a list without LICENSE-MIT, when the step runs, then it fails and names the file.
  const list = REPO_LIST.split("\n").filter((line) => line !== "LICENSE-MIT").join("\n");
  const r = runPackageStep(list);
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes("lacks a required file: LICENSE-MIT"), r.out);
});

test("crates.io package step fails when cargo fails", () => {
  // Given a cargo stub that exits 1, when the step runs, then it fails.
  const r = runPackageStep(REPO_LIST, 1);
  assert.equal(r.status, 1, r.out);
  assert.ok(r.out.includes("cargo package --list failed"), r.out);
});

function assertReleaseWorkflow(text) {
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.ok(!text.includes("secrets."), "release.yml must not reference a stored secret");
  assert.equal(text.match(/id-token: write/g)?.length, 1, "id-token: write must appear exactly once");
  const publish = text.slice(text.indexOf("\n  publish-crate:\n"));
  const check = text.slice(text.indexOf("\n  check:\n"), text.indexOf("\n  publish-crate:\n"));
  assert.ok(check.length > 0 && publish.length > 0, text);
  assert.ok(!check.includes("id-token"), "check job must not request an OIDC token");
  assert.ok(!check.includes("tools/gate.sh"), "check job must not run tools/gate.sh");
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write$/m);
  assert.match(text, /^  LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-dynamics$/m);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(publish, /^        id: exists$/m);
  assert.match(publish, /echo "found=true" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /echo "found=false" >> "\$GITHUB_OUTPUT"/);
  assert.match(publish, /^        id: auth$/m);
  assert.equal(text.match(/steps\.auth\.outputs\.token/g)?.length, 1, "the token must come from one step");
  assert.equal(text.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1, "CARGO_REGISTRY_TOKEN must appear once");
  const steps = publish.split(/^      - /m).slice(1);
  const publishSteps = steps.filter((step) => step.startsWith("run: cargo publish --locked\n"));
  assert.equal(publishSteps.length, 1, "publish-crate must have exactly one cargo publish step");
  const publishStep = publishSteps[0];
  assert.match(publishStep, /^        if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publishStep, /^        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}$/m);
  assert.match(check, /cargo fetch --locked/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  const uses = text.split("\n").filter((line) => /^\s*(- )?uses:/.test(line));
  assert.ok(uses.length >= 4, text);
  for (const line of uses) assert.match(line, /@[0-9a-f]{40} # (v\S+|stable)$/);
}

test("release workflow publishes by trusted publishing after the check", () => {
  // Given release.yml, when checked, then it has no stored secret, the OIDC token is only in publish-crate, and the check job does not run the gate.
  assertReleaseWorkflow(readFileSync(".github/workflows/release.yml", "utf8"));
});

test("release workflow rejects a stored secret token", () => {
  // Given a stored secret token added to the check job, when checked, then the workflow is rejected.
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  assertReleaseWorkflow(text);
  const mutated = text.replace(
    "      - run: cargo package --locked\n",
    "      - run: cargo package --locked\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n",
  );
  assert.notEqual(mutated, text);
  assert.throws(() => assertReleaseWorkflow(mutated), /stored secret/);
});

test("release workflow rejects id-token in the check job", () => {
  // Given id-token: write moved from publish-crate to the check job, when checked, then the workflow is rejected.
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  assertReleaseWorkflow(text);
  const mutated = text
    .replace("      contents: read\n      id-token: write\n", "      contents: read\n")
    .replace("  check:\n    runs-on: ubuntu-24.04\n", "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n");
  assert.notEqual(mutated, text);
  assert.throws(() => assertReleaseWorkflow(mutated));
});

test("release workflow rejects a publish job without the crates-io environment", () => {
  // Given publish-crate without its environment, when checked, then the workflow is rejected.
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  assertReleaseWorkflow(text);
  const mutated = text.replace("    environment: crates-io\n", "");
  assert.notEqual(mutated, text);
  assert.throws(() => assertReleaseWorkflow(mutated));
});

test("release workflow rejects a check job that runs the gate", () => {
  // Given a check job step that runs tools/gate.sh, when checked, then the workflow is rejected.
  const text = readFileSync(".github/workflows/release.yml", "utf8");
  assertReleaseWorkflow(text);
  const mutated = text.replace(
    "      - run: cargo package --locked\n",
    "      - run: cargo package --locked\n      - run: nice -n 10 tools/gate.sh\n",
  );
  assert.notEqual(mutated, text);
  assert.throws(() => assertReleaseWorkflow(mutated), /tools\/gate\.sh/);
});

test("gate setup installs every tool that the gate requires", () => {
  // Given the tool list of tools/gate.sh, when gate-setup.sh is read, then each tool is installed there or is in the runner image.
  const setup = readFileSync(".github/workflows/gate-setup.sh", "utf8");
  const gate = readFileSync(GATE, "utf8");
  const list = gate.match(/^for tool in ([^;]+); do$/m);
  assert.ok(list, "tool list not found in tools/gate.sh");
  const tools = [...list[1].split(/\s+/), "maturin"];
  const provided = {
    cc: "build-essential", "c++": "build-essential", "g++": "build-essential",
    gcc: "build-essential", cobc: "gnucobol", gfortran: "gfortran", nm: "binutils", "clang-tidy": "clang-tidy", cppcheck: "cppcheck",
    perltidy: "perltidy", perlcritic: "libperl-critic-perl", gofumpt: "gofumpt@v", goimports: "goimports@v",
    staticcheck: "staticcheck@v", "golangci-lint": "golangci-lint@v", ruff: "ruff==", tsc: "typescript@",
    maturin: "maturin==", prove: "perl", podchecker: "perl", R: "r-base", Rscript: "r-base",
    java: "openjdk-22-jdk-headless", javac: "openjdk-22-jdk-headless", javadoc: "openjdk-22-jdk-headless",
    dotnet: "dotnet-sdk-10.0", cargo: "", rustup: "", go: "", node: "", perl: "", python3: "",
  };
  for (const tool of tools) {
    assert.ok(tool in provided, `tool ${tool} has no entry in the setup test`);
    assert.ok(setup.includes(provided[tool]), `gate-setup.sh does not install ${tool}`);
  }
});

test("gate setup fetches every Cargo.lock and installs the venv module", () => {
  // Given python/pyo3/Cargo.lock, when gate-setup.sh is read, then it runs cargo fetch per lock file and installs python3-venv.
  const setup = readFileSync(".github/workflows/gate-setup.sh", "utf8");
  assert.match(setup, /find \. -name Cargo\.lock/);
  assert.match(setup, /cargo fetch --locked --manifest-path/);
  assert.ok(setup.includes("python3-venv"), "python3-venv is not installed");
});
