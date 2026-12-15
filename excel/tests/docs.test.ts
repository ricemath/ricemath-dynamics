import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const repo = join(import.meta.dirname, "../..");
const marker = "<!-- expected output of excel/examples/example.ts -->";
const wasm = process.env.RICEMATH_DYNAMICS_WASM;

function read(path: string): string {
  return readFileSync(join(repo, path), "utf8");
}

const doc = read("docs/excel.md");

/** The text of the first fenced block with the given language after the marker. */
function blockAfterMarker(language: string): string {
  const from = doc.indexOf(marker);
  assert.ok(from >= 0, "the marker line is missing in docs/excel.md");
  const open = `\`\`\`${language}\n`;
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `no ${language} block after the marker`);
  const end = doc.indexOf("\n```", start + open.length);
  assert.ok(end >= 0, `the ${language} block is not closed`);
  return doc.slice(start + open.length, end + 1);
}

await test("the example output equals the text block after the marker", () => {
  assert.ok(wasm, "RICEMATH_DYNAMICS_WASM is not set");
  const run = spawnSync(
    "node",
    ["--experimental-strip-types", join(repo, "excel/examples/example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const actual = run.stdout.split("\n");
  const expected = blockAfterMarker("text").split("\n");
  assert.equal(actual.length, expected.length, "the number of output lines differs");
  actual.forEach((line, i) => {
    assert.equal(expected[i], line, `docs/excel.md output line ${String(i + 1)} differs`);
  });
});

await test("the ts block equals excel/examples/example.ts", () => {
  const source = read("excel/examples/example.ts").split("\n");
  const shown = blockAfterMarker("ts").split("\n");
  assert.equal(shown.length, source.length, "the number of source lines differs");
  source.forEach((line, i) => {
    assert.equal(shown[i], line, `docs/excel.md source line ${String(i + 1)} differs`);
  });
});

await test("the document names every function id of functions.json", () => {
  const json = JSON.parse(read("excel/generated/functions.json")) as {
    functions: { id: string }[];
  };
  assert.ok(json.functions.length > 0);
  for (const f of json.functions) {
    assert.ok(doc.includes(`DYNAMICS.${f.id}\``), `docs/excel.md does not name ${f.id}`);
  }
});

await test("the document has its sections, the owner-step mark and no TODO", () => {
  for (const title of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.match(doc, new RegExp(`^## ${title}$`, "m"), `section ${title} is missing`);
  }
  assert.match(doc, /owner steps/);
  assert.ok(!doc.includes("TODO"));
});
