import * as wrapper from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as fn from "./functions.ts";

/** The few parts of Office.js that this page uses. */
interface OfficeGlobal {
  onReady(callback: () => void): Promise<unknown>;
}
interface CustomFunctionsGlobal {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
}
declare const Office: OfficeGlobal | undefined;
declare const CustomFunctions: CustomFunctionsGlobal;

/** Every function id and its implementation: one map. */
export const FUNCTION_MAP: Readonly<Record<string, (...args: never[]) => unknown>> = {
  LANGAUS_PDF: fn.langausPdf,
  LANGAUS_CDF: fn.langausCdf,
  LANGAUS_PDF_U: fn.langausPdfU,
  LANGAUS_CDF_U: fn.langausCdfU,
  LANGAUS_MODE: fn.langausMode,
  LANGAUS_MODE_U: fn.langausModeU,
  FOX_WOLFRAM: fn.foxWolfram,
  FOX_WOLFRAM_U: fn.foxWolframU,
  THRUST: fn.thrust,
  THRUST_U: fn.thrustU,
  SPHERICITY: fn.sphericity,
  SPHERICITY_U: fn.sphericityU,
  LINEAR_TENSOR: fn.linearTensor,
  LINEAR_TENSOR_U: fn.linearTensorU,
  EVENT_ISOTROPY_WORK_LEN: fn.eventIsotropyWorkLen,
  EVENT_ISOTROPY: fn.eventIsotropy,
  COMPOUND_POISSON_SCRATCH_LEN: fn.compoundPoissonScratchLen,
  COMPOUND_POISSON: fn.compoundPoisson,
  COMPOUND_POISSON_PANJER: fn.compoundPoissonPanjer,
  COMPOUND_POISSON_U: fn.compoundPoissonU,
  OPTIMAL_FILTER: fn.optimalFilter,
  APPLY_FILTER: fn.applyFilter,
  APPLY_FILTER_U: fn.applyFilterU,
  JET_IMAGE_FILTER: fn.jetImageFilter,
  JET_IMAGE_FILTER_U: fn.jetImageFilterU,
  SMEAR_SCRATCH_LEN: fn.smearScratchLen,
  SMEAR_KERNEL_SCRATCH_LEN: fn.smearKernelScratchLen,
  SMEAR: fn.smear,
  SMEAR_KERNEL: fn.smearKernel,
  SMEAR_U: fn.smearU,
  SMEAR_KERNEL_U: fn.smearKernelU,
  BEAM_TUNE: fn.beamTune,
  BEAM_TUNE_U: fn.beamTuneU,
  WIENER_DECONVOLVE: fn.wienerDeconvolve,
  WIENER_DECONVOLVE_U: fn.wienerDeconvolveU,
};

const WASM_URL = new URL("./ricemath_hep_spectral_wasm.wasm", import.meta.url);

async function start(): Promise<void> {
  await wrapper.init(WASM_URL);
  setEngine(wrapper);
  const codes: Record<ExcelErrorCode, string> = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message) => new CustomFunctions.Error(codes[code], message));
  for (const [id, f] of Object.entries(FUNCTION_MAP)) CustomFunctions.associate(id, f);
}

if (typeof Office !== "undefined") {
  await Office.onReady(() => {
    void start();
  });
}
