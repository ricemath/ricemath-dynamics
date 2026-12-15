import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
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

await test("functions.json is current and holds 38 functions", () => {
  const r = run(scratch(), "functions-json", "--check");
  assert.ok(r.ok, r.out);
  const json = JSON.parse(readFileSync(join(repo, "excel/generated/functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(json.functions.length, 38);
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
  const ids = [...map.matchAll(/^\s+(\w+): f\.\w+,$/gm)].map((m) => m[1]);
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
