import { call, engine } from "./engine.ts";

/** One row of a range: the three Langaus parameters in the order location, width, sigma. */
function triple(
  name: string,
  range: number[][],
): { location: number; width: number; sigma: number } {
  const row = range[0];
  const [location, width, sigma] = row ?? [];
  if (
    range.length !== 1 ||
    row?.length !== 3 ||
    location === undefined ||
    width === undefined ||
    sigma === undefined
  ) {
    throw new Error(`#VALUE! ${name}: a range of one row and three columns is needed`);
  }
  return { location, width, sigma };
}

/**
 * Landau density convolved with a Gauss resolution.
 * @customfunction LANGAUS_PDF
 * @param x Value of the energy loss, finite, in the unit of location.
 * @param parameters One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of x.
 * @returns Probability density, in 1 per unit of x.
 */
export function langausPdf(x: number, parameters: number[][]): number {
  return call(() => engine().langausPdf(x, triple("parameters", parameters)));
}

/**
 * Cumulative distribution of the Landau density convolved with a Gauss resolution.
 * @customfunction LANGAUS_CDF
 * @param x Value of the energy loss, finite, in the unit of location.
 * @param parameters One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of x.
 * @returns Probability, between 0 and 1, without unit.
 */
export function langausCdf(x: number, parameters: number[][]): number {
  return call(() => engine().langausCdf(x, triple("parameters", parameters)));
}

/**
 * Langaus density with its standard uncertainty.
 * @customfunction LANGAUS_PDF_U
 * @param x Value of the energy loss, finite, in the unit of location.
 * @param parameters One row: location, width, sigma, in the unit of x.
 * @param std_dev One row: standard uncertainty of location, width, sigma, in the unit of x.
 * @returns One row: value and standard uncertainty, in 1 per unit of x.
 */
export function langausPdfU(x: number, parameters: number[][], std_dev: number[][]): number[][] {
  const r = call(() =>
    engine().langausPdfU(x, triple("parameters", parameters), triple("std_dev", std_dev)),
  );
  return [[r.value, r.stdDev]];
}

/**
 * Langaus cumulative distribution with its standard uncertainty.
 * @customfunction LANGAUS_CDF_U
 * @param x Value of the energy loss, finite, in the unit of location.
 * @param parameters One row: location, width, sigma, in the unit of x.
 * @param std_dev One row: standard uncertainty of location, width, sigma, in the unit of x.
 * @returns One row: value and standard uncertainty, without unit.
 */
export function langausCdfU(x: number, parameters: number[][], std_dev: number[][]): number[][] {
  const r = call(() =>
    engine().langausCdfU(x, triple("parameters", parameters), triple("std_dev", std_dev)),
  );
  return [[r.value, r.stdDev]];
}

/** The largest count of the wrapper: an unsigned 32-bit integer. */
const MAX_COUNT = 4_294_967_295;

/** A range as one list, row by row. */
function flat(range: number[][]): number[] {
  return range.flat();
}

/** One standard uncertainty for each sample, or one value for all samples (a single cell). */
function sdOf(range: number[][]): number[] | number {
  const list = range.flat();
  const [only] = list;
  return list.length === 1 && only !== undefined ? only : list;
}

/** A list as a column. */
function column(values: ArrayLike<number>): number[][] {
  return Array.from(values, (x) => [x]);
}

/** A list with its uncertainty as rows of value and standard uncertainty. */
function pairs(r: { value: ArrayLike<number>; stdDev: ArrayLike<number> }): number[][] {
  return Array.from(r.value, (x, i) => [x, r.stdDev[i] ?? Number.NaN]);
}

/** A whole number from 0 to 2^32-1; any other value is #NUM!. */
function count(name: string, x: number): number {
  if (!Number.isInteger(x) || x < 0 || x > MAX_COUNT) {
    throw new Error(`#NUM! ${name}: a whole number from 0 to ${String(MAX_COUNT)} is needed`);
  }
  return x;
}

/** The shape of a range: rows and columns. */
function shapeOf(name: string, range: number[][]): [number, number] {
  const columns = range[0]?.length ?? 0;
  if (range.length === 0 || columns === 0 || range.some((row) => row.length !== columns)) {
    throw new Error(`#VALUE! ${name}: a range with rows of equal length is needed`);
  }
  return [range.length, columns];
}

/** A flat list as rows of `cols` values. */
function reshape(values: ArrayLike<number>, cols: number): number[][] {
  const list = Array.from(values);
  return Array.from({ length: list.length / cols }, (_, i) => list.slice(i * cols, (i + 1) * cols));
}

/**
 * Mode of the Landau density convolved with a Gauss resolution.
 * @customfunction LANGAUS_MODE
 * @param parameters One row: location (finite), width (finite, above 0), sigma (finite, 0 or more), in the unit of x.
 * @returns Position of the maximum of the density, in the unit of location.
 */
export function langausMode(parameters: number[][]): number {
  return call(() => engine().langausMode(triple("parameters", parameters)));
}

/**
 * Mode of the Landau-Gauss density with its standard uncertainty.
 * @customfunction LANGAUS_MODE_U
 * @param parameters One row: location, width, sigma, in the unit of x.
 * @param std_dev One row: standard uncertainty of location, width, sigma, in the unit of x.
 * @returns One row: value and standard uncertainty, in the unit of location.
 */
export function langausModeU(parameters: number[][], std_dev: number[][]): number[][] {
  const r = call(() =>
    engine().langausModeU(triple("parameters", parameters), triple("std_dev", std_dev)),
  );
  return [[r.value, r.stdDev]];
}

/**
 * Fox-Wolfram moments H0 to H6 of an event.
 * @customfunction FOX_WOLFRAM
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @returns A column of 7 moments, without unit.
 */
export function foxWolfram(momenta: number[][]): number[][] {
  return call(() => column(engine().foxWolfram(flat(momenta))));
}

/**
 * Fox-Wolfram moments with their standard uncertainty.
 * @customfunction FOX_WOLFRAM_U
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @param std_dev Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum.
 * @returns A column of 7 rows: moment and standard uncertainty, without unit.
 */
export function foxWolframU(momenta: number[][], std_dev: number[][]): number[][] {
  return call(() => pairs(engine().foxWolframU(flat(momenta), flat(std_dev))));
}

/**
 * Thrust of an event, with its major and minor and their axes.
 * @customfunction THRUST
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @returns One row of 12 values: thrust, major, minor (no unit), then the axis, major axis and minor axis as 3 values each.
 */
export function thrust(momenta: number[][]): number[][] {
  const r = call(() => engine().thrust(flat(momenta)));
  return [[r.thrust, r.major, r.minor, ...r.axis, ...r.majorAxis, ...r.minorAxis]];
}

/**
 * Thrust of an event with its standard uncertainty.
 * @customfunction THRUST_U
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @param std_dev Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum.
 * @returns One row: thrust and its standard uncertainty, without unit.
 */
export function thrustU(momenta: number[][], std_dev: number[][]): number[][] {
  const r = call(() => engine().thrustU(flat(momenta), flat(std_dev)));
  return [[r.value.thrust, r.stdDev]];
}

/**
 * Sphericity and aplanarity of an event, with the eigenvalues of its momentum tensor.
 * @customfunction SPHERICITY
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @returns One row of 5 values: sphericity, aplanarity, then the 3 eigenvalues, largest first, without unit.
 */
export function sphericity(momenta: number[][]): number[][] {
  const r = call(() => engine().sphericity(flat(momenta)));
  return [[r.sphericity, r.aplanarity, ...r.eigenvalues]];
}

/**
 * Sphericity and aplanarity with their standard uncertainties.
 * @customfunction SPHERICITY_U
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @param std_dev Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum.
 * @returns One row of 4 values: sphericity, aplanarity, and their standard uncertainties, without unit.
 */
export function sphericityU(momenta: number[][], std_dev: number[][]): number[][] {
  const r = call(() => engine().sphericityU(flat(momenta), flat(std_dev)));
  return [[r.value.sphericity, r.value.aplanarity, ...r.stdDev]];
}

/**
 * Shapes C and D of an event, from the linear momentum tensor.
 * @customfunction LINEAR_TENSOR
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @returns One row of 5 values: C, D, then the 3 eigenvalues, largest first, without unit.
 */
export function linearTensor(momenta: number[][]): number[][] {
  const r = call(() => engine().linearTensor(flat(momenta)));
  return [[r.c, r.d, ...r.eigenvalues]];
}

/**
 * Shapes C and D with their standard uncertainties.
 * @customfunction LINEAR_TENSOR_U
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @param std_dev Standard uncertainty of each momentum component, same shape as momenta, in the unit of momentum.
 * @returns One row of 4 values: C, D, and their standard uncertainties, without unit.
 */
export function linearTensorU(momenta: number[][], std_dev: number[][]): number[][] {
  const r = call(() => engine().linearTensorU(flat(momenta), flat(std_dev)));
  return [[r.value.c, r.value.d, ...r.stdDev]];
}

/**
 * Length of the work space of the event isotropy.
 * @customfunction EVENT_ISOTROPY_WORK_LEN
 * @param particles Number of particles, a whole number from 0.
 * @returns Number of work values, a count.
 */
export function eventIsotropyWorkLen(particles: number): number {
  return call(() => engine().eventIsotropyWorkLen(count("particles", particles)));
}

/**
 * Distance of the transverse momenta of an event from an even spread around the beam, on the circle.
 * @customfunction EVENT_ISOTROPY
 * @param momenta Momenta, one row for each particle: px, py, pz, finite, in one unit of momentum.
 * @param ring_points Number of equal weights on the ring, a whole number from 1 to 65536.
 * @returns Wasserstein-1 distance in radians, from 0 to pi.
 */
export function eventIsotropy(momenta: number[][], ring_points: number): number {
  return call(() => engine().eventIsotropy(flat(momenta), count("ring_points", ring_points)));
}

/**
 * Length of the work space of the compound Poisson.
 * @customfunction COMPOUND_POISSON_SCRATCH_LEN
 * @param n Number of output probabilities, a whole number from 0.
 * @param single_len Number of probabilities of one pulse, a whole number from 0.
 * @returns Number of work values, a count.
 */
export function compoundPoissonScratchLen(n: number, single_len: number): number {
  return call(() =>
    engine().compoundPoissonScratchLen(count("n", n), count("single_len", single_len)),
  );
}

/**
 * Compound Poisson distribution of the pileup energy by FFT.
 * @customfunction COMPOUND_POISSON
 * @param mean Mean number of pulses, finite, 0 or more.
 * @param single Probabilities of one pulse, a range, each from 0 to 1.
 * @param n Number of output probabilities, a whole number from 0.
 * @returns A column of n probabilities, without unit.
 */
export function compoundPoisson(mean: number, single: number[][], n: number): number[][] {
  return call(() => column(engine().compoundPoisson(mean, flat(single), count("n", n))));
}

/**
 * Compound Poisson distribution of the pileup energy by the Panjer recursion.
 * @customfunction COMPOUND_POISSON_PANJER
 * @param mean Mean number of pulses, finite, 0 or more.
 * @param single Probabilities of one pulse, a range, each from 0 to 1.
 * @param n Number of output probabilities, a whole number from 0.
 * @returns A column of n probabilities, without unit.
 */
export function compoundPoissonPanjer(mean: number, single: number[][], n: number): number[][] {
  return call(() => column(engine().compoundPoissonPanjer(mean, flat(single), count("n", n))));
}

/**
 * Compound Poisson distribution with its standard uncertainty.
 * @customfunction COMPOUND_POISSON_U
 * @param mean Mean number of pulses, finite, 0 or more.
 * @param single Probabilities of one pulse, a range, each from 0 to 1.
 * @param n Number of output probabilities, a whole number from 0.
 * @param std_mean Standard uncertainty of mean, 0 or more.
 * @param std_single Standard uncertainty of single: one cell, or one cell for each probability.
 * @returns A column of n rows: probability and standard uncertainty, without unit.
 */
export function compoundPoissonU(
  mean: number,
  single: number[][],
  n: number,
  std_mean: number,
  std_single: number[][],
): number[][] {
  return call(() =>
    pairs(
      engine().compoundPoissonU(mean, flat(single), count("n", n), {
        mean: std_mean,
        single: sdOf(std_single),
      }),
    ),
  );
}

/**
 * Optimal filter weights of a pulse for amplitude and time.
 * @customfunction OPTIMAL_FILTER
 * @param pulse Pulse shape, one value for each sample, a range.
 * @param slope Time derivative of the pulse, same length as pulse, in the unit of pulse per sample.
 * @param covariance Noise covariance, n by n, positive definite, in the unit of pulse squared.
 * @returns One row: amplitude weights (n), time weights (n), amplitude variance, time variance.
 */
export function optimalFilter(
  pulse: number[][],
  slope: number[][],
  covariance: number[][],
): number[][] {
  const f = call(() => engine().optimalFilter(flat(pulse), flat(slope), flat(covariance)));
  return [[...f.amplitudeWeights, ...f.timeWeights, f.amplitudeVariance, f.timeVariance]];
}

/**
 * Amplitude and time of samples with the filter weights.
 * @customfunction APPLY_FILTER
 * @param samples Samples of the pulse, a range.
 * @param amplitude_weights Amplitude weights, same length as samples.
 * @param time_weights Time weights, same length as samples.
 * @returns One row: amplitude and time.
 */
export function applyFilter(
  samples: number[][],
  amplitude_weights: number[][],
  time_weights: number[][],
): number[][] {
  const r = call(() =>
    engine().applyFilter(flat(samples), flat(amplitude_weights), flat(time_weights)),
  );
  return [[...r]];
}

/**
 * Amplitude and time of samples with their standard uncertainty.
 * @customfunction APPLY_FILTER_U
 * @param samples Samples of the pulse, a range.
 * @param amplitude_weights Amplitude weights, same length as samples.
 * @param time_weights Time weights, same length as samples.
 * @param std_dev Standard uncertainty of the samples: one cell, or one cell for each sample.
 * @returns Two rows: amplitude and time; their standard uncertainty.
 */
export function applyFilterU(
  samples: number[][],
  amplitude_weights: number[][],
  time_weights: number[][],
  std_dev: number[][],
): number[][] {
  const r = call(() =>
    engine().applyFilterU(
      flat(samples),
      flat(amplitude_weights),
      flat(time_weights),
      sdOf(std_dev),
    ),
  );
  return [[...r.value], [...r.stdDev]];
}

/**
 * Convolution of a jet image with a kernel.
 * @customfunction JET_IMAGE_FILTER
 * @param image Image, rows by columns, finite values.
 * @param kernel Kernel, rows by columns, finite values.
 * @returns The filtered image, same shape as image.
 */
export function jetImageFilter(image: number[][], kernel: number[][]): number[][] {
  const shape = shapeOf("image", image);
  const out = call(() =>
    engine().jetImageFilter(flat(image), shape, flat(kernel), shapeOf("kernel", kernel)),
  );
  return reshape(out, shape[1]);
}

/**
 * Convolution of a jet image with a kernel, with standard uncertainty.
 * @customfunction JET_IMAGE_FILTER_U
 * @param image Image, rows by columns, finite values.
 * @param std_dev Standard uncertainty of the pixels: one cell, or the shape of image.
 * @param kernel Kernel, rows by columns, finite values.
 * @returns Two blocks of the shape of image, one above the other: the image, then its standard uncertainty.
 */
export function jetImageFilterU(
  image: number[][],
  std_dev: number[][],
  kernel: number[][],
): number[][] {
  const shape = shapeOf("image", image);
  const r = call(() =>
    engine().jetImageFilterU(
      flat(image),
      sdOf(std_dev),
      shape,
      flat(kernel),
      shapeOf("kernel", kernel),
    ),
  );
  return [...reshape(r.value, shape[1]), ...reshape(r.stdDev, shape[1])];
}

/**
 * Length of the work space of the Gauss smearing.
 * @customfunction SMEAR_SCRATCH_LEN
 * @param n Number of samples, a whole number from 0.
 * @param step Distance between samples, finite, above 0, in the unit of x.
 * @param resolution Width sigma of the Gauss, finite, 0 or more, in the unit of x.
 * @returns Number of work values, a count.
 */
export function smearScratchLen(n: number, step: number, resolution: number): number {
  return call(() => engine().smearScratchLen(count("n", n), step, resolution));
}

/**
 * Length of the work space of the smearing with a kernel.
 * @customfunction SMEAR_KERNEL_SCRATCH_LEN
 * @param n Number of samples, a whole number from 0.
 * @param kernel_len Number of kernel values, a whole number from 0.
 * @returns Number of work values, a count.
 */
export function smearKernelScratchLen(n: number, kernel_len: number): number {
  return call(() => engine().smearKernelScratchLen(count("n", n), count("kernel_len", kernel_len)));
}

/**
 * Smear a density with a Gauss resolution.
 * @customfunction SMEAR
 * @param density Density, one value for each sample, a range.
 * @param step Distance between samples, finite, above 0, in the unit of x.
 * @param resolution Width sigma of the Gauss, finite, 0 or more, in the unit of x.
 * @returns A column of the smeared density, in the unit of density.
 */
export function smear(density: number[][], step: number, resolution: number): number[][] {
  return call(() => column(engine().smear(flat(density), step, resolution)));
}

/**
 * Smear a density with a kernel.
 * @customfunction SMEAR_KERNEL
 * @param density Density, one value for each sample, a range.
 * @param kernel Kernel values, a range.
 * @returns A column of the smeared density, in the unit of density.
 */
export function smearKernel(density: number[][], kernel: number[][]): number[][] {
  return call(() => column(engine().smearKernel(flat(density), flat(kernel))));
}

/**
 * Smear a density with a Gauss resolution, with standard uncertainty.
 * @customfunction SMEAR_U
 * @param density Density, one value for each sample, a range.
 * @param std_dev Standard uncertainty of the density: one cell, or one cell for each sample.
 * @param step Distance between samples, finite, above 0, in the unit of x.
 * @param resolution Width sigma of the Gauss, finite, 0 or more, in the unit of x.
 * @returns A column of rows: smeared density and standard uncertainty, in the unit of density.
 */
export function smearU(
  density: number[][],
  std_dev: number[][],
  step: number,
  resolution: number,
): number[][] {
  return call(() => pairs(engine().smearU(flat(density), sdOf(std_dev), step, resolution)));
}

/**
 * Smear a density with a kernel, with standard uncertainty.
 * @customfunction SMEAR_KERNEL_U
 * @param density Density, one value for each sample, a range.
 * @param std_dev Standard uncertainty of the density: one cell, or one cell for each sample.
 * @param kernel Kernel values, a range.
 * @returns A column of rows: smeared density and standard uncertainty, in the unit of density.
 */
export function smearKernelU(
  density: number[][],
  std_dev: number[][],
  kernel: number[][],
): number[][] {
  return call(() => pairs(engine().smearKernelU(flat(density), sdOf(std_dev), flat(kernel))));
}

/**
 * Tune of a beam from the turn-by-turn signal.
 * @customfunction BEAM_TUNE
 * @param turns Position at each turn, a range, finite.
 * @returns Tune, in oscillations per turn.
 */
export function beamTune(turns: number[][]): number {
  return call(() => engine().beamTune(flat(turns)));
}

/**
 * Tune of a beam with its standard uncertainty.
 * @customfunction BEAM_TUNE_U
 * @param turns Position at each turn, a range, finite.
 * @param std_dev Standard uncertainty of the positions: one cell, or one cell for each turn.
 * @returns One row: tune and standard uncertainty, in oscillations per turn.
 */
export function beamTuneU(turns: number[][], std_dev: number[][]): number[][] {
  const r = call(() => engine().beamTuneU(flat(turns), sdOf(std_dev)));
  return [[r.value, r.stdDev]];
}

/**
 * Wiener deconvolution of a signal.
 * @customfunction WIENER_DECONVOLVE
 * @param data Measured samples, a range.
 * @param response Response of the system, same length as data.
 * @param noise_power Noise power, same length as data, 0 or more.
 * @param signal_power Signal power, same length as data, 0 or more.
 * @returns A column of the deconvolved samples, in the unit of data.
 */
export function wienerDeconvolve(
  data: number[][],
  response: number[][],
  noise_power: number[][],
  signal_power: number[][],
): number[][] {
  const r = call(() =>
    engine().wienerDeconvolve(flat(data), flat(response), flat(noise_power), flat(signal_power)),
  );
  return column(r);
}

/**
 * Wiener deconvolution with standard uncertainty.
 * @customfunction WIENER_DECONVOLVE_U
 * @param data Measured samples, a range.
 * @param response Response of the system, same length as data.
 * @param noise_power Noise power, same length as data, 0 or more.
 * @param signal_power Signal power, same length as data, 0 or more.
 * @param std_dev Standard uncertainty of data: one cell, or one cell for each sample.
 * @returns A column of rows: deconvolved sample and standard uncertainty, in the unit of data.
 */
export function wienerDeconvolveU(
  data: number[][],
  response: number[][],
  noise_power: number[][],
  signal_power: number[][],
  std_dev: number[][],
): number[][] {
  const r = call(() =>
    engine().wienerDeconvolveU(
      flat(data),
      flat(response),
      flat(noise_power),
      flat(signal_power),
      sdOf(std_dev),
    ),
  );
  return pairs(r);
}
