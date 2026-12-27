import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

const root = join(import.meta.dirname, "..", "..");
const doc = readFileSync(join(root, "docs", "excel.md"), "utf8");
const MARKER = "<!-- expected output of excel/examples/example.ts -->";

/** The text of the fenced block of the given kind that follows the start index. */
function block(kind: string, from: number): string {
  const open = `\`\`\`${kind}\n`;
  const start = doc.indexOf(open, from);
  assert.ok(start >= 0, `no ${kind} block in docs/excel.md`);
  const end = doc.indexOf("```\n", start + open.length);
  return doc.slice(start + open.length, end);
}

await test("the output of the example equals the block after the marker", (): void => {
  const wasm = process.env.RICEMATH_HEP_SPECTRAL_WASM;
  assert.ok(wasm, "RICEMATH_HEP_SPECTRAL_WASM is not set");
  const r = spawnSync(
    "node",
    ["--experimental-strip-types", join(root, "excel", "examples", "example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(r.status, 0, r.stderr);
  const marker = doc.indexOf(MARKER);
  assert.ok(marker >= 0, "marker line is missing");
  const expected = block("text", marker).split("\n");
  const got = r.stdout.split("\n");
  assert.ok(got.length > 5, "the example printed too few lines");
  for (let i = 0; i < Math.max(got.length, expected.length); i++) {
    assert.equal(expected[i], got[i], `docs/excel.md output line ${String(i + 1)} differs`);
  }
});

await test("the ts block equals the source of the example", (): void => {
  const source = readFileSync(join(root, "excel", "examples", "example.ts"), "utf8");
  assert.equal(block("ts", doc.indexOf(MARKER) + MARKER.length + 1), source);
});

await test("the document names every id of functions.json", (): void => {
  const json = JSON.parse(
    readFileSync(join(root, "excel", "generated", "functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(json.functions.length > 0);
  for (const f of json.functions) {
    assert.ok(doc.includes(`HEPSPECTRAL.${f.id}`), `docs/excel.md does not name ${f.id}`);
  }
});

await test("the document has its sections, manual steps and no TODO", (): void => {
  for (const h of [
    "Install",
    "Functions",
    "Errors",
    "How it works",
    "Technical notes",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${h}\n`), `section ${h} is missing`);
  }
  assert.match(doc, /Do these steps by hand on your computer\./);
  assert.ok(doc.includes("\n### Lint and tests\n"));
  assert.ok(!doc.includes("TODO"));
});
