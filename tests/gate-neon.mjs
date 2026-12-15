// Check ARM64 gate dispatch with stub tools. No cross build is needed.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const start = gate.indexOf('step "cargo clippy for aarch64');
const end = gate.indexOf('step "cargo test --no-default-features', start);
assert.ok(start >= 0 && end > start);
const block = gate.slice(start, end);

function run({ target = true, emulator = true, compiler = true, clippy = 0 } = {}) {
  const script = `
set -euo pipefail
J="-j 2"
step() { :; }
rustup() { ${target ? "echo aarch64-unknown-linux-gnu" : ":"}; }
command() {
  case "$*" in
    '-v qemu-aarch64') return ${emulator ? 0 : 1} ;;
    '-v aarch64-linux-gnu-gcc') return ${compiler ? 0 : 1} ;;
    *) builtin command "$@" ;;
  esac
}
cargo() {
  echo "cargo $*"
  if [ "$1" = clippy ]; then return ${clippy}; fi
  echo "linker=$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER"
  echo "runner=$CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER"
}
${block}
echo 'GATE GREEN'
`;
  return spawnSync("bash", ["-c", script], { encoding: "utf8", timeout: 5000 });
}

for (const missing of ["target", "emulator", "compiler"]) {
  test(`missing ARM64 ${missing} prints one skip and continues`, () => {
    // Given a missing prerequisite, when the ARM64 gate runs, then it skips once and continues.
    const result = run({ [missing]: false });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout.match(/^SKIPPED:/gm)?.length, 1, result.stdout);
    assert.ok(result.stdout.endsWith("GATE GREEN\n"), result.stdout);
    assert.ok(!result.stdout.includes("cargo test"), result.stdout);
    assert.equal(result.stdout.includes("cargo clippy"), missing !== "target");
  });
}

test("ARM64 tools run clippy and batch tests through QEMU", () => {
  // Given the cross tools, when the gate runs, then it lints and tests the SIMD batch API.
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.ok(!result.stdout.includes("SKIPPED"), result.stdout);
  assert.ok(result.stdout.includes("--all-targets --features simd --target aarch64-unknown-linux-gnu"));
  assert.ok(result.stdout.includes("--target aarch64-unknown-linux-gnu --test batch"));
  assert.ok(result.stdout.includes("linker=aarch64-linux-gnu-gcc"));
  assert.ok(result.stdout.includes("runner=qemu-aarch64 -L /usr/aarch64-linux-gnu"));
});

test("ARM64 lint failures stop the gate", () => {
  const result = run({ clippy: 7 });
  assert.equal(result.status, 7, result.stderr);
  assert.ok(!result.stdout.includes("cargo test"));
  assert.ok(!result.stdout.includes("GATE GREEN"));
});
