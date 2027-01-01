// Source and omission checks for the private Blood math translation.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import test from "node:test";

const elementary = ["atan", "atanf", "atan2", "atan2f", "cos", "cosf", "exp", "expf", "hypot", "hypotf", "log", "logf", "sincos", "sincosf"];
const names = ["k_cos", "k_cosf", "k_sin", "k_sinf", "rem_pio2", "rem_pio2f", "rem_pio2_large"];
const read = (path) => readFileSync(path, "utf8");
const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--offline", "--format-version", "1"], { encoding: "utf8" }));
const libm = metadata.packages.find((p) => p.name === "libm");

// Given the locked sources, when modules are inspected, then notices and constants agree.
test("Kernel sources and provenance", () => {
  assert.equal(libm.version, "0.2.16");
  const provenance = read("PROVENANCE.d/step-1.libm.md");
  for (const name of names) {
    const blood = read(`blood/hep_spectral/math_${name}.blood`);
    const rust = read(join(dirname(libm.manifest_path), "src/math", `${name}.rs`));
    assert.match(blood, new RegExp(`priv fn ${name}\\(`));
    assert.doesNotMatch(blood, /\bpub\b/);
    assert.match(blood.split("namespace")[0], /Copyright \(C\) 1993 by Sun Microsystems/);
    assert.match(blood.split("namespace")[0], /is preserved\./);
    assert.ok(provenance.includes(name));
    const noComments = (s) => s.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/[^\n]*/g, "");
    const constants = /const ([A-Z][A-Z0-9_]*):[^=]+?=\s*([^;]+);/g;
    for (const [, key, value] of noComments(rust).matchAll(constants)) {
      if (key === "IPIO2" && !value.includes("0x8071E0")) continue;
      if (key === "TOINT") continue; // f64::EPSILON is expanded in Blood.
      const target = `${name.toUpperCase()}_${key}`;
      const match = noComments(blood).match(new RegExp(`const ${target}:[^=]+?=\\s*(\\[[\\s\\S]*?\\]|[^\\n]+)`));
      assert.ok(match, `${name}: ${key}`);
      const normalize = (s) => s.replace(/\s/g, "").replace(/\bEPS\b/g, "REM_PIO2_EPS");
      assert.equal(normalize(match[1]), normalize(value), `${name}: ${key}`);
    }
  }
  assert.match(read("NOTICE"), /Blood math modules contain code translated from libm 0\.2\.16/);
});

// Given the seven requested functions, when omissions are inspected, then none are hidden.
test("Kernel omissions", () => {
  for (const name of names) {
    const source = read(`blood/hep_spectral/math_${name}.blood`);
    const omission = source.match(/^\/\/ Not ported: ([^:]+): (.+)$/m);
    if (omission) {
      assert.equal(omission[1], name);
      assert.ok(omission[2].trim().length > 0);
      assert.doesNotMatch(source, new RegExp(`fn ${name}\\(`));
    } else {
      assert.match(source, new RegExp(`priv fn ${name}\\(`));
    }
  }
});

// Given locked elementary sources, when inspected, then ports retain notices and provenance.
test("Elementary function sources and provenance", () => {
  const provenance = read("PROVENANCE.d/step-2.libm.md");
  for (const name of elementary) {
    const source = read(`blood/hep_spectral/math_${name}.blood`);
    assert.ok(provenance.includes(name), name);
    assert.doesNotMatch(source, /\bpub\b|\bextern\b/);
    const rust = read(join(dirname(libm.manifest_path), "src/math", `${name}.rs`));
    for (const notice of rust.matchAll(/Copyright[^\n]+|Permission to use, copy, modify, and distribute this|is preserved\./g)) {
      assert.ok(source.includes(notice[0]), `${name}: notice`);
    }
    if (!source.startsWith("// Not ported:")) assert.match(source, new RegExp(`priv fn math_${name}\\(`));
    if (source.startsWith("// Not ported:")) continue;
    const strip = (s) => s.replace(/\/\*[\s\S]*?\*\//g, "").replace(/\/\/[^\n]*/g, "");
    const normalize = (s) => s.replace(/\s/g, "").replace(/;$/, "")
      .replaceAll("FRAC_PI_2", "std.f64.from_bits(0x3ff921fb54442d18)")
      .replaceAll(`${name.toUpperCase()}_`, "")
      .replace(/\b([0-9]+)\.(?![A-Za-z_0-9])/g, "$1.0");
    for (const [, key, value] of strip(rust.split("#[cfg(test)]")[0]).matchAll(/const ([A-Z][A-Z0-9_]*):[^=]+?=\s*([^;]+);/g)) {
      const target = `${name.toUpperCase()}_${key}`;
      const actual = strip(source).match(new RegExp(`const ${target}:[^=]+?=\\s*(\\[[\\s\\S]*?\\]|[^\\n]+)`));
      assert.ok(actual, `${name}: ${key}`);
      assert.equal(normalize(actual[1]), normalize(value), `${name}: ${key}`);
    }
  }
});

// Given unavailable dependencies, when inspected, then omitted functions have no implementation.
test("Unavailable math dependencies", () => {
  for (const name of elementary) {
    const source = read(`blood/hep_spectral/math_${name}.blood`);
    if (source.startsWith("// Not ported:")) {
      assert.match(source, new RegExp(`^// Not ported: ${name}: .+`));
      assert.doesNotMatch(source, new RegExp(`fn ${name}\\(`));
    }
  }
});
