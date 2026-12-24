// Package test: npm pack, unpack, then load the package and call init(). Run after wasm/build-npm.sh.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

test("the packed package loads and starts", async () => {
  const out = mkdtempSync(join(tmpdir(), "hep-spectral-pack-"));
  const pkg = new URL("../js", import.meta.url).pathname;
  execFileSync("npm", ["pack", "--pack-destination", out, "--ignore-scripts"], { cwd: pkg });
  const tarball = readdirSync(out).find((f) => f.endsWith(".tgz"));
  assert.ok(tarball);
  execFileSync("tar", ["-xzf", join(out, tarball), "-C", out]);
  const mod = await import(pathToFileURL(join(out, "package", "index.js")).href);
  assert.equal(typeof mod.init, "function");
  await mod.init();
});
