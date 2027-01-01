import type * as Wasm from "../../wasm/js/index.js";

/** The wrapper functions that the Excel functions call. */
export type Engine = Pick<
  typeof Wasm,
  | "langausPdf"
  | "langausCdf"
  | "langausPdfU"
  | "langausCdfU"
  | "langausMode"
  | "langausModeU"
  | "foxWolfram"
  | "foxWolframU"
  | "thrust"
  | "thrustU"
  | "sphericity"
  | "sphericityU"
  | "linearTensor"
  | "linearTensorU"
  | "eventIsotropyWorkLen"
  | "eventIsotropy"
  | "compoundPoissonScratchLen"
  | "compoundPoisson"
  | "compoundPoissonPanjer"
  | "compoundPoissonU"
  | "optimalFilter"
  | "applyFilter"
  | "applyFilterU"
  | "jetImageFilter"
  | "jetImageFilterU"
  | "smearScratchLen"
  | "smearKernelScratchLen"
  | "smear"
  | "smearKernel"
  | "smearU"
  | "smearKernelU"
  | "beamTune"
  | "beamTuneU"
  | "wienerDeconvolve"
  | "wienerDeconvolveU"
>;

/** The Excel error codes of the custom functions. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Engine | undefined;
let factory: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Set the engine: the wrapper module after its `init`. */
export function setEngine(value: Engine): void {
  current = value;
}

/** The engine. Throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) throw new Error("engine is not set: call setEngine first");
  return current;
}

/** Set the error factory (part 3 passes `CustomFunctions.Error`). */
export function setErrorFactory(value: ErrorFactory): void {
  factory = value;
}

function isWrapperError(e: unknown): e is { kind: number; argument: string; reason: string } {
  return (
    e instanceof Error &&
    e.name === "HepSpectralError" &&
    "kind" in e &&
    typeof e.kind === "number" &&
    "argument" in e &&
    typeof e.argument === "string" &&
    "reason" in e &&
    typeof e.reason === "string"
  );
}

/** Run a wrapper call. Maps a `HepSpectralError` to an Excel error; other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (e) {
    if (!isWrapperError(e)) throw e;
    if (e.kind === 1) throw factory("#NUM!", `${e.argument}: ${e.reason}`);
    throw factory("#VALUE!", `${e.argument}: ${e.reason}`);
  }
}
