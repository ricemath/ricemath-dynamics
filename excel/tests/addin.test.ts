import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const repo = join(import.meta.dirname, "../..");
const tool = join(repo, "excel/tools/addin.mjs");

/** A copy of the add-in files under a temporary root. */
function scratch(): string {
  const root = mkdtempSync(join(tmpdir(), "addin-"));
  for (const p of ["src", "generated", "manifest.xml", "package.json"]) {
    cpSync(join(repo, "excel", p), join(root, "excel", p), { recursive: true });
  }
  return root;
}

function run(root: string, ...args: string[]): { ok: boolean; out: string } {
  const r = spawnSync("node", [tool, ...args, "--root", root], { encoding: "utf8" });
  return { ok: r.status === 0, out: r.stdout + r.stderr };
}

function edit(file: string, from: string, to: string): void {
  const text = readFileSync(file, "utf8");
  assert.ok(text.includes(from), `${from} not found`);
  writeFileSync(file, text.replace(from, to));
}

await test("functions.json is current and holds 51 functions", () => {
  const r = run(scratch(), "functions-json", "--check");
  assert.ok(r.ok, r.out);
  const json = JSON.parse(readFileSync(join(repo, "excel/generated/functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(json.functions.length, 51);
});

await test("one changed @param text fails --check and names the function", () => {
  const root = scratch();
  edit(
    join(root, "excel/src/functions.ts"),
    "@param zeta Damping ratio, dimensionless, 0 or more.",
    "@param zeta Changed text.",
  );
  const r = run(root, "functions-json", "--check");
  assert.ok(!r.ok);
  assert.match(r.out, /FREE/);
});

await test("a @param without text fails and names the function", () => {
  const root = scratch();
  edit(join(root, "excel/src/functions.ts"), "@param t Time in seconds, 0 or more.", "@param t");
  const r = run(root, "functions-json");
  assert.ok(!r.ok);
  assert.match(r.out, /FREE/);
});

await test("check-manifest passes, and fails on a wrong namespace, a missing resource, a bad version", () => {
  assert.ok(run(scratch(), "check-manifest").ok);
  const ns = scratch();
  edit(join(ns, "excel/manifest.xml"), 'DefaultValue="DYNAMICS"', 'DefaultValue="OTHER"');
  assert.match(run(ns, "check-manifest").out, /namespace/);
  const res = scratch();
  edit(join(res, "excel/manifest.xml"), "src/register.js", "src/missing.js");
  assert.match(run(res, "check-manifest").out, /missing\.js/);
  const ver = scratch();
  edit(join(ver, "excel/manifest.xml"), "<Version>0.1.0.0", "<Version>0.2.0.0");
  assert.match(run(ver, "check-manifest").out, /Version/);
});

await test("the map of register.ts holds every id of functions.json and no other", () => {
  const json = JSON.parse(readFileSync(join(repo, "excel/generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(join(repo, "excel/src/register.ts"), "utf8");
  const map = /FUNCTIONS = \{([\s\S]*?)\} as const/.exec(source)?.[1] ?? "";
  const ids = [...map.matchAll(/^\s+(\w+): [fu]\.\w+,$/gm)].map((m) => m[1]);
  assert.deepEqual(ids.sort(), json.functions.map((f) => f.id).sort());
});

await test("manifest rejects malformed XML and unresolved resource references", () => {
  for (const [from, to] of [
    ["</OfficeApp>", "</OfficeApp><"],
    ['resid="Functions.Page.Url"', 'resid="Missing.Page.Url"'],
    ['<bt:Url id="Functions.Script.Url"', '<bt:Url broken id="Functions.Script.Url"'],
  ]) {
    const root = scratch();
    edit(join(root, "excel/manifest.xml"), from ?? "", to ?? "");
    const r = run(root, "check-manifest");
    assert.ok(!r.ok, `accepted ${String(to)}: ${r.out}`);
  }
});

await test("metadata rejects duplicate parameter descriptions and omits reserved ABI members", () => {
  const root = scratch();
  const file = join(root, "excel/src/functions.ts");
  edit(file, "@param t Time in seconds, 0 or more.", "@param u0 Duplicate parameter text.");
  assert.equal(run(root, "functions-json").ok, false);
  const reserved = scratch();
  const source = join(reserved, "excel/src/functions.ts");
  edit(
    source,
    "Free vibration of a single-degree-of-freedom oscillator with initial state.",
    "Reserved ABI member.",
  );
  assert.ok(run(reserved, "functions-json").ok);
  const json = JSON.parse(
    readFileSync(join(reserved, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  assert.ok(!json.functions.some((f) => f.id === "FREE"));
});

await test("build preserves layout, copies assets and fails when the wasm module is absent", () => {
  const root = scratch(),
    out = join(root, "dist");
  cpSync(join(repo, "excel/tsconfig.json"), join(root, "excel/tsconfig.json"));
  cpSync(join(repo, "wasm/js"), join(root, "wasm/js"), { recursive: true });
  const missing = run(root, "build", out);
  assert.ok(!missing.ok, missing.out);
  assert.match(missing.out, /required module .*wasm is not built/);
  mkdirSync(join(root, "target/wasm"), { recursive: true });
  // The build copies opaque bytes; executing wasm is covered by the replay tests.
  const module = "ricemath_dynamics_wasm.wasm";
  cpSync(join(repo, "wasm/js/dynamics.js"), join(root, "target/wasm", module));
  const built = run(root, "build", out);
  assert.ok(built.ok, built.out);
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/dynamics.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
    `excel/src/${module}`,
  ])
    assert.ok(readFileSync(join(out, file)).length);
  assert.match(readFileSync(join(out, "excel/src/register.js"), "utf8"), /from "\.\/engine\.js"/);
});
