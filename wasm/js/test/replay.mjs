// Replays tests/fixtures/values.tsv through the WebAssembly module, and checks errors,
// uncertainty arguments and memory. Run: HEP_SPECTRAL_WASM=<file> node wasm/js/test/replay.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as hs from "../index.js";

const wasmPath = process.env.HEP_SPECTRAL_WASM ?? new URL("../../../target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm", import.meta.url).pathname;
await hs.init(readFileSync(wasmPath));

const EPS = Number.EPSILON;
const text = readFileSync(new URL("../../../tests/fixtures/values.tsv", import.meta.url), "utf8");
const rows = (name) => text.split("\n").slice(2).filter((l) => l.split("\t")[0] === name).map((l) => {
  const c = l.split("\t");
  return { args: c[1].split(";"), error: c[2], value: c[3], scale: Number(c[4]) };
});
const list = (s) => s.split(",").filter((t) => t !== "").map(Number);
const close = (got, want, limit, label) => {
  assert.equal(got.length, want.length, `${label}: length`);
  for (let i = 0; i < want.length; i++) assert.ok(Math.abs(got[i] - want[i]) <= limit, `${label}[${i}]: ${got[i]} ${want[i]}`);
};
const bits = (x) => new BigUint64Array(Float64Array.of(x).buffer)[0];
const sameBits = (a, b, label) => {
  assert.equal(a.length, b.length, label);
  for (let i = 0; i < a.length; i++) assert.equal(bits(a[i]), bits(b[i]), `${label}[${i}]`);
};

// A row with an error kind must be rejected, and the error names the argument of the kind.
const failsAs = (r, body) => {
  const argument = r.error.split(":")[1];
  assert.throws(body, (e) => e instanceof hs.HepSpectralError && e.argument === argument && e.reason.length > 0 && e.kind > 0, `error ${r.error}`);
};

let checks = 0;
const test = (name, body) => {
  body();
  checks += 1;
  console.log(`ok ${name}`);
};

test("fox_wolfram fixtures", () => {
  for (const r of rows("fox_wolfram")) {
    if (r.error) {
      failsAs(r, () => hs.foxWolfram(list(r.args[0]), 7));
      continue;
    }
    const want = list(r.value);
    close(hs.foxWolfram(list(r.args[0]), want.length), want, 64 * EPS, "fox_wolfram");
  }
});
test("smear fixtures", () => {
  for (const r of rows("smear")) {
    if (r.error) {
      failsAs(r, () => hs.smear(list(r.args[2]), Number(r.args[0]), Number(r.args[1])));
      continue;
    }
    const want = list(r.value);
    close(hs.smear(list(r.args[2]), Number(r.args[0]), Number(r.args[1])), want, 256 * EPS * r.scale, "smear");
  }
});
test("langaus fixtures", () => {
  for (const r of rows("langaus")) {
    const p = { location: 0, width: 1, sigma: Number(r.args[1]) };
    const x = Number(r.args[0]);
    if (r.error) {
      failsAs(r, () => hs.langausPdf(x, p));
      failsAs(r, () => hs.langausCdf(x, p));
      continue;
    }
    close([hs.langausPdf(x, p), hs.langausCdf(x, p)], list(r.value), 256 * EPS * r.scale, "langaus");
  }
});
test("compound_poisson fixtures", () => {
  for (const r of rows("compound_poisson")) {
    if (r.error) {
      failsAs(r, () => hs.compoundPoisson(Number(r.args[0]), list(r.args[1]), 4));
      failsAs(r, () => hs.compoundPoissonPanjer(Number(r.args[0]), list(r.args[1]), 4));
      continue;
    }
    const want = list(r.value);
    const single = list(r.args[1]);
    const limit = 256 * EPS * r.scale;
    close(hs.compoundPoisson(Number(r.args[0]), single, want.length), want, limit, "fft");
    close(hs.compoundPoissonPanjer(Number(r.args[0]), single, want.length), want, limit, "panjer");
  }
});
const laws = {
  normal: (t) => [Math.exp(-0.5 * t * t), 0],
  cauchy: (t) => [Math.exp(-t), 0],
  laplace: (t) => [1 / (1 + t * t), 0],
  gamma: (t) => {
    const d = (1 + t * t) ** 3;
    return [(1 - 3 * t * t) / d, (3 * t - t * t * t) / d];
  },
};
test("characteristic_inversion fixtures", () => {
  for (const r of rows("characteristic_inversion")) {
    const name = r.args[0];
    const phi = laws[name] ?? laws.gamma;
    const tolerance = name === "normal" || name === "cauchy" ? 1e-10 : 1e-7;
    const limits = { tolerance, tMax: 1e8, maxPanels: 200000 };
    const x = Number(r.args[1]);
    const want = list(r.value);
    if (r.error) {
      failsAs(r, () => hs.densityAt(phi, x, limits));
      failsAs(r, () => hs.distributionAt(phi, x, limits));
      continue;
    }
    const d = hs.densityAt(phi, x, limits);
    const c = hs.distributionAt(phi, x, limits);
    close([d.value, c.value], want, tolerance * r.scale, `inversion ${name}`);
  }
});
test("transverse_momentum fixtures", () => {
  for (const r of rows("transverse_momentum")) {
    const f = r.args[0] === "gauss" ? (b) => Math.exp((-b * b) / 2) : (b) => 1 / ((1 + b * b) * Math.sqrt(1 + b * b));
    if (r.error) {
      failsAs(r, () => hs.transverseMomentum(f, Number(r.args[1]), 0.001, 4096));
      continue;
    }
    const got = hs.transverseMomentum(f, Number(r.args[1]), 0.001, 4096);
    close([got.value], [Number(r.value)], 1e-10 * r.scale, "transverse");
  }
});
test("wiener_deconvolve fixtures", () => {
  for (const r of rows("wiener_deconvolve")) {
    if (r.error) {
      failsAs(r, () => hs.wienerDeconvolve(...r.args.map(list)));
      continue;
    }
    close(hs.wienerDeconvolve(...r.args.slice(0, 4).map(list)), list(r.value), 256 * EPS * r.scale, "wiener");
  }
});
test("optimal_filter fixtures", () => {
  for (const r of rows("optimal_filter")) {
    const [pulse, slope, cov] = r.args.map(list);
    if (r.error) {
      failsAs(r, () => hs.optimalFilter(pulse, slope, cov));
      continue;
    }
    const got = hs.optimalFilter(pulse, slope, cov);
    close([...got.amplitudeWeights, ...got.timeWeights], list(r.value), 512 * EPS * r.scale, "optimal_filter");
    assert.ok(got.amplitudeVariance > 0 && got.timeVariance > 0);
  }
});
test("jet_image_filter fixtures", () => {
  for (const r of rows("jet_image_filter")) {
    const shape = [Number(r.args[0]), Number(r.args[1])];
    const kshape = [Number(r.args[3]), Number(r.args[4])];
    if (r.error) {
      failsAs(r, () => hs.jetImageFilter(list(r.args[2]), shape, list(r.args[5]), kshape));
      continue;
    }
    close(hs.jetImageFilter(list(r.args[2]), shape, list(r.args[5]), kshape), list(r.value), 64 * EPS * r.scale, "jet");
  }
});
test("beam_tune fixtures", () => {
  for (const r of rows("beam_tune")) {
    const n = Number(r.args[0]);
    const phase = Number(r.args[1]);
    const tune = Number(r.value);
    const turns = Array.from({ length: n }, (_, j) => Math.cos(2 * Math.PI * (tune * j + phase)));
    if (r.error) {
      failsAs(r, () => hs.beamTune(turns));
      continue;
    }
    close([hs.beamTune(turns)], [tune], Math.max(32 * EPS, 1e-6) * r.scale, "beam_tune");
  }
});

// ---- errors name the argument and the reason ----
const rejects = (body, argument) => {
  assert.throws(body, (e) => e instanceof hs.HepSpectralError && e.argument === argument && e.reason.length > 0 && e.kind > 0, `error for ${argument}`);
};
test("errors name the argument and the reason", () => {
  rejects(() => hs.foxWolfram([], 7), "momenta");
  rejects(() => hs.langausPdf(0, { location: 0, width: -1, sigma: 1 }), "width");
  rejects(() => hs.smear([1, 2, 3], 0, 1), "step");
  rejects(() => hs.transverseMomentum((b) => b, -1, 0.001, 10), "q");
  rejects(() => hs.compoundPoisson(1, [0, 1], 1.5), "n");
  rejects(() => hs.densityAt(() => [1, 0], 0, { tolerance: -1 }), "limits");
  rejects(() => hs.beamTune([1, 2]), "turns");
  const error = (() => {
    try {
      hs.beamTune([1, 2]);
    } catch (e) {
      return e;
    }
    return null;
  })();
  assert.ok(error instanceof hs.HepSpectralError && error instanceof Error && /turns/.test(error.message));
});
test("an exception of a callback goes to the caller", () => {
  assert.throws(() => hs.transverseMomentum(() => { throw new RangeError("boom"); }, 1, 0.001, 10), RangeError);
});
test("memory is given back after calls and errors", () => {
  const d = Array.from({ length: 64 }, (_, i) => Math.exp(-((i - 32) ** 2) / 20));
  hs.smear(d, 0.25, 0.5);
  const before = hs.memoryBytes();
  for (let i = 0; i < 300; i++) {
    hs.smear(d, 0.25, 0.5);
    assert.throws(() => hs.smear(d, -1, 0.5), hs.HepSpectralError);
  }
  assert.equal(hs.memoryBytes(), before);
});

// ---- uncertainty ----
const density = Array.from({ length: 64 }, (_, i) => Math.exp(-((i - 32) ** 2) / 20));
test("std_dev: values keep the bits of f, zero gives zero", () => {
  const plain = hs.smear(density, 0.25, 0.5);
  const u = hs.smear(density, 0.25, 0.5, 0.01);
  sameBits(plain, u.value, "smear");
  sameBits(plain, hs.smearU(density, density.map(() => 0.01), 0.25, 0.5).value, "smearU");
  assert.ok(u.stdDev.every((v) => v > 0));
  assert.ok(hs.smear(density, 0.25, 0.5, 0).stdDev.every((v) => v === 0));
  const p = { location: 0, width: 1, sigma: 0.5 };
  const lu = hs.langausPdf(1, p, { location: 0.1, width: 0.1, sigma: 0.1 });
  assert.equal(bits(lu.value), bits(hs.langausPdf(1, p)));
  assert.ok(lu.stdDev > 0);
  assert.equal(hs.langausCdf(1, p, { location: 0, width: 0, sigma: 0 }).stdDev, 0);
  const m = [[1, 2, 3], [-1, 0.5, 2], [0.3, -2, 1]];
  const f = hs.foxWolfram(m, 4);
  const fu = hs.foxWolframU(m, [[0, 0, 0]], 4);
  sameBits(f, fu.value, "fox_wolfram");
  assert.ok(fu.stdDev.every((v) => v === 0));
  const turns = Array.from({ length: 128 }, (_, j) => Math.cos(2 * Math.PI * (0.1234 * j + 0.3)));
  assert.equal(bits(hs.beamTune(turns)), bits(hs.beamTune(turns, 0.01).value));
});
test("std_dev: a wrong value gives an error that names it", () => {
  rejects(() => hs.smear(density, 0.25, 0.5, -1), "std_dev");
  rejects(() => hs.smear(density, 0.25, 0.5, Number.NaN), "std_dev");
  rejects(() => hs.smear(density, 0.25, 0.5, [0.1, 0.2]), "std_dev");
  rejects(() => hs.langausPdf(1, { location: 0, width: 1, sigma: 0.5 }, { location: -1, width: 0, sigma: 0 }), "std_dev");
  rejects(() => hs.beamTune(density, -1), "std_dev");
  rejects(() => hs.wienerDeconvolve([1, 2, 3, 4], [1, 0.5, 0.2, 0.1], [0.1, 0.1, 0.1, 0.1], [1, 1, 1, 1], -1), "std_dev");
  rejects(() => hs.compoundPoisson(1, [0, 1], 4, { mean: -1, single: 0 }), "std_dev");
});

const shapeText = readFileSync(new URL("../../../tests/fixtures/event_shapes.tsv", import.meta.url), "utf8");
const shapeRows = (name) => shapeText.split("\n").slice(2).map((l) => l.split("\t")).filter((c) => c[0] === name);
const shapeNear = (got, want, scale, label) => assert.ok(Math.abs(got - want) <= scale * 256 * EPS, `${label}: ${got} ${want}`);
const triplesOf = (s) => {
  const v = list(s);
  return Array.from({ length: v.length / 3 }, (_, i) => v.slice(3 * i, 3 * i + 3));
};

test("event shape fixtures: thrust, sphericity, linear tensor, isotropy", () => {
  for (const c of shapeRows("thrust")) {
    if (c[2]) {
      failsAs({ error: c[2] }, () => hs.thrust(triplesOf(c[1])));
      continue;
    }
    const v = list(c[3]);
    const t = hs.thrust(triplesOf(c[1]));
    shapeNear(t.thrust, v[0], 1, "thrust");
    shapeNear(t.major, v[1], 1, "major");
    shapeNear(t.minor, v[2], 1, "minor");
  }
  for (const c of shapeRows("tensors")) {
    if (c[2]) {
      failsAs({ error: c[2] }, () => hs.sphericity(triplesOf(c[1])));
      failsAs({ error: c[2] }, () => hs.linearTensor(triplesOf(c[1])));
      continue;
    }
    const v = list(c[3]);
    const m = triplesOf(c[1]);
    const s = hs.sphericity(m);
    const l = hs.linearTensor(m);
    shapeNear(s.sphericity, v[0], 1, "sphericity");
    shapeNear(s.aplanarity, v[1], 1, "aplanarity");
    shapeNear(l.c, v[2], 1, "c");
    shapeNear(l.d, v[3], 1, "d");
    for (let k = 0; k < 3; k++) {
      shapeNear(s.eigenvalues[k], v[4 + k], 1, "sphericity eigenvalue");
      shapeNear(l.eigenvalues[k], v[7 + k], 1, "linear eigenvalue");
    }
  }
  for (const c of shapeRows("event_isotropy")) {
    if (c[2]) {
      failsAs({ error: c[2] }, () => hs.eventIsotropy(triplesOf(c[1].split(";")[0]), Number(c[1].split(";")[1])));
      continue;
    }
    const [momenta, ring] = c[1].split(";");
    shapeNear(hs.eventIsotropy(triplesOf(momenta), Number(ring)), list(c[3])[0], 4, "event_isotropy");
  }
  assert.equal(hs.eventIsotropyWorkLen(5), 10);
});
test("event isotropy work length saturates at the wasm usize limit", () => {
  const max = 0xffffffff;
  for (const [particles, want] of [[0, 0], [1, 2], [Math.floor(max / 2), max - 1], [Math.floor(max / 2) + 1, max], [max, max]]) {
    assert.equal(hs.eventIsotropyWorkLen(particles), want);
  }
});
test("event shapes: _u forms keep the bits and one invalid input is an error", () => {
  const m = [[1, 2, 3], [-1, 0.5, 2], [0.3, -2, 1]];
  const sd = m.map(() => [0.1, 0.1, 0.1]);
  assert.equal(bits(hs.thrust(m, sd).value.thrust), bits(hs.thrust(m).thrust));
  assert.equal(bits(hs.sphericity(m, sd).value.sphericity), bits(hs.sphericity(m).sphericity));
  assert.equal(bits(hs.linearTensor(m, sd).value.c), bits(hs.linearTensor(m).c));
  assert.ok(hs.thrust(m, sd).stdDev > 0);
  assert.throws(() => hs.thrust([[0, 0, 0]]), /momenta/);
  assert.throws(() => hs.eventIsotropy(m, 0), /ring_points/);
  assert.throws(() => hs.thrust(m, [[0, 0, 0]]), /std_dev/);
});

test("every _u function and langausMode is called and checked", () => {
  const m = [[1, 2, 3], [-1, 0.5, 2], [0.3, -2, 1]];
  const sd = m.map(() => [0.1, 0.1, 0.1]);
  const x = [1, 2, 3, 2];
  const turns = Array.from({ length: 32 }, (_, i) => [1, 0, -1, 0][i % 4]);
  const w = [1, 1, 1, 1];
  const t4 = [0.25, 0.25, 0.25, 0.25];
  const same = (a, b) => assert.deepEqual(Array.from(a, bits), Array.from(b, bits));
  assert.equal(bits(hs.thrustU(m, sd).value.thrust), bits(hs.thrust(m).thrust));
  assert.equal(bits(hs.sphericityU(m, sd).value.sphericity), bits(hs.sphericity(m).sphericity));
  assert.equal(bits(hs.linearTensorU(m, sd).value.c), bits(hs.linearTensor(m).c));
  assert.ok(hs.foxWolframU(m, sd, 4).stdDev.every((v) => v >= 0));
  const af = hs.applyFilterU(x, w, t4, 0.01);
  assert.equal(bits(af.value[0]), bits(hs.applyFilter(x, w, t4)[0]));
  assert.ok(af.stdDev[0] > 0);
  const bt = hs.beamTuneU(turns, 0.01);
  assert.equal(bits(bt.value), bits(hs.beamTune(turns)));
  assert.ok(bt.stdDev >= 0);
  const wd = hs.wienerDeconvolveU([1, 2, 3, 4], [1, 0.5, 0.2, 0.1], [0.1, 0.1, 0.1, 0.1], w, 0.01);
  same(wd.value, hs.wienerDeconvolve([1, 2, 3, 4], [1, 0.5, 0.2, 0.1], [0.1, 0.1, 0.1, 0.1], w));
  assert.ok(wd.stdDev.every((v) => v > 0));
  const sk = hs.smearKernelU(density, 0.01, [0.25, 0.5, 0.25]);
  same(sk.value, hs.smearKernel(density, [0.25, 0.5, 0.25]));
  assert.ok(sk.stdDev.every((v) => v > 0));
  const ji = hs.jetImageFilterU([1, 2, 3, 4], 0.01, [2, 2], [1], [1, 1]);
  same(ji.value, hs.jetImageFilter([1, 2, 3, 4], [2, 2], [1], [1, 1]));
  const cp = hs.compoundPoissonU(1, [0, 1], 4, { mean: 0.01, single: 0.01 });
  same(cp.value, hs.compoundPoisson(1, [0, 1], 4));
  const mode = hs.langausMode({ location: 0, width: 1, sigma: 0 });
  assert.ok(Number.isFinite(mode) && mode < 0, `mode ${mode}`);
  const mu = hs.langausModeU({ location: 0, width: 1, sigma: 0.5 }, { location: 0.1, width: 0.1, sigma: 0.1 });
  assert.equal(bits(mu.value), bits(hs.langausMode({ location: 0, width: 1, sigma: 0.5 })));
  assert.ok(mu.stdDev > 0);
  rejects(() => hs.langausMode({ location: 0, width: -1, sigma: 1 }), "width");
});

console.log(`${checks} checks passed`);
