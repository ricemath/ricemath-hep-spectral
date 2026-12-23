import { init, smear, smearU, langausPdf, foxWolfram, HepSpectralError, type WithStdDev } from "../index.js";
await init();
const a: Float64Array = smear([1, 2, 3], 0.25, 0.5);
const b: WithStdDev<Float64Array> = smear([1, 2, 3], 0.25, 0.5, 0.1);
const c: WithStdDev<Float64Array> = smearU(new Float64Array(3), [0.1, 0.1, 0.1], 0.25, 0.5);
const d: number = langausPdf(1, { location: 0, width: 1, sigma: 0.5 });
const e: Float64Array = foxWolfram([[1, 2, 3]], 7);
try { void [a, b, c, d, e]; } catch (error) { if (error instanceof HepSpectralError) console.log(error.argument, error.reason); }
