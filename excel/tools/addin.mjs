// Add-in tool: functions-json [--check], check-manifest, build <out>. Node standard library only.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const excelDir = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoDir = resolve(excelDir, "..");
const jsonPath = join(excelDir, "generated", "functions.json");
const manifestPath = join(excelDir, "manifest.xml");
const WASM_NAME = "ricemath_hep_spectral_wasm.wasm";

function fail(message) {
  process.stderr.write(`addin: ${message}\n`);
  process.exit(1);
}

/** Split a signature at the commas outside brackets. */
function splitParams(text) {
  return text
    .split(",")
    .map((p) => p.trim())
    .filter((p) => p !== "");
}

function typeOf(text) {
  const t = text.trim();
  const matrix = t.endsWith("[][]");
  const base = matrix ? t.slice(0, -4) : t;
  if (base !== "number" && base !== "string" && base !== "boolean") {
    fail(`unsupported type "${t}"`);
  }
  return { type: base, dimensionality: matrix ? "matrix" : "scalar" };
}

/** The custom functions of one source text, in file order. */
export function parseFunctions(source, file) {
  const out = [];
  const re =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const m of source.matchAll(re)) {
    const body = m[1] ?? "";
    if (!body.includes("@customfunction")) continue;
    const lines = body.split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trimEnd());
    const description = [];
    const tags = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) {
        if (line !== "") tags[tags.length - 1] += ` ${line}`;
      } else if (line !== "") description.push(line);
    }
    const idTag = tags.find((t) => t.startsWith("@customfunction"));
    const id = idTag?.slice("@customfunction".length).trim() ?? "";
    if (id === "") fail(`${file}: ${m[2]} has an empty @customfunction`);
    if (description.length === 0) fail(`function ${id}: the block has no description`);
    const texts = new Map();
    for (const t of tags) {
      const pm = /^@param\s+(\w+)\s*(.*)$/.exec(t);
      if (pm) {
        if ((pm[2] ?? "").trim() === "") fail(`function ${id}: @param ${pm[1]} has no text`);
        texts.set(pm[1], (pm[2] ?? "").trim());
      }
    }
    const parameters = splitParams(m[3] ?? "").map((p) => {
      const [name, type] = p.split(":");
      const pname = (name ?? "").trim();
      const text = texts.get(pname);
      if (text === undefined) fail(`function ${id}: parameter ${pname} has no @param text`);
      return { name: pname, description: text, ...typeOf(type ?? "") };
    });
    for (const k of texts.keys()) {
      if (!parameters.some((p) => p.name === k))
        fail(`function ${id}: @param ${k} is not a parameter`);
    }
    out.push({
      id,
      name: id,
      description: description.join(" "),
      parameters: parameters.map((p) => ({
        name: p.name,
        description: p.description,
        type: p.type,
        dimensionality: p.dimensionality,
      })),
      result: typeOf(m[4] ?? ""),
    });
  }
  return out;
}

function generate() {
  const dir = join(excelDir, "src");
  const files = ["functions.ts"];
  const all = [];
  for (const f of files) all.push(...parseFunctions(readFileSync(join(dir, f), "utf8"), f));
  return `${JSON.stringify({ functions: all }, null, 2)}\n`;
}

function functionsJson(check) {
  const text = generate();
  if (!check) {
    mkdirSync(dirname(jsonPath), { recursive: true });
    writeFileSync(jsonPath, text);
    return;
  }
  const have = existsSync(jsonPath) ? readFileSync(jsonPath, "utf8") : "";
  if (have === text) return;
  const a = have.split("\n");
  const b = text.split("\n");
  let i = 0;
  while (i < b.length && a[i] === b[i]) i += 1;
  let name = "(none)";
  for (let j = Math.min(i, b.length - 1); j >= 0; j -= 1) {
    const mm = /^\s{6}"id": "(.*)",$/.exec(b[j] ?? "");
    if (mm) {
      name = mm[1];
      break;
    }
  }
  fail(
    `functions.json differs at line ${i + 1} (function ${name}): expected ${JSON.stringify(b[i])}, found ${JSON.stringify(a[i])}`,
  );
}

/** Check that every tag of the XML closes in order. */
function wellFormed(xml) {
  const stack = [];
  const re = /<(\/?)([A-Za-z_][\w:.-]*)((?:"[^"]*"|'[^']*'|[^>"'])*?)(\/?)>/g;
  const stripped = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  for (const m of stripped.matchAll(re)) {
    if (m[4] === "/") continue;
    if (m[1] === "/") {
      if (stack.pop() !== m[2]) return `unexpected closing tag </${m[2]}>`;
    } else stack.push(m[2]);
  }
  return stack.length === 0 ? "" : `unclosed tag <${stack.at(-1)}>`;
}

function checkManifest() {
  if (!existsSync(manifestPath)) fail("excel/manifest.xml does not exist");
  const xml = readFileSync(manifestPath, "utf8");
  const bad = wellFormed(xml);
  if (bad !== "") fail(`manifest is not well formed: ${bad}`);
  if (!/<Id>[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}<\/Id>/i.test(xml)) {
    fail("manifest Id is not a GUID");
  }
  const ns = /<bt:String id="Functions\.Namespace" DefaultValue="([^"]*)"/.exec(xml);
  if (ns?.[1] !== "HEPSPECTRAL") fail(`manifest namespace is "${ns?.[1]}", not HEPSPECTRAL`);
  const pkg = JSON.parse(readFileSync(join(excelDir, "package.json"), "utf8"));
  const ver = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  if (ver !== `${pkg.version}.0`) fail(`manifest Version "${ver}" is not "${pkg.version}.0"`);
  for (const m of xml.matchAll(/<bt:Url id="[^"]*" DefaultValue="([^"]*)"/g)) {
    const path = new URL(m[1]).pathname.slice(1);
    const sources = [path, path.replace(/\.js$/, ".ts")];
    if (!sources.some((p) => existsSync(join(repoDir, p)))) {
      fail(`manifest resource ${m[1]} is not a file the build writes (${path})`);
    }
  }
}

function build(out) {
  if (!out) fail("build needs an output folder");
  const dist = resolve(out);
  checkManifest();
  functionsJson(true);
  execFileSync(
    "tsc",
    [
      "-p",
      join(excelDir, "tsconfig.json"),
      "--noEmit",
      "false",
      "--outDir",
      dist,
      "--rootDir",
      repoDir,
    ],
    { stdio: "inherit" },
  );
  const put = (from, to) => {
    mkdirSync(dirname(join(dist, to)), { recursive: true });
    copyFileSync(from, join(dist, to));
  };
  put(join(repoDir, "wasm", "js", "index.js"), "wasm/js/index.js");
  put(join(excelDir, "src", "functions.html"), "excel/src/functions.html");
  put(jsonPath, "excel/generated/functions.json");
  put(manifestPath, "manifest.xml");
  const wasm =
    process.env.RICEMATH_HEP_SPECTRAL_WASM ??
    join(repoDir, "target", "wasm32-unknown-unknown", "release", WASM_NAME);
  if (existsSync(wasm)) put(wasm, `excel/src/${WASM_NAME}`);
  else process.stdout.write(`SKIPPED: ${WASM_NAME} is not built\n`);
  for (const f of ["excel/src/register.js", "excel/src/functions.js", "excel/src/engine.js"]) {
    if (!existsSync(join(dist, f))) fail(`build did not write ${f}`);
  }
}

const [command, arg] = process.argv.slice(2);
if (command === "functions-json") functionsJson(arg === "--check");
else if (command === "check-manifest") checkManifest();
else if (command === "build") build(arg);
else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
