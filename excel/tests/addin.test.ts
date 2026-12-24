import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { FUNCTION_MAP } from "../src/register.ts";

const excel = join(import.meta.dirname, "..");

/** A copy of the excel folder that a test can damage. */
function copy(): string {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(excel, join(dir, "excel"), { recursive: true });
  return dir;
}

function run(dir: string, ...args: string[]): { status: number | null; stderr: string } {
  const r = spawnSync("node", [join(dir, "excel", "tools", "addin.mjs"), ...args], {
    encoding: "utf8",
  });
  return { status: r.status, stderr: r.stderr };
}

await test("functions.json matches the JSDoc and holds 34 functions", (): void => {
  const r = run(join(excel, ".."), "functions-json", "--check");
  assert.equal(r.status, 0, r.stderr);
  const json = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.equal(json.functions.length, 34);
});

await test("one changed @param makes --check fail and name the function", (): void => {
  const dir = copy();
  try {
    const file = join(dir, "excel", "src", "functions.ts");
    const text = readFileSync(file, "utf8").replace(
      "@param x Value of the energy loss",
      "@param x Changed text of the energy loss",
    );
    writeFileSync(file, text);
    const r = run(dir, "functions-json", "--check");
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /LANGAUS_PDF/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("a @param without text fails and names the function", (): void => {
  const dir = copy();
  try {
    const file = join(dir, "excel", "src", "functions.ts");
    writeFileSync(
      file,
      readFileSync(file, "utf8").replace(/@param x Value of the energy loss[^\n]*/, "@param x"),
    );
    const r = run(dir, "functions-json", "--check");
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /LANGAUS_PDF/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("check-manifest passes on the manifest", (): void => {
  assert.equal(run(join(excel, ".."), "check-manifest").status, 0);
});

await test("a wrong namespace fails check-manifest", (): void => {
  const dir = copy();
  try {
    const file = join(dir, "excel", "manifest.xml");
    writeFileSync(file, readFileSync(file, "utf8").replace('"HEPSPECTRAL"', '"OTHER"'));
    const r = run(dir, "check-manifest");
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /HEPSPECTRAL/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("a missing resource fails check-manifest", (): void => {
  const dir = copy();
  try {
    rmSync(join(dir, "excel", "src", "functions.html"));
    const r = run(dir, "check-manifest");
    assert.notEqual(r.status, 0);
    assert.match(r.stderr, /functions\.html/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const json = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const ids = json.functions.map((f) => f.id).sort();
  assert.deepEqual(Object.keys(FUNCTION_MAP).sort(), ids);
});
