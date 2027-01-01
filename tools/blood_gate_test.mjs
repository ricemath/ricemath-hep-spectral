// Blood gate checks use Node so the Rust crate needs no repository programs.
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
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

// This test proves generated coverage and repeatability without committing table state.
test("Given locked libm, when generated twice, then every available math table is deterministic", () => {
  const generate = () => execFileSync("cargo", ["run", "--offline", "--locked", "--quiet", "--example", "blood_table"], {
    encoding: "utf8", timeout: 55000, maxBuffer: 32 * 1024 * 1024,
  });
  const first = generate();
  assert.equal(first, generate());
  const counts = new Map();
  for (const line of first.trimEnd().split("\n")) {
    const name = line.split("\t")[0];
    counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  const names = ["k_cos", "k_cosf", "k_sin", "k_sinf", "rem_pio2_large", "rem_pio2", "rem_pio2f", "atan", "atanf", "atan2", "atan2f", "cos", "cosf", "exp", "expf", "hypot", "hypotf", "log", "logf", "sincos", "sincosf"];
  for (const name of names) {
    const source = readFileSync(`blood/hep_spectral/math_${name}.blood`, "utf8");
    if (source.startsWith(`// Not ported: ${name}:`)) {
      assert.ok(!counts.has(name));
    } else {
      assert.ok(counts.get(name) >= 2000, `${name}: at least 2000 fixed inputs`);
    }
  }
});
