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
