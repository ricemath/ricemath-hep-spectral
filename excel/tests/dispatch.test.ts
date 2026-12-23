import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { engine, setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const bits = (x: number): bigint => new BigUint64Array(Float64Array.of(x).buffer)[0] ?? 0n;

await test("engine() before setEngine throws", (): void => {
  assert.throws(() => engine(), /setEngine/);
});

await test("functions equal the wrapper bit for bit", async (): Promise<void> => {
  const path = process.env.RICEMATH_HEP_SPECTRAL_WASM;
  assert.ok(path, "RICEMATH_HEP_SPECTRAL_WASM is not set");
  await wrapper.init(readFileSync(path));
  setEngine(wrapper);
  const p = { location: 1.5, width: 0.4, sigma: 0.2 };
  const u = { location: 0.01, width: 0.02, sigma: 0.005 };
  const pr = [[p.location, p.width, p.sigma]];
  const ur = [[u.location, u.width, u.sigma]];
  for (const x of [-1, 0, 1.2, 3, 20]) {
    assert.equal(bits(fn.langausPdf(x, pr)), bits(wrapper.langausPdf(x, p)));
    assert.equal(bits(fn.langausCdf(x, pr)), bits(wrapper.langausCdf(x, p)));
    const a = wrapper.langausPdfU(x, p, u);
    const b = wrapper.langausCdfU(x, p, u);
    const [[av, as]] = fn.langausPdfU(x, pr, ur) as [[number, number]];
    const [[bv, bs]] = fn.langausCdfU(x, pr, ur) as [[number, number]];
    assert.deepEqual([bits(av), bits(as)], [bits(a.value), bits(a.stdDev)]);
    assert.deepEqual([bits(bv), bits(bs)], [bits(b.value), bits(b.stdDev)]);
  }
});

await test("an invalid input throws #NUM! naming the input", (): void => {
  setErrorFactory(
    (code: ExcelErrorCode, message: string): Error => new Error(`${code} ${message}`),
  );
  assert.throws(() => fn.langausPdf(0, [[0, -1, 0]]), /^Error: #NUM! width/);
  assert.throws(() => fn.langausCdf(Number.NaN, [[0, 1, 0]]), /^Error: #NUM! x/);
});
