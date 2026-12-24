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

await test("the document has the user-page frame and no internal section", () => {
  const titles = ["Install", "Quick start", "Functions", "Errors", "Number types", "Accuracy"];
  const order = [...titles, "Release notes", "Help", "Technical notes"].map((t) =>
    doc.search(new RegExp(`^## ${t}$`, "m")),
  );
  order.forEach((at, k) => {
    assert.ok(at >= 0, `section ${String(k)} is missing`);
    assert.ok(k === 0 || at > (order[k - 1] ?? 0), `section ${String(k)} is out of order`);
  });
  assert.match(doc, /^# .+\n\n\*\*Languages:\*\* /);
  for (const old of ["Status", "Why this route", "Lint and tests", "How it works"]) {
    assert.doesNotMatch(doc, new RegExp(`^## ${old}$`, "m"), `old section ${old} is present`);
  }
  assert.ok(doc.trimEnd().endsWith("<!-- user-page -->"), "the page must end with the marker");
  assert.ok(
    doc.includes("**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice"),
  );
  assert.ok(!doc.includes("TODO"));
});

const body = doc.split(/^## Technical notes$/m)[0] ?? "";

await test("no banned internal term appears before the technical notes", () => {
  const banned = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
  ];
  for (const word of banned) {
    assert.ok(!body.toLowerCase().includes(word.toLowerCase()), `banned text ${word}`);
  }
});

/** The sections `### ...` of the Functions part, with their text. */
function functionSections(): Map<string, string> {
  const part = body.split(/^## Functions$/m)[1]?.split(/^## Errors$/m)[0] ?? "";
  const out = new Map<string, string>();
  for (const chunk of part.split(/^### /m).slice(1)) {
    const nl = chunk.indexOf("\n");
    out.set(chunk.slice(0, nl), chunk.slice(nl));
  }
  return out;
}

const json = JSON.parse(read("excel/generated/functions.json")) as {
  functions: { id: string }[];
};

await test("every function has its own section with the seven fields", () => {
  const secs = functionSections();
  assert.equal(secs.size, json.functions.length);
  const fields = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];
  for (const f of json.functions) {
    const found = [...secs].filter(([head]) => head.includes(`\`=DYNAMICS.${f.id}\``));
    assert.equal(found.length, 1, `no single section for ${f.id}`);
    const text = found[0]?.[1] ?? "";
    for (const field of fields) {
      assert.ok(text.includes(`**${field}:**`), `${f.id} lacks the field ${field}`);
    }
    assert.ok(
      text.includes("| Name | Type | Unit | Meaning | Limits |"),
      `${f.id} lacks the inputs table`,
    );
    assert.ok(text.includes(`=DYNAMICS.${f.id}(`), `${f.id} lacks an example call`);
  }
});

type Arg = number | number[][];

/** Parse the arguments of a formula: numbers and `{a,b;c,d}` array constants. */
function parseArgs(text: string): Arg[] {
  const args: Arg[] = [];
  let depth = 0;
  let start = 0;
  const push = (end: number): void => {
    const t = text.slice(start, end).trim();
    if (t.startsWith("{")) {
      args.push(
        t
          .slice(1, -1)
          .split(";")
          .map((row) => row.split(",").map(Number)),
      );
    } else {
      args.push(Number(t));
    }
  };
  for (let i = 0; i < text.length; i += 1) {
    const c = text[i];
    if (c === "{") {
      depth += 1;
    } else if (c === "}") {
      depth -= 1;
    } else if (c === "," && depth === 0) {
      push(i);
      start = i + 1;
    }
  }
  push(text.length);
  return args;
}

/** The text of a cell: 12 significant digits, an error as its message, a note as it is. */
function show(v: number | string | Error): string {
  return typeof v === "number" ? v.toPrecision(12) : v instanceof Error ? v.message : v;
}

function camel(id: string): string {
  return id.toLowerCase().replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());
}

await test("every formula line of the page prints the shown text over the wasm module", async () => {
  assert.ok(wasm, "RICEMATH_DYNAMICS_WASM is not set");
  const { load } = await import("../../wasm/js/dynamics.js");
  const { setEngine } = await import("../src/engine.ts");
  const x = (await import("../src/functions.ts")) as unknown as Record<
    string,
    ((...a: Arg[]) => number | (number | string | Error)[][]) | undefined
  >;
  const u = (await import("../src/uncertain.ts")) as unknown as typeof x;
  setEngine(await load(readFileSync(wasm)));
  const re = /^\s*=DYNAMICS\.(\w+)\((.*)\) -> (.*)$/;
  const seen = new Set<string>();
  for (const line of body.split("\n")) {
    const m = re.exec(line);
    if (m === null) {
      continue;
    }
    const [, id = "", argText = "", shown = ""] = m;
    const fn = x[camel(id)] ?? u[camel(id)];
    assert.ok(fn !== undefined, `no function ${id}`);
    let actual: string;
    try {
      const r = fn(...parseArgs(argText));
      actual = (typeof r === "number" ? [[r]] : r)
        .map((row) =>
          row
            .map(show)
            .filter((c) => c !== "")
            .join(" "),
        )
        .join(" ; ");
    } catch (e) {
      actual = (e instanceof Error ? e.message : String(e)).trim();
    }
    assert.equal(shown, actual, `printed text differs for ${line.trim()}`);
    seen.add(id);
  }
  for (const f of json.functions) {
    assert.ok(seen.has(f.id), `no checked example for ${f.id}`);
  }
});
