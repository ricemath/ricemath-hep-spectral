// Example: the table that an Excel user sees for some HEPSPECTRAL formulas.
// Run: node --experimental-strip-types excel/examples/example.ts <path of the wasm file>
import { readFileSync } from "node:fs";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

/** Print a number with 12 significant digits. */
const digits = (x: number): string => x.toPrecision(12);

/** Show a result as an Excel cell: the value, or the error code and its message. */
function cell(run: () => number): string {
  try {
    return digits(run());
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
}

const path = process.argv[2];
if (path === undefined) throw new Error("usage: example.ts <path of the wasm file>");
await wrapper.init(readFileSync(path));
setEngine(wrapper);

const fit = [[1.5, 0.4, 0.2]];
const event = [
  [10, 0, 0],
  [-10, 0, 0],
];
const rows: [string, () => number][] = [
  ["=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:C1)", () => fn.langausPdf(1.2, fit)],
  ["=HEPSPECTRAL.LANGAUS_CDF(3, A1:C1)", () => fn.langausCdf(3, fit)],
  ["=HEPSPECTRAL.LANGAUS_MODE(A1:C1)", () => fn.langausMode(fit)],
  ["=INDEX(HEPSPECTRAL.FOX_WOLFRAM(A3:C4), 3)", () => fn.foxWolfram(event)[2]?.[0] ?? Number.NaN],
  ["=INDEX(HEPSPECTRAL.THRUST(A3:C4), 1)", () => fn.thrust(event)[0]?.[0] ?? Number.NaN],
  ["=HEPSPECTRAL.EVENT_ISOTROPY(A3:C4, 4)", () => fn.eventIsotropy(event, 4)],
  ["=HEPSPECTRAL.LANGAUS_PDF(1.2, A6:C6)", () => fn.langausPdf(1.2, [[1.5, 0, 0.2]])],
  ["=HEPSPECTRAL.LANGAUS_PDF(1.2, A1:B1)", () => fn.langausPdf(1.2, [[1.5, 0.4]])],
];
for (const [formula, run] of rows) console.log(`${formula.padEnd(44)} ${cell(run)}`);
