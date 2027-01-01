// Blood gate checks use Node so the Rust crate needs no repository programs.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import test from "node:test";

// This test proves the required failure before the gate starts any compiler work.
test("Given no blood on PATH, when the Blood step starts, then it fails and names blood", () => {
  const gate = readFileSync("tools/gate.sh", "utf8");
  const have = gate.split("\n").find((line) => line.startsWith("have() "));
  assert.ok(have, "the gate must define have");
  const result = spawnSync(
    "/bin/bash",
    ["-c", `${have}\nset -euo pipefail\n. tools/gate.d/61-step-3.sh`],
    { env: { ...process.env, PATH: "/nonexistent" }, encoding: "utf8", timeout: 10000 },
  );
  assert.ifError(result.error);
  assert.notEqual(result.status, 0);
  assert.equal(result.stdout.trim(), "MISSING TOOL: blood");
  assert.equal(result.stderr, "");
});

// This test reuses the validator's isolated boundary variants and summary edge cases.
test("Given invalid native boundaries or test counts, when checked, then each is rejected", () => {
  const result = spawnSync("python3", ["-I", "tools/check_blood.py", "--self-test"], {
    encoding: "utf8",
    timeout: 10000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout.trim(), "Blood boundary and test-summary self-test: ok");
});
