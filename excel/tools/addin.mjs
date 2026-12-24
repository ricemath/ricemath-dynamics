// Add-in tool: functions.json from the JSDoc, manifest check, and the build. Standard library only.
// Usage: node addin.mjs functions-json [--check] | check-manifest | build <out>   (optional: --root <dir>)
import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";

const args = process.argv.slice(2);
const rootAt = args.indexOf("--root");
const root =
  rootAt >= 0 ? resolve(args.splice(rootAt, 2)[1] ?? ".") : resolve(import.meta.dirname, "../..");
const [command, ...rest] = args;
const excel = join(root, "excel");
const WASM = "ricemath_dynamics_wasm.wasm";
// Files the build writes, relative to the output folder. Manifest URLs must name one of them.
const OUTPUTS = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
  "excel/manifest.xml",
];

function fail(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

function parseBlocks(dir) {
  const out = [];
  const pattern = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\):\s*([^{]+?)\s*\{/g;
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(join(dir, file), "utf8");
    for (const m of text.matchAll(pattern)) {
      const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*\s?/, "").trim());
      const at = lines.findIndex((l) => l.startsWith("@customfunction"));
      if (at < 0 || lines.some((l) => l.includes("Reserved ABI member"))) continue;
      const [id, name = id] = lines[at].split(/\s+/).slice(1);
      const description = lines.slice(0, at).join(" ").trim();
      if (description === "") fail(`${id}: no description`);
      const types = new Map(
        m[3]
          .split(",")
          .map((p) => p.trim())
          .filter(Boolean)
          .map((p) => p.split(/:\s*/)),
      );
      const parameters = [];
      const seen = new Set();
      for (const l of lines.filter((x) => x.startsWith("@param "))) {
        const [, pname, ...words] = l.split(/\s+/);
        if (words.length === 0) fail(`${id}: @param ${pname} has no text`);
        if (seen.has(pname)) fail(`${id}: duplicate @param ${pname}`);
        seen.add(pname);
        const type = types.get(pname);
        if (type === undefined) fail(`${id}: @param ${pname} is not an argument`);
        parameters.push({
          name: pname,
          description: words.join(" "),
          dimensionality: type === "number" ? "scalar" : "matrix",
          type: "number",
        });
      }
      if (parameters.length !== types.size) fail(`${id}: @param count differs from the arguments`);
      const result = {
        type: m[4].includes("Cell") ? "any" : "number",
        dimensionality: m[4] === "number" ? "scalar" : "matrix",
      };
      out.push({ id, name, description, parameters, result });
    }
  }
  return out;
}

function cmdFunctionsJson() {
  const target = join(excel, "generated/functions.json");
  const functions = parseBlocks(join(excel, "src"));
  const text = `${JSON.stringify({ functions }, null, 2)}\n`;
  if (!rest.includes("--check")) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
    return;
  }
  const have = existsSync(target) ? readFileSync(target, "utf8").split("\n") : [];
  const want = text.split("\n");
  for (let i = 0; i < Math.max(have.length, want.length); i++) {
    if (have[i] !== want[i]) {
      const near = want.slice(0, i + 1).findLast((l) => /^ {6}"id"/.test(l)) ?? "";
      fail(
        `functions.json differs at line ${i + 1}, function ${near.replace(/^.*: "|",$/g, "")}` +
          `: have ${JSON.stringify(have[i])}, want ${JSON.stringify(want[i])}`,
      );
    }
  }
  console.log(`functions.json is current: ${String(functions.length)} functions`);
}

function wellFormed(xml) {
  const stack = [],
    ids = new Set(),
    refs = [];
  const body = xml.replace(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>/g, "");
  const token = /<([\/]?)([\w:.-]+)((?:[^<>"']|"[^"<]*"|'[^'<]*')*?)(\/?)>/g;
  let end = 0,
    roots = 0;
  for (const m of body.matchAll(token)) {
    if (body.slice(end, m.index).includes("<")) fail("manifest: malformed XML");
    if (stack.length === 0 && body.slice(end, m.index).trim()) fail("manifest: text outside root");
    end = m.index + m[0].length;
    const attributes = new Set();
    const residue = m[3].replace(
      /\s+([\w:.-]+)\s*=\s*(?:"([^"<]*)"|'([^'<]*)')/g,
      (_, key, a, b) => {
        if (attributes.has(key)) fail(`manifest: duplicate attribute ${key}`);
        attributes.add(key);
        const value = a ?? b;
        if (key === "id") {
          if (ids.has(value)) fail(`manifest: duplicate resource ${value}`);
          ids.add(value);
        }
        if (key === "resid") refs.push(value);
        return "";
      },
    );
    if (residue.trim() || (m[1] && (attributes.size || m[4])))
      fail("manifest: malformed attributes");
    if (m[1]) {
      if (stack.pop() !== m[2]) fail(`manifest: unbalanced tag ${m[2]}`);
    } else {
      if (stack.length === 0) roots++;
      if (!m[4]) stack.push(m[2]);
    }
  }
  if (stack.length || roots !== 1 || body.slice(end).trim()) fail("manifest: malformed XML root");
  for (const ref of refs) if (!ids.has(ref)) fail(`manifest: missing resource ${ref}`);
}

function cmdCheckManifest() {
  const xml = readFileSync(join(excel, "manifest.xml"), "utf8");
  wellFormed(xml);
  if (!/<Id>[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(xml)) {
    fail("manifest: Id is not a GUID");
  }
  if (!/<bt:String\b[^>]*\bid="Functions\.Namespace"[^>]*\bDefaultValue="DYNAMICS"/.test(xml)) {
    fail("manifest: namespace is not DYNAMICS");
  }
  const version = JSON.parse(readFileSync(join(excel, "package.json"), "utf8")).version;
  if (!xml.includes(`<Version>${version}.0</Version>`))
    fail(`manifest: Version is not ${version}.0`);
  const urls = [...xml.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*\bDefaultValue="([^"]*)"/g)];
  for (const [, url] of urls) {
    const path = url.replace(/^https:\/\/localhost:3000\//, "");
    if (path === url || !OUTPUTS.includes(path)) {
      fail(`manifest: ${url} is not a file the build writes`);
    }
  }
  console.log("manifest ok");
}

function cmdBuild() {
  cmdCheckManifest();
  const out = resolve(rest[0] ?? fail("build needs an output folder"));
  execFileSync(
    "tsc",
    ["-p", join(excel, "tsconfig.json"), "--noEmit", "false", "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  const put = (from, to) => {
    mkdirSync(dirname(join(out, to)), { recursive: true });
    copyFileSync(join(root, from), join(out, to));
  };
  put("wasm/js/dynamics.js", "wasm/js/dynamics.js");
  put("excel/src/functions.html", "excel/src/functions.html");
  put("excel/generated/functions.json", "excel/generated/functions.json");
  put("excel/manifest.xml", "excel/manifest.xml");
  const wasm = join(root, "target/wasm", WASM);
  if (existsSync(wasm)) put(`target/wasm/${WASM}`, `excel/src/${WASM}`);
  else fail(`build: required module ${WASM} is not built`);
  for (const file of OUTPUTS) {
    if (!existsSync(join(out, file))) fail(`build: ${file} is missing`);
  }
  console.log(`built ${out}`);
}

const commands = {
  "functions-json": cmdFunctionsJson,
  "check-manifest": cmdCheckManifest,
  build: cmdBuild,
};
(
  commands[command] ??
  (() => fail("usage: functions-json [--check] | check-manifest | build <out>"))
)();
