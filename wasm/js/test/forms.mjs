// Checks the number forms (`nameF32`, `nameRatio`, `nameI64`) of the package against the list
// docs/number-forms.tsv. Run: HEP_SPECTRAL_WASM=<file> node wasm/js/test/forms.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as hs from "../index.js";

const wasmPath = process.env.HEP_SPECTRAL_WASM ?? new URL("../../../target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm", import.meta.url).pathname;
await hs.init(readFileSync(wasmPath));

const camel = (name) => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const lines = readFileSync(new URL("../../../docs/number-forms.tsv", import.meta.url), "utf8").trim().split("\n");
const head = lines[0].split("\t");
const rows = lines.slice(1).map((l) => Object.fromEntries(l.split("\t").map((c, i) => [head[i], c])));
const page = readFileSync(new URL("../README.md", import.meta.url), "utf8");
const section = page.slice(page.indexOf("## Number types"), page.indexOf("## Functions"));

// Functions with a ratio form that the package does not carry; the page says why.
const KEPT_OUT = new Set(["apply_filter"]);

const single = (v) => {
  if (typeof v === "number") return Math.fround(v);
  if (ArrayBuffer.isView(v)) return Float32Array.from(v);
  if (Array.isArray(v)) return v.map(single);
  if (v !== null && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, single(x)]));
  return v;
};

const L = { location: 0, width: 1, sigma: 0.5 };
const momenta = [[1, 0.5, 0.25], [-1, -0.5, -0.125], [0.5, -0.25, 0.5]];
// One call for each function. The numbers have exact single-precision values.
const examples = {
  langaus_pdf: [0, L],
  langaus_cdf: [0, L],
  langaus_mode: [L],
  thrust: [momenta],
  sphericity: [momenta],
  linear_tensor: [momenta],
  event_isotropy: [momenta, 8],
  fox_wolfram: [momenta, 3],
  jet_image_filter: [[1, 2, 3, 4], [2, 2], [1], [1, 1]],
  compound_poisson: [1, [0, 1], 4],
  compound_poisson_panjer: [1, [0, 1], 4],
  optimal_filter: [[1, 0], [0, 1], [1, 0, 0, 1]],
  apply_filter: [[2, -0.5], [1, 0], [0, -1]],
  smear_scratch_len: [4, 1, 0],
  smear: [[1, 2, 3, 4], 1, 0],
  smear_kernel: [[1, 2, 3, 4], [1]],
  transverse_momentum: [(b) => Math.exp(-b * b / 2), 1, 0.001, 4096],
  beam_tune: [[1, 0, -1, 0, 1, 0, -1, 0]],
  wiener_deconvolve: [[1, 2], [1, 0], [0, 0], [1, 1]],
};
const counts = { fox_wolfram: [1], event_isotropy: [1], jet_image_filter: [1, 3], compound_poisson: [2], compound_poisson_panjer: [2], transverse_momentum: [3], smear_scratch_len: [0] };

let checks = 0;
const test = (name, body) => {
  body();
  checks += 1;
  console.log(`ok ${name}`);
};

test("each form of the list is there, or the page says why not", () => {
  for (const row of rows) {
    const name = camel(row.function);
    const forms = [];
    if (row.f32 !== "-") forms.push(`${name}F32`);
    if (row.f32 !== "-" && row.uncertain === "yes") forms.push(`${name}UF32`);
    if (row.ratio !== "-" && !KEPT_OUT.has(row.function)) forms.push(`${name}Ratio`, `${name}I64`);
    for (const form of forms) assert.equal(typeof hs[form], "function", `${form} is missing`);
    for (const form of [`${name}F32`, `${name}Ratio`, `${name}I64`]) {
      if (!forms.includes(form)) assert.equal(hs[form], undefined, `${form} is there but the list has no such form`);
    }
    const lacks = row.f32 === "-" || row.ratio === "-" || KEPT_OUT.has(row.function);
    if (lacks && row.reason !== "no real number") {
      assert.ok(section.includes(name), `the page does not name ${name}`);
    }
  }
});

test("f32 form of each function: the plain function on single inputs, with a single result", () => {
  for (const row of rows.filter((r) => r.f32 !== "-")) {
    const name = camel(row.function);
    const args = examples[row.function];
    assert.ok(args, `no example for ${row.function}`);
    const skip = counts[row.function] ?? [];
    // A callback gets and gives single-precision numbers, as the form does.
    const rounded = args.map((a, i) => (skip.includes(i) ? a : typeof a === "function" ? (b) => Math.fround(a(Math.fround(b))) : single(a)));
    const want = hs[name](...rounded);
    const got = hs[`${name}F32`](...args);
    assert.deepEqual(got, skip.length && row.function === "smear_scratch_len" ? want : single(want), `${name}F32`);
  }
});

test("f32 result is single precision, and a list result is a Float32Array", () => {
  assert.equal(hs.langausPdfF32(0, L), Math.fround(hs.langausPdf(0, L)));
  const r = hs.smearF32([1, 2, 3, 4], 1, 0);
  assert.ok(r instanceof Float32Array);
  assert.equal(hs.langausPdfF32(0.1, L), Math.fround(hs.langausPdf(Math.fround(0.1), L)));
});

test("a value above the range of f32 is an error", () => {
  assert.throws(() => hs.langausPdfF32(1e39, L), (e) => e instanceof hs.HepSpectralError);
});

test("f32 form with an uncertainty", () => {
  const got = hs.smearUF32([1, 2, 3, 4], 0.1, 1, 0);
  assert.ok(got.value instanceof Float32Array && got.stdDev instanceof Float32Array);
});

test("mode f32 uncertainty rounds both parameter structs and the result", () => {
  const parameters = { location: 0.1, width: 0.7, sigma: 0.3 };
  const stdDev = { location: 0.02, width: 0.01, sigma: 0.015 };
  const want = single(hs.langausModeU(single(parameters), single(stdDev)));
  assert.deepEqual(hs.langausModeUF32(parameters, stdDev), want);
  const zero = { location: 0, width: 0, sigma: 0 };
  const got = hs.langausModeUF32(parameters, zero);
  assert.equal(got.value, hs.langausModeF32(parameters));
  assert.equal(got.stdDev, 0);
});

test("ratio and integer forms: the plain function, a ratio and a mix", () => {
  const plain = hs.langausPdf(0, L);
  assert.equal(hs.langausPdfRatio(0n, L), plain);
  assert.equal(hs.langausPdfI64(0n, L), plain);
  assert.equal(hs.langausPdfRatio({ num: 1n, den: 2n }, L), hs.langausPdf(0.5, L));
  assert.equal(hs.langausCdfRatio({ num: -3n, den: 4n }, L), hs.langausCdf(-0.75, L));
  assert.equal(hs.smearScratchLenRatio(4, 1n, { num: 0n, den: 1n }), hs.smearScratchLen(4, 1, 0));
  assert.equal(hs.smearScratchLenRatio(4, { num: 1n, den: 1n }, 0n), hs.smearScratchLen(4, 1, 0));
});

test("2^53 + 1 is an error", () => {
  const big = 2n ** 53n + 1n;
  assert.throws(() => hs.langausPdfRatio(big, L), (e) => e instanceof hs.HepSpectralError && e.argument === "x");
  assert.throws(() => hs.langausCdfRatio(big, L), (e) => e instanceof hs.HepSpectralError);
  assert.throws(() => hs.langausPdfI64(big, L), (e) => e instanceof hs.HepSpectralError);
  // A ratio is rounded one time, so it is not refused.
  assert.equal(hs.langausCdfRatio({ num: big, den: 1n }, L), hs.langausCdf(Number(big), L));
  assert.equal(hs.langausPdfRatio(2n ** 53n, L), hs.langausPdf(2 ** 53, L));
});

test("a denominator of 0 is an error", () => {
  assert.throws(() => hs.langausPdfRatio({ num: 1n, den: 0n }, L), (e) => e instanceof hs.HepSpectralError && e.kind > 0);
});

test("a bigint outside the range of a 64-bit integer, and a wrong type, are errors", () => {
  assert.throws(() => hs.langausPdfRatio(2n ** 63n, L), (e) => e instanceof hs.HepSpectralError && e.argument === "x");
  assert.throws(() => hs.langausPdfRatio(-(2n ** 63n) - 1n, L), (e) => e instanceof hs.HepSpectralError);
  assert.throws(() => hs.langausPdfRatio(1, L), (e) => e instanceof hs.HepSpectralError);
  assert.throws(() => hs.langausPdfRatio({ num: 1, den: 2 }, L), (e) => e instanceof hs.HepSpectralError);
  assert.equal(hs.langausPdfRatio(-(2n ** 53n), L), hs.langausPdf(-(2 ** 53), L));
});

test("memory is given back after a form call", () => {
  const before = hs.memoryBytes();
  for (let i = 0; i < 50; i++) {
    hs.smearF32([1, 2, 3, 4], 1, 0);
    hs.langausPdfRatio(1n, L);
  }
  assert.equal(hs.memoryBytes(), before);
});

console.log(`${checks} form checks passed`);
