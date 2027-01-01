/* Given the C header, when each function is looked up among the custom functions, then the test fails and names the missing one. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

// Names of the C header that have no custom function, each with its reason.
const EXCEPTIONS: Record<string, string> = {
  sdof_new: "each custom function takes omega and zeta as the system, so there is no constructor",
  error_kind: "a helper of the C error record: a cell shows the error text instead",
  ...Object.fromEntries(
    ["rayleigh_ratio_batch", "cqc_correlation_batch"].flatMap((base) =>
      ["", "_ratio", "_i64"].map((suffix) => [
        base + suffix,
        "the forms of this language come with its own task",
      ]),
    ),
  ),
};
const ALIASES: Record<string, string> = { free_response: "FREE", central_difference: "CENTRAL" };

await test("every function of the C header is a custom function or has a reason", async () => {
  const header = await readFile(
    new URL("../../capi/include/ricemath_dynamics.h", import.meta.url),
    "utf8",
  );
  const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = new Set([...source.matchAll(/@customfunction (\w+)/gu)].map((m) => m[1]));
  const wanted = [...header.matchAll(/^(?:int32_t|size_t)\s+rm_dynamics_(\w+)\(/gmu)]
    .map((m) => m[1] ?? "")
    .filter((name) => !name.endsWith("_f32"));
  assert.ok(wanted.length > 40);
  const missing = wanted.filter(
    (name) => !ids.has(ALIASES[name] ?? name.toUpperCase()) && EXCEPTIONS[name] === undefined,
  );
  assert.deepEqual(
    missing,
    [],
    `functions of the C header that are not in excel/: ${missing.join(", ")}`,
  );
});

await test("worksheet constructor forms have technical coverage reasons", async () => {
  const coverage = await readFile(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  for (const name of ["sdof_new", "sdof_new_propagate", "sdof_new_u"]) {
    const row = coverage.split("\n").find((line) => line.startsWith(`| excel | ${name} |`));
    assert.ok(row !== undefined, name);
    assert.ok(row.includes("takes omega and zeta directly"), name);
    assert.ok(row.includes("standard deviations and correlation directly"), name);
  }
});
