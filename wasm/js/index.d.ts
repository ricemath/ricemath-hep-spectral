export * from "./forms.js";
/** A list of numbers: `number[]` or a typed array. */
export type Numbers = ArrayLike<number>;
/** One standard uncertainty for each sample, or one value for all samples. */
export type StdDev = Numbers | number;
/** Momenta: a list of `[px, py, pz]`, or a flat list of numbers with a multiple of 3 items. */
export type Momenta = readonly (readonly [number, number, number])[] | Numbers;

/** Parameters of the Landau density with Gauss resolution. */
export interface Langaus {
  location: number;
  width: number;
  sigma: number;
}
/** A value with its standard uncertainty. */
export interface WithStdDev<T, S = T> {
  value: T;
  stdDev: S;
}
/** A value with the numeric error of the integral. */
export interface Inverted {
  value: number;
  error: number;
}
/** Limits of the inversion; the defaults are `1e-10`, `1e8` and `200000`. */
export interface InversionLimits {
  tolerance?: number;
  tMax?: number;
  maxPanels?: number;
}

/** The error of every function. `kind` is `1` input, `2` length, `3` overflow, `4` null pointer or `5` internal. */
export class HepSpectralError extends Error {
  constructor(kind: number, argument: string, reason: string);
  readonly kind: number;
  /** The name of the argument that breaks the rule (the JavaScript name, or the Rust name for a library rule). */
  readonly argument: string;
  readonly reason: string;
}

/** Load the module. Call once before any function. */
export function init(
  source?: WebAssembly.Module | BufferSource | URL | string | Response | Promise<Response>,
): Promise<void>;
/** Size of the module memory in bytes. */
export function memoryBytes(): number;

export function langausPdf(x: number, parameters: Langaus): number;
export function langausPdf(x: number, parameters: Langaus, stdDev: Langaus): WithStdDev<number>;
export function langausPdfU(x: number, parameters: Langaus, stdDev: Langaus): WithStdDev<number>;
export function langausCdf(x: number, parameters: Langaus): number;
export function langausCdf(x: number, parameters: Langaus, stdDev: Langaus): WithStdDev<number>;
export function langausCdfU(x: number, parameters: Langaus, stdDev: Langaus): WithStdDev<number>;
export function langausMode(parameters: Langaus): number;
export function langausModeU(parameters: Langaus, stdDev: Langaus): WithStdDev<number>;

export function foxWolfram(momenta: Momenta, count?: number): Float64Array;
export function foxWolframU(momenta: Momenta, stdDev: Momenta, count?: number): WithStdDev<Float64Array>;
export interface ThrustResult {
  thrust: number;
  axis: [number, number, number];
  major: number;
  majorAxis: [number, number, number];
  minor: number;
  minorAxis: [number, number, number];
}
export interface SphericityResult {
  sphericity: number;
  aplanarity: number;
  eigenvalues: [number, number, number];
}
export interface LinearTensorResult {
  c: number;
  d: number;
  eigenvalues: [number, number, number];
}
export function thrust(momenta: Momenta): ThrustResult;
export function thrust(momenta: Momenta, stdDev: Momenta): WithStdDev<ThrustResult, number>;
export function thrustU(momenta: Momenta, stdDev: Momenta): WithStdDev<ThrustResult, number>;
export function sphericity(momenta: Momenta): SphericityResult;
export function sphericity(momenta: Momenta, stdDev: Momenta): WithStdDev<SphericityResult, [number, number]>;
export function sphericityU(momenta: Momenta, stdDev: Momenta): WithStdDev<SphericityResult, [number, number]>;
export function linearTensor(momenta: Momenta): LinearTensorResult;
export function linearTensor(momenta: Momenta, stdDev: Momenta): WithStdDev<LinearTensorResult, [number, number]>;
export function linearTensorU(momenta: Momenta, stdDev: Momenta): WithStdDev<LinearTensorResult, [number, number]>;
export function eventIsotropyWorkLen(particles: number): number;
export function eventIsotropy(momenta: Momenta, ringPoints: number): number;
export function jetImageFilter(
  image: Numbers,
  shape: readonly [number, number],
  kernel: Numbers,
  kernelShape: readonly [number, number],
): Float64Array;
export function jetImageFilter(
  image: Numbers,
  shape: readonly [number, number],
  kernel: Numbers,
  kernelShape: readonly [number, number],
  stdDev: StdDev,
): WithStdDev<Float64Array>;
export function jetImageFilterU(
  image: Numbers,
  stdDev: StdDev,
  shape: readonly [number, number],
  kernel: Numbers,
  kernelShape: readonly [number, number],
): WithStdDev<Float64Array>;

export function densityAt(phi: (t: number) => readonly [number, number], x: number, limits?: InversionLimits): Inverted;
export function distributionAt(phi: (t: number) => readonly [number, number], x: number, limits?: InversionLimits): Inverted;
export function transverseMomentum(f: (b: number) => number, q: number, step: number, terms: number): Inverted;

/** The uncertainty of a compound Poisson: the mean, and one value or one for each probability. */
export interface PileupStdDev {
  mean: number;
  single: StdDev;
}
export function compoundPoissonScratchLen(n: number, singleLength: number): number;
export function compoundPoisson(mean: number, single: Numbers, n: number): Float64Array;
export function compoundPoisson(mean: number, single: Numbers, n: number, stdDev: PileupStdDev): WithStdDev<Float64Array>;
export function compoundPoissonPanjer(mean: number, single: Numbers, n: number): Float64Array;
export function compoundPoissonU(mean: number, single: Numbers, n: number, stdDev: PileupStdDev): WithStdDev<Float64Array>;

export interface OptimalFilter {
  amplitudeWeights: Float64Array;
  timeWeights: Float64Array;
  amplitudeVariance: number;
  timeVariance: number;
}
export function optimalFilter(pulse: Numbers, slope: Numbers, covariance: Numbers): OptimalFilter;
export function applyFilter(samples: Numbers, amplitudeWeights: Numbers, timeWeights: Numbers): [number, number];
export function applyFilter(
  samples: Numbers,
  amplitudeWeights: Numbers,
  timeWeights: Numbers,
  stdDev: StdDev,
): WithStdDev<[number, number]>;
export function applyFilterU(
  samples: Numbers,
  amplitudeWeights: Numbers,
  timeWeights: Numbers,
  stdDev: StdDev,
): WithStdDev<[number, number]>;

export function smearScratchLen(n: number, step: number, resolution: number): number;
export function smearKernelScratchLen(n: number, kernelLength: number): number;
export function smear(density: Numbers, step: number, resolution: number): Float64Array;
export function smear(density: Numbers, step: number, resolution: number, stdDev: StdDev): WithStdDev<Float64Array>;
export function smearKernel(density: Numbers, kernel: Numbers): Float64Array;
export function smearKernel(density: Numbers, kernel: Numbers, stdDev: StdDev): WithStdDev<Float64Array>;
export function smearU(density: Numbers, stdDev: StdDev, step: number, resolution: number): WithStdDev<Float64Array>;
export function smearKernelU(density: Numbers, stdDev: StdDev, kernel: Numbers): WithStdDev<Float64Array>;

export function beamTune(turns: Numbers): number;
export function beamTune(turns: Numbers, stdDev: StdDev): WithStdDev<number>;
export function beamTuneU(turns: Numbers, stdDev: StdDev): WithStdDev<number>;

export function wienerDeconvolve(
  data: Numbers,
  response: Numbers,
  noisePower: Numbers,
  signalPower: Numbers,
): Float64Array;
export function wienerDeconvolve(
  data: Numbers,
  response: Numbers,
  noisePower: Numbers,
  signalPower: Numbers,
  stdDev: StdDev,
): WithStdDev<Float64Array>;
export function wienerDeconvolveU(
  data: Numbers,
  response: Numbers,
  noisePower: Numbers,
  signalPower: Numbers,
  stdDev: StdDev,
): WithStdDev<Float64Array>;
