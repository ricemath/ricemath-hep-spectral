// @ricemath/hep-spectral: JavaScript wrapper of the WebAssembly module (no wasm-bindgen).
// Types are in index.d.ts. Every call copies its input into the module, runs, copies the
// result out and gives the memory back, also when the call throws.

/** The error of a function: the kind, the argument name and the reason. */
export class HepSpectralError extends Error {
  /**
   * @param {number} kind
   * @param {string} argument
   * @param {string} reason
   */
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = "HepSpectralError";
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

const KINDS = ["ok", "input", "length", "overflow", "null-pointer", "internal"];

/** @type {any} */
let wasm = null;
/** @type {((t: number) => [number, number]) | null} */
let phiCallback = null;
/** @type {((t: number) => number) | null} */
let fCallback = null;
/** @type {unknown} */
let callbackError = null;
let hasCallbackError = false;

/** @param {() => void} body */
function guard(body) {
  try {
    body();
  } catch (error) {
    callbackError = error;
    hasCallbackError = true;
  }
}

const imports = {
  env: {
    /**
     * @param {number} t
     * @param {number} out
     */
    host_phi(t, out) {
      let re = NaN;
      let im = NaN;
      guard(() => {
        const pair = /** @type {(t: number) => [number, number]} */ (phiCallback)(t);
        re = Number(pair[0]);
        im = Number(pair[1]);
      });
      const view = new Float64Array(wasm.exports.memory.buffer, out, 2);
      view[0] = re;
      view[1] = im;
    },
    /** @param {number} t */
    host_f(t) {
      let value = NaN;
      guard(() => {
        value = Number(/** @type {(t: number) => number} */ (fCallback)(t));
      });
      return value;
    },
  },
};

/**
 * Load the module. Call once before any function.
 * @param {WebAssembly.Module | BufferSource | URL | string | Response | Promise<Response>} [source]
 */
export async function init(source) {
  if (wasm) return;
  const where = source ?? new URL("./hep_spectral.wasm", import.meta.url);
  if (where instanceof WebAssembly.Module) {
    wasm = await WebAssembly.instantiate(where, imports);
    return;
  }
  if (ArrayBuffer.isView(where) || where instanceof ArrayBuffer) {
    const result = await WebAssembly.instantiate(/** @type {BufferSource} */ (where), imports);
    wasm = result.instance;
    return;
  }
  const url = where instanceof URL ? where : typeof where === "string" ? where : null;
  if (url !== null && (typeof process !== "undefined") && process.versions?.node && !/^https?:/.test(String(url))) {
    const fs = await import("node:fs/promises");
    const bytes = await fs.readFile(url instanceof URL ? url : new URL(url, `file://${process.cwd()}/`));
    wasm = (await WebAssembly.instantiate(bytes, imports)).instance;
    return;
  }
  const response = url !== null ? fetch(url) : /** @type {Promise<Response>} */ (where);
  wasm = (await WebAssembly.instantiateStreaming(response, imports)).instance;
}

/** @returns {any} */
function exports() {
  if (!wasm) throw new Error("call init() before any function");
  return wasm.exports;
}

/**
 * @typedef {{ kind: "in", data: Float64Array } | { kind: "out", n: number } | { kind: "num", v: number }} Item
 */
/** @param {ArrayLike<number> | number} v @returns {Item} */
const inp = (v) => ({ kind: "in", data: typeof v === "number" ? Float64Array.of(v) : Float64Array.from(v) });
/** @param {number} n @returns {Item} */
const out = (n) => ({ kind: "out", n });
/** @param {number} v @returns {Item} */
const num = (v) => ({ kind: "num", v });
/** @param {Item} item */
const len = (item) => num(item.kind === "in" ? item.data.length : 0);

/**
 * Check a whole number that fits in 32 bits.
 * @param {string} name
 * @param {number} v
 */
function count(name, v) {
  if (!Number.isInteger(v) || v < 0 || v > 0xffffffff) {
    throw new HepSpectralError(1, name, "must be a whole number from 0 to 2^32-1");
  }
  return num(v);
}

/**
 * @param {string} name
 * @param {number} v
 */
function real(name, v) {
  if (typeof v !== "number") throw new HepSpectralError(1, name, "must be a number");
  return num(v);
}

/** Read the last error of the module. */
function lastError() {
  const e = exports();
  const text = (/** @type {number} */ p, /** @type {number} */ n) =>
    new TextDecoder().decode(new Uint8Array(e.memory.buffer, p, n));
  return {
    kind: /** @type {number} */ (e.error_kind()),
    name: text(e.error_name_ptr(), e.error_name_len()),
    reason: text(e.error_reason_ptr(), e.error_reason_len()),
  };
}

/**
 * Call an export. Returns a copy of each output buffer. All memory is given back.
 * @param {string} name
 * @param {Item[]} items
 * @returns {Float64Array[]}
 */
function call(name, items) {
  const e = exports();
  /** @type {[number, number][]} */
  const blocks = [];
  /** @type {{ ptr: number, n: number }[]} */
  const outputs = [];
  try {
    const args = items.map((item) => {
      if (item.kind === "num") return item.v;
      const n = item.kind === "in" ? item.data.length : item.n;
      const bytes = n * 8;
      const ptr = bytes === 0 ? 0 : /** @type {number} */ (e.alloc(bytes));
      if (bytes !== 0 && ptr === 0) throw new HepSpectralError(3, "memory", "the module has no memory left");
      if (bytes !== 0) blocks.push([ptr, bytes]);
      if (item.kind === "in") new Float64Array(e.memory.buffer, ptr, n).set(item.data);
      else outputs.push({ ptr, n });
      return ptr;
    });
    callbackError = null;
    hasCallbackError = false;
    const status = /** @type {number} */ (e[name](...args));
    if (hasCallbackError) throw callbackError;
    if (status !== 0) {
      const detail = lastError();
      throw new HepSpectralError(detail.kind || status, detail.name, detail.reason || KINDS[status] || "error");
    }
    return outputs.map(({ ptr, n }) => Float64Array.from(new Float64Array(e.memory.buffer, ptr, n)));
  } finally {
    for (const [ptr, bytes] of blocks) e.dealloc(ptr, bytes);
    phiCallback = null;
    fCallback = null;
  }
}

/** @param {ArrayLike<number> | number} v */
const asList = (v) => (typeof v === "number" ? [v] : v);

/**
 * @param {string} name
 * @param {{ location: number, width: number, sigma: number }} p
 */
function triple(name, p) {
  if (p === null || typeof p !== "object") throw new HepSpectralError(1, name, "must be an object");
  return inp([p.location, p.width, p.sigma]);
}

/**
 * Flat list from a list of triples or a flat list.
 * @param {string} name
 * @param {ArrayLike<number> | ArrayLike<number>[]} v
 */
function flatTriples(name, v) {
  const list = Array.from(/** @type {ArrayLike<any>} */ (v));
  if (list.length > 0 && typeof list[0] !== "number") {
    return list.flatMap((row) => {
      if (row === null || typeof row !== "object" || row.length !== 3) {
        throw new HepSpectralError(1, name, "each item must have 3 numbers");
      }
      return Array.from(row);
    });
  }
  if (list.length % 3 !== 0) throw new HepSpectralError(1, name, "the length must be a multiple of 3");
  return list;
}

/** @param {number[]} list */
const triplesLength = (list) => list.length / 3;

// ---- Landau with Gauss ----

/** @param {"langaus_pdf_u" | "langaus_cdf_u"} fn */
function langausU(fn) {
  return (/** @type {number} */ x, /** @type {any} */ parameters, /** @type {any} */ stdDev) => {
    const [r] = call(fn, [real("x", x), triple("parameters", parameters), triple("stdDev", stdDev), out(2)]);
    return { value: /** @type {number} */ (r?.[0]), stdDev: /** @type {number} */ (r?.[1]) };
  };
}
export const langausPdfU = langausU("langaus_pdf_u");
export const langausCdfU = langausU("langaus_cdf_u");

/** @param {number} x @param {any} parameters @param {any} [stdDev] */
export function langausPdf(x, parameters, stdDev) {
  if (stdDev !== undefined) return langausPdfU(x, parameters, stdDev);
  const p = parameters ?? {};
  const [r] = call("langaus_pdf", [real("x", x), real("location", p.location), real("width", p.width), real("sigma", p.sigma), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {number} x @param {any} parameters @param {any} [stdDev] */
export function langausCdf(x, parameters, stdDev) {
  if (stdDev !== undefined) return langausCdfU(x, parameters, stdDev);
  const p = parameters ?? {};
  const [r] = call("langaus_cdf", [real("x", x), real("location", p.location), real("width", p.width), real("sigma", p.sigma), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {any} parameters @param {any} stdDev */
export function langausModeU(parameters, stdDev) {
  const [r] = call("langaus_mode_u", [triple("parameters", parameters), triple("stdDev", stdDev), out(2)]);
  return { value: /** @type {number} */ (r?.[0]), stdDev: /** @type {number} */ (r?.[1]) };
}
/** @param {any} parameters */
export function langausMode(parameters) {
  const p = parameters ?? {};
  const [r] = call("langaus_mode", [real("location", p.location), real("width", p.width), real("sigma", p.sigma), out(1)]);
  return /** @type {number} */ (r?.[0]);
}

// ---- Fox-Wolfram and jet images ----

/** @param {any} momenta @param {number} [moments] */
export function foxWolfram(momenta, moments = 7) {
  const flat = flatTriples("momenta", momenta);
  const m = inp(flat);
  const [r] = call("fox_wolfram", [m, count("momenta", triplesLength(flat)), out(count("count", moments).v), count("count", moments)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {any} momenta @param {any} stdDev @param {number} [moments] */
export function foxWolframU(momenta, stdDev, moments = 7) {
  const flat = flatTriples("momenta", momenta);
  const sd = flatTriples("stdDev", stdDev);
  const n = count("count", moments).v;
  const [value, sdev] = call("fox_wolfram_u", [inp(flat), num(triplesLength(flat)), inp(sd), num(triplesLength(sd)), out(n), num(n), out(n)]);
  return { value: /** @type {Float64Array} */ (value), stdDev: /** @type {Float64Array} */ (sdev) };
}

// ---- Thrust, sphericity, linear tensor and event isotropy ----

/** @param {Float64Array} v */
const thrustOf = (v) => ({
  thrust: /** @type {number} */ (v[0]), axis: [v[1], v[2], v[3]],
  major: /** @type {number} */ (v[4]), majorAxis: [v[5], v[6], v[7]],
  minor: /** @type {number} */ (v[8]), minorAxis: [v[9], v[10], v[11]],
});
/** @param {Float64Array} v @param {"sphericity" | "c"} first @param {"aplanarity" | "d"} second */
const shapeOf5 = (v, first, second) => ({ [first]: v[0], [second]: v[1], eigenvalues: [v[2], v[3], v[4]] });

/** @param {any} momenta @param {any} [stdDev] */
export function thrust(momenta, stdDev) {
  if (stdDev !== undefined) return thrustU(momenta, stdDev);
  const flat = flatTriples("momenta", momenta);
  const [r] = call("thrust", [inp(flat), num(triplesLength(flat)), out(12)]);
  return thrustOf(/** @type {Float64Array} */ (r));
}
/** @param {any} momenta @param {any} stdDev */
export function thrustU(momenta, stdDev) {
  const flat = flatTriples("momenta", momenta);
  const sd = flatTriples("stdDev", stdDev);
  const [r, u] = call("thrust_u", [inp(flat), num(triplesLength(flat)), inp(sd), num(triplesLength(sd)), out(12), out(1)]);
  return { value: thrustOf(/** @type {Float64Array} */ (r)), stdDev: /** @type {number} */ (u?.[0]) };
}
/** @param {any} momenta @param {any} [stdDev] */
export function sphericity(momenta, stdDev) {
  if (stdDev !== undefined) return sphericityU(momenta, stdDev);
  const flat = flatTriples("momenta", momenta);
  const [r] = call("sphericity", [inp(flat), num(triplesLength(flat)), out(5)]);
  return shapeOf5(/** @type {Float64Array} */ (r), "sphericity", "aplanarity");
}
/** @param {any} momenta @param {any} stdDev */
export function sphericityU(momenta, stdDev) {
  const flat = flatTriples("momenta", momenta);
  const sd = flatTriples("stdDev", stdDev);
  const [r, u] = call("sphericity_u", [inp(flat), num(triplesLength(flat)), inp(sd), num(triplesLength(sd)), out(5), out(2)]);
  return { value: shapeOf5(/** @type {Float64Array} */ (r), "sphericity", "aplanarity"), stdDev: [u?.[0], u?.[1]] };
}
/** @param {any} momenta @param {any} [stdDev] */
export function linearTensor(momenta, stdDev) {
  if (stdDev !== undefined) return linearTensorU(momenta, stdDev);
  const flat = flatTriples("momenta", momenta);
  const [r] = call("linear_tensor", [inp(flat), num(triplesLength(flat)), out(5)]);
  return shapeOf5(/** @type {Float64Array} */ (r), "c", "d");
}
/** @param {any} momenta @param {any} stdDev */
export function linearTensorU(momenta, stdDev) {
  const flat = flatTriples("momenta", momenta);
  const sd = flatTriples("stdDev", stdDev);
  const [r, u] = call("linear_tensor_u", [inp(flat), num(triplesLength(flat)), inp(sd), num(triplesLength(sd)), out(5), out(2)]);
  return { value: shapeOf5(/** @type {Float64Array} */ (r), "c", "d"), stdDev: [u?.[0], u?.[1]] };
}
/** @param {number} particles */
export function eventIsotropyWorkLen(particles) {
  const [r] = call("event_isotropy_work_len", [count("particles", particles), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {any} momenta @param {number} ringPoints */
export function eventIsotropy(momenta, ringPoints) {
  const flat = flatTriples("momenta", momenta);
  const [r] = call("event_isotropy", [inp(flat), num(triplesLength(flat)), count("ringPoints", ringPoints), out(1)]);
  return /** @type {number} */ (r?.[0]);
}

/** @param {string} name @param {ArrayLike<number>} shape */
function shapeOf(name, shape) {
  if (!shape || shape.length !== 2) throw new HepSpectralError(1, name, "must be [rows, columns]");
  return [count(name, shape[0] ?? NaN), count(name, shape[1] ?? NaN)];
}
/** @param {ArrayLike<number>} image @param {ArrayLike<number>} shape @param {ArrayLike<number>} kernel @param {ArrayLike<number>} kernelShape @param {ArrayLike<number> | number} [stdDev] */
export function jetImageFilter(image, shape, kernel, kernelShape, stdDev) {
  if (stdDev !== undefined) return jetImageFilterU(image, stdDev, shape, kernel, kernelShape);
  const [rows, cols] = /** @type {[any, any]} */ (shapeOf("shape", shape));
  const [kr, kc] = /** @type {[any, any]} */ (shapeOf("kernelShape", kernelShape));
  const [r] = call("jet_image_filter", [inp(image), rows, cols, inp(kernel), kr, kc, out(rows.v * cols.v)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {ArrayLike<number>} image @param {ArrayLike<number> | number} stdDev @param {ArrayLike<number>} shape @param {ArrayLike<number>} kernel @param {ArrayLike<number>} kernelShape */
export function jetImageFilterU(image, stdDev, shape, kernel, kernelShape) {
  const [rows, cols] = /** @type {[any, any]} */ (shapeOf("shape", shape));
  const [kr, kc] = /** @type {[any, any]} */ (shapeOf("kernelShape", kernelShape));
  const sd = inp(asList(stdDev));
  const n = rows.v * cols.v;
  const [value, sdev] = call("jet_image_filter_u", [inp(image), sd, len(sd), rows, cols, inp(kernel), kr, kc, out(n), out(n)]);
  return { value: /** @type {Float64Array} */ (value), stdDev: /** @type {Float64Array} */ (sdev) };
}

// ---- Inversion of characteristic functions and transverse momentum ----

/** @param {any} limits */
function limitItems(limits) {
  const l = limits ?? {};
  return [real("tolerance", l.tolerance ?? 1e-10), real("tMax", l.tMax ?? 1e8), count("maxPanels", l.maxPanels ?? 200000)];
}
/** @param {"density_at" | "distribution_at"} fn */
function inversion(fn) {
  return (/** @type {(t: number) => [number, number]} */ phi, /** @type {number} */ x, /** @type {any} */ limits) => {
    if (typeof phi !== "function") throw new HepSpectralError(1, "phi", "must be a function");
    phiCallback = phi;
    const [r] = call(fn, [real("x", x), ...limitItems(limits), out(2)]);
    return { value: /** @type {number} */ (r?.[0]), error: /** @type {number} */ (r?.[1]) };
  };
}
export const densityAt = inversion("density_at");
export const distributionAt = inversion("distribution_at");

/** @param {(b: number) => number} f @param {number} q @param {number} step @param {number} terms */
export function transverseMomentum(f, q, step, terms) {
  if (typeof f !== "function") throw new HepSpectralError(1, "f", "must be a function");
  fCallback = f;
  const [r] = call("transverse_momentum", [real("q", q), real("step", step), count("terms", terms), out(2)]);
  return { value: /** @type {number} */ (r?.[0]), error: /** @type {number} */ (r?.[1]) };
}

// ---- Pileup ----

/** @param {number} n @param {number} singleLength */
export function compoundPoissonScratchLen(n, singleLength) {
  const [r] = call("compound_poisson_scratch_len", [count("n", n), count("singleLength", singleLength), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {number} mean @param {ArrayLike<number>} single @param {number} n @param {{ mean: number, single: ArrayLike<number> | number } | undefined} [stdDev] */
export function compoundPoisson(mean, single, n, stdDev) {
  if (stdDev !== undefined) return compoundPoissonU(mean, single, n, stdDev);
  const s = inp(single);
  const [r] = call("compound_poisson", [real("mean", mean), s, len(s), out(count("n", n).v), count("n", n)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {number} mean @param {ArrayLike<number>} single @param {number} n */
export function compoundPoissonPanjer(mean, single, n) {
  const s = inp(single);
  const [r] = call("compound_poisson_panjer", [real("mean", mean), s, len(s), out(count("n", n).v), count("n", n)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {number} mean @param {ArrayLike<number>} single @param {number} n @param {{ mean: number, single: ArrayLike<number> | number }} stdDev */
export function compoundPoissonU(mean, single, n, stdDev) {
  const s = inp(single);
  const sd = inp(asList(stdDev?.single ?? NaN));
  const [value, sdev] = call("compound_poisson_u", [real("mean", mean), s, len(s), real("stdDev", stdDev?.mean ?? NaN), sd, len(sd), out(count("n", n).v), count("n", n), out(n)]);
  return { value: /** @type {Float64Array} */ (value), stdDev: /** @type {Float64Array} */ (sdev) };
}

// ---- Optimal filter ----

/** @param {ArrayLike<number>} pulse @param {ArrayLike<number>} slope @param {ArrayLike<number>} covariance */
export function optimalFilter(pulse, slope, covariance) {
  const p = inp(pulse);
  const n = p.kind === "in" ? p.data.length : 0;
  const [a, t, v] = call("optimal_filter", [p, num(n), inp(slope), inp(covariance), out(n), out(n), out(2)]);
  return {
    amplitudeWeights: /** @type {Float64Array} */ (a),
    timeWeights: /** @type {Float64Array} */ (t),
    amplitudeVariance: /** @type {number} */ (v?.[0]),
    timeVariance: /** @type {number} */ (v?.[1]),
  };
}
/** @param {ArrayLike<number>} samples @param {ArrayLike<number>} amplitudeWeights @param {ArrayLike<number>} timeWeights @param {ArrayLike<number> | number} [stdDev] */
export function applyFilter(samples, amplitudeWeights, timeWeights, stdDev) {
  if (stdDev !== undefined) return applyFilterU(samples, amplitudeWeights, timeWeights, stdDev);
  const s = inp(samples);
  const [r] = call("apply_filter", [s, len(s), inp(amplitudeWeights), inp(timeWeights), out(2)]);
  return /** @type {[number, number]} */ ([r?.[0], r?.[1]]);
}
/** @param {ArrayLike<number>} samples @param {ArrayLike<number>} amplitudeWeights @param {ArrayLike<number>} timeWeights @param {ArrayLike<number> | number} stdDev */
export function applyFilterU(samples, amplitudeWeights, timeWeights, stdDev) {
  const s = inp(samples);
  const sd = inp(asList(stdDev));
  const [r] = call("apply_filter_u", [s, len(s), inp(amplitudeWeights), inp(timeWeights), sd, len(sd), out(4)]);
  return {
    value: /** @type {[number, number]} */ ([r?.[0], r?.[1]]),
    stdDev: /** @type {[number, number]} */ ([r?.[2], r?.[3]]),
  };
}

// ---- Smearing ----

/** @param {number} n @param {number} step @param {number} resolution */
export function smearScratchLen(n, step, resolution) {
  const [r] = call("smear_scratch_len", [count("n", n), real("step", step), real("resolution", resolution), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {number} n @param {number} kernelLength */
export function smearKernelScratchLen(n, kernelLength) {
  const [r] = call("smear_kernel_scratch_len", [count("n", n), count("kernelLength", kernelLength), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {ArrayLike<number>} density @param {number} step @param {number} resolution @param {ArrayLike<number> | number} [stdDev] */
export function smear(density, step, resolution, stdDev) {
  if (stdDev !== undefined) return smearU(density, stdDev, step, resolution);
  const d = inp(density);
  const [r] = call("smear", [d, len(d), real("step", step), real("resolution", resolution), out(d.kind === "in" ? d.data.length : 0)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {ArrayLike<number>} density @param {ArrayLike<number>} kernel @param {ArrayLike<number> | number} [stdDev] */
export function smearKernel(density, kernel, stdDev) {
  if (stdDev !== undefined) return smearKernelU(density, stdDev, kernel);
  const d = inp(density);
  const k = inp(kernel);
  const [r] = call("smear_kernel", [d, len(d), k, len(k), out(d.kind === "in" ? d.data.length : 0)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {ArrayLike<number>} density @param {ArrayLike<number> | number} stdDev @param {number} step @param {number} resolution */
export function smearU(density, stdDev, step, resolution) {
  const d = inp(density);
  const sd = inp(asList(stdDev));
  const n = d.kind === "in" ? d.data.length : 0;
  const [value, sdev] = call("smear_u", [d, len(d), sd, len(sd), real("step", step), real("resolution", resolution), out(n), out(n)]);
  return { value: /** @type {Float64Array} */ (value), stdDev: /** @type {Float64Array} */ (sdev) };
}
/** @param {ArrayLike<number>} density @param {ArrayLike<number> | number} stdDev @param {ArrayLike<number>} kernel */
export function smearKernelU(density, stdDev, kernel) {
  const d = inp(density);
  const sd = inp(asList(stdDev));
  const k = inp(kernel);
  const n = d.kind === "in" ? d.data.length : 0;
  const [value, sdev] = call("smear_kernel_u", [d, len(d), sd, len(sd), k, len(k), out(n), out(n)]);
  return { value: /** @type {Float64Array} */ (value), stdDev: /** @type {Float64Array} */ (sdev) };
}

// ---- Beam tune ----

/** @param {ArrayLike<number>} turns @param {ArrayLike<number> | number} [stdDev] */
export function beamTune(turns, stdDev) {
  if (stdDev !== undefined) return beamTuneU(turns, stdDev);
  const t = inp(turns);
  const [r] = call("beam_tune", [t, len(t), out(1)]);
  return /** @type {number} */ (r?.[0]);
}
/** @param {ArrayLike<number>} turns @param {ArrayLike<number> | number} stdDev */
export function beamTuneU(turns, stdDev) {
  const t = inp(turns);
  const sd = inp(asList(stdDev));
  const [r] = call("beam_tune_u", [t, len(t), sd, len(sd), out(2)]);
  return { value: /** @type {number} */ (r?.[0]), stdDev: /** @type {number} */ (r?.[1]) };
}

// ---- Waveforms ----

/** @param {ArrayLike<number>} data @param {ArrayLike<number>} response @param {ArrayLike<number>} noisePower @param {ArrayLike<number>} signalPower @param {ArrayLike<number> | number} [stdDev] */
export function wienerDeconvolve(data, response, noisePower, signalPower, stdDev) {
  if (stdDev !== undefined) return wienerDeconvolveU(data, response, noisePower, signalPower, stdDev);
  const d = inp(data);
  const [r] = call("wiener_deconvolve", [d, len(d), inp(response), inp(noisePower), inp(signalPower), out(d.kind === "in" ? d.data.length : 0)]);
  return /** @type {Float64Array} */ (r);
}
/** @param {ArrayLike<number>} data @param {ArrayLike<number>} response @param {ArrayLike<number>} noisePower @param {ArrayLike<number>} signalPower @param {ArrayLike<number> | number} stdDev */
export function wienerDeconvolveU(data, response, noisePower, signalPower, stdDev) {
  const d = inp(data);
  const sd = inp(asList(stdDev));
  const n = d.kind === "in" ? d.data.length : 0;
  const [value, sdev] = call("wiener_deconvolve_u", [d, len(d), inp(response), inp(noisePower), inp(signalPower), sd, len(sd), out(n), out(n)]);
  return { value: /** @type {Float64Array} */ (value), stdDev: /** @type {Float64Array} */ (sdev) };
}

/** Helpers for `forms.js` (the generated number forms). Not part of the public types. */
export const internals = { call, num, out, real, count };
export * from "./forms.js";

/** Number of bytes in use by the module memory (for leak checks). */
export function memoryBytes() {
  return /** @type {number} */ (exports().memory.buffer.byteLength);
}
