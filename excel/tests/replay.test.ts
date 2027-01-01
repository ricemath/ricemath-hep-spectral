import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";
import { col, numbers, readFixtures, rowsOf } from "./lib/fixtures.ts";
import type { FixtureRow } from "./lib/fixtures.ts";

const EPS = Number.EPSILON;
const root = new URL("../..", import.meta.url).pathname;

const bits = (x: number): bigint => new BigUint64Array(Float64Array.of(x).buffer)[0] ?? 0n;
const flat = (x: ArrayLike<number> | number[][]): number[] =>
  Array.from(x as ArrayLike<number | number[]>).flat();

/** The custom function result, the wrapper result on the same input, and the error limit. */
interface Replay {
  got: number[];
  direct: number[];
  limit: number;
  /** Number of leading results that the fixture holds; the default is all. */
  held?: number;
}
type Runner = (row: FixtureRow) => Replay;

const list = (row: FixtureRow, k: number): number[] => numbers(row.args[k]);
const num = (row: FixtureRow, k: number): number => Number(row.args[k]);
const sigma = (row: FixtureRow): number[][] => [[0, 1, num(row, 1)]];

const runners: Record<string, Runner> = {
  langaus: (r) => {
    const x = num(r, 0);
    const p = { location: 0, width: 1, sigma: num(r, 1) };
    return {
      got: [fn.langausPdf(x, sigma(r)), fn.langausCdf(x, sigma(r))],
      direct: [wrapper.langausPdf(x, p), wrapper.langausCdf(x, p)],
      limit: 256 * EPS,
    };
  },
  fox_wolfram: (r) => ({
    got: flat(fn.foxWolfram(rowsOf(list(r, 0), 3))),
    direct: flat(wrapper.foxWolfram(list(r, 0))),
    limit: 64 * EPS,
  }),
  smear: (r) => ({
    got: flat(fn.smear(col(list(r, 2)), num(r, 0), num(r, 1))),
    direct: flat(wrapper.smear(list(r, 2), num(r, 0), num(r, 1))),
    limit: 256 * EPS,
  }),
  compound_poisson: (r) => ({
    got: flat(fn.compoundPoisson(num(r, 0), col(list(r, 1)), r.value.length)),
    direct: flat(wrapper.compoundPoisson(num(r, 0), list(r, 1), r.value.length)),
    limit: 256 * EPS,
  }),
  wiener_deconvolve: (r) => ({
    got: flat(
      fn.wienerDeconvolve(col(list(r, 0)), col(list(r, 1)), col(list(r, 2)), col(list(r, 3))),
    ),
    direct: flat(wrapper.wienerDeconvolve(list(r, 0), list(r, 1), list(r, 2), list(r, 3))),
    limit: 256 * EPS,
  }),
  optimal_filter: (r) => {
    const f = wrapper.optimalFilter(list(r, 0), list(r, 1), list(r, 2));
    return {
      got: flat(fn.optimalFilter(col(list(r, 0)), col(list(r, 1)), col(list(r, 2)))),
      direct: [...f.amplitudeWeights, ...f.timeWeights, f.amplitudeVariance, f.timeVariance],
      limit: 512 * EPS,
      held: 2 * list(r, 0).length,
    };
  },
  jet_image_filter: (r) => {
    const [rows, cols, krows, kcols] = [num(r, 0), num(r, 1), num(r, 3), num(r, 4)];
    return {
      got: flat(fn.jetImageFilter(rowsOf(list(r, 2), cols), rowsOf(list(r, 5), kcols))),
      direct: flat(wrapper.jetImageFilter(list(r, 2), [rows, cols], list(r, 5), [krows, kcols])),
      limit: 64 * EPS,
    };
  },
  beam_tune: (r) => {
    const [n, phase, tune] = [num(r, 0), num(r, 1), r.value[0] ?? Number.NaN];
    const turns = Array.from({ length: n }, (_, j) => Math.cos(2 * Math.PI * (tune * j + phase)));
    return {
      got: [fn.beamTune(col(turns))],
      direct: [wrapper.beamTune(turns)],
      limit: Math.max(32 * EPS, 1e-6),
    };
  },
};

/** Function names of the fixture file that have no custom function: they take a callback. */
const NOT_BOUND = new Set(["characteristic_inversion", "transverse_momentum"]);
/** Rows that must be replayed: an empty replay fails. */
const EXPECTED_REPLAYED = 54;
/** Wrapper functions that have no custom function: they take a callback or are not numeric. */
const NO_CUSTOM_FUNCTION = new Set([
  "init",
  "memoryBytes",
  "densityAt",
  "distributionAt",
  "transverseMomentum",
  "HepSpectralError",
  "internals",
]);
/**
 * Number forms of the wrapper. A sheet cell holds only a 64-bit float, so these forms (single
 * precision, `bigint` and ratio inputs) have no custom function. Other names are not matched.
 */
const NUMBER_FORM = /^[a-z][A-Za-z0-9]*(F32|Ratio|I64)$/;
/** Wrapper functions that the wrapper gives and that are not bound. A change of this list fails. */
const UNBOUND: string[] = [];

async function load(): Promise<void> {
  const path = process.env.RICEMATH_HEP_SPECTRAL_WASM;
  assert.ok(path, "RICEMATH_HEP_SPECTRAL_WASM is not set");
  await wrapper.init(readFileSync(path));
  setEngine(wrapper);
}

await test("every fixture row of a bound function gives the fixture value and the wrapper bits", async (): Promise<void> => {
  await load();
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of readFixtures(root)) {
    const run = runners[row.fn];
    if (run === undefined) {
      assert.ok(NOT_BOUND.has(row.fn), `${row.fn}: no custom function and not in the list`);
      unbound.set(row.fn, (unbound.get(row.fn) ?? 0) + 1);
      continue;
    }
    assert.equal(row.error, "", `${row.fn}: an error row needs a mapped Excel error`);
    const { got, direct, limit, held = got.length } = run(row);
    assert.deepEqual(got.map(bits), direct.map(bits), `${row.fn}: bits differ from the wrapper`);
    assert.equal(held, row.value.length, `${row.fn}: length`);
    got.slice(0, held).forEach((g, i) => {
      const want = row.value[i] ?? Number.NaN;
      assert.ok(
        Math.abs(g - want) <= limit * row.scale,
        `${row.fn}[${String(i)}]: ${String(g)} ${String(want)}`,
      );
    });
    replayed += 1;
  }
  console.log(`replayed ${String(replayed)} rows; not bound:`, Object.fromEntries(unbound));
  assert.equal(replayed, EXPECTED_REPLAYED);
});

await test("an invalid input gives the mapped Excel error", async (): Promise<void> => {
  await load();
  assert.throws(() => fn.smear(col([1, 2, 3]), -1, 1), /^Error: #NUM! /);
  assert.throws(() => fn.compoundPoisson(1, col([0, 1]), 1.5), /^Error: #NUM! n/);
  assert.throws(() => fn.jetImageFilter([[1, 2], [3]], [[1]]), /^Error: #VALUE! image/);
});

await test("every wrapper function has one custom function", (): void => {
  const exported = new Set(Object.keys(fn));
  const missing = Object.keys(wrapper).filter(
    (name) => !NO_CUSTOM_FUNCTION.has(name) && !NUMBER_FORM.test(name) && !exported.has(name),
  );
  assert.deepEqual(missing, UNBOUND, `no custom function for: ${missing.join(", ")}`);
});

/** Check an error row before a value row is read. */
function shapeFailure(name: string, args: string, error: string): boolean {
  if (error === "") return false;
  const [list = "", ring = "1"] = args.split(";");
  const m = rowsOf(numbers(list), 3);
  if (name === "thrust") {
    assert.throws(() => fn.thrust(m), /^Error: #NUM! momenta/);
  } else if (name === "tensors") {
    assert.throws(() => fn.sphericity(m), /^Error: #NUM! momenta/);
    assert.throws(() => fn.linearTensor(m), /^Error: #NUM! momenta/);
  } else {
    assert.throws(() => fn.eventIsotropy(m, Number(ring)), /^Error: #NUM! ring_points/);
  }
  return true;
}

await test("the event shape rows of event_shapes.tsv are replayed through the custom functions", async (): Promise<void> => {
  await load();
  const text = readFileSync(join(root, "tests", "fixtures", "event_shapes.tsv"), "utf8");
  let thrust = 0;
  let tensors = 0;
  let isotropy = 0;
  for (const line of text.split("\n").slice(2).filter(Boolean)) {
    const [name = "", args = "", error = "", value = ""] = line.split("\t");
    if (shapeFailure(name, args, error)) continue;
    const want = numbers(value);
    const near = (got: number, k: number, factor: number): void => {
      assert.ok(
        Math.abs(got - (want[k] ?? Number.NaN)) <= factor * 256 * EPS,
        `${name}[${String(k)}]`,
      );
    };
    if (name === "thrust") {
      const r = flat(fn.thrust(rowsOf(numbers(args), 3)));
      near(r[0] ?? Number.NaN, 0, 1);
      near(r[1] ?? Number.NaN, 1, 1);
      near(r[2] ?? Number.NaN, 2, 1);
      thrust += 1;
    } else if (name === "tensors") {
      const m = rowsOf(numbers(args), 3);
      const s = flat(fn.sphericity(m));
      const l = flat(fn.linearTensor(m));
      [s[0], s[1], l[0], l[1], ...s.slice(2), ...l.slice(2)].forEach((g, k) => {
        near(g ?? Number.NaN, k, 1);
      });
      tensors += 1;
    } else if (name === "event_isotropy") {
      const [list = "", ring = "1"] = args.split(";");
      near(fn.eventIsotropy(rowsOf(numbers(list), 3), Number(ring)), 0, 4);
      isotropy += 1;
    }
  }
  assert.ok(thrust >= 2 && tensors >= 2 && isotropy >= 2, "every function has rows");
});

await test("an invalid event shape input gives the mapped Excel error", async (): Promise<void> => {
  await load();
  assert.throws(() => fn.thrust([[0, 0, 0]]), /^Error: #NUM! momenta/);
  assert.throws(() => fn.eventIsotropy([[1, 2, 3]], 0), /^Error: #NUM! ring_points/);
  assert.throws(
    () =>
      fn.thrustU(
        [[1, 2, 3]],
        [
          [1, 1, 1],
          [1, 1, 1],
        ],
      ),
    /^Error: #VALUE! std_dev/,
  );
  assert.equal(fn.eventIsotropyWorkLen(4), 8);
});
