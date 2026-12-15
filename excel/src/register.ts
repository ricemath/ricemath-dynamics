import { load } from "../../wasm/js/dynamics.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as f from "./functions.ts";

// The few Office.js names this page uses; no typings package is installed.
declare const Office: { onReady: (callback?: () => void) => Promise<unknown> };
declare const CustomFunctions: {
  associate: (id: string, fn: (...args: never[]) => unknown) => void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: Readonly<Record<string, string>>;
};

const MODULE = "ricemath_dynamics_wasm.wasm";

/** Every custom function id of functions.json and the function that implements it. */
export const FUNCTIONS = {
  FREE: f.free,
  CENTRAL: f.central,
  RAYLEIGH_COEFFICIENTS: f.rayleighCoefficients,
  RAYLEIGH_RATIO: f.rayleighRatio,
  ZETA_FROM_DECAY: f.zetaFromDecay,
  ZETA_FROM_HALF_POWER: f.zetaFromHalfPower,
  RAYLEIGH_DAMPING_MATRIX: f.rayleighDampingMatrix,
  MODAL_DAMPING_MATRIX: f.modalDampingMatrix,
  MODAL_DAMPING_RATIOS: f.modalDampingRatios,
  HARMONIC_RESPONSE: f.harmonicResponse,
  RESONANCE_PEAK: f.resonancePeak,
  MODES_WORK_LEN: f.modesWorkLen,
  MODES: f.modes,
  NEWMARK: f.newmark,
  NEWMARK_BILINEAR: f.newmarkBilinear,
  NEWMARK_MDOF_WORK_LEN: f.newmarkMdofWorkLen,
  NEWMARK_MDOF: f.newmarkMdof,
  PIECEWISE_EXACT: f.piecewiseExact,
  PIECEWISE_PEAK: f.piecewisePeak,
  ENERGY_HISTORY: f.energyHistory,
  INPUT_ENERGY_SPECTRUM: f.inputEnergySpectrum,
  PARTICIPATION: f.participation,
  SRSS: f.srss,
  CQC_CORRELATION: f.cqcCorrelation,
  CQC: f.cqc,
  MODAL_TIME_HISTORY: f.modalTimeHistory,
  MODAL_FORCE_FRF: f.modalForceFrf,
  MODAL_GROUND_FRF: f.modalGroundFrf,
  STEP_RESPONSE: f.stepResponse,
  RECTANGULAR_PULSE_RESPONSE: f.rectangularPulseResponse,
  RAMP_STEP_RESPONSE: f.rampStepResponse,
  HALF_SINE_PULSE_RESPONSE: f.halfSinePulseResponse,
  TRIANGULAR_PULSE_RESPONSE: f.triangularPulseResponse,
  RESPONSE_SPECTRUM: f.responseSpectrum,
  RESPONSE_SPECTRUM_TOTAL: f.responseSpectrumTotal,
  DUCTILITY_DEMAND: f.ductilityDemand,
  YIELD_STRENGTH_FOR_DUCTILITY: f.yieldStrengthForDuctility,
  CONSTANT_DUCTILITY_SPECTRUM: f.constantDuctilitySpectrum,
} as const;

const ERROR_KIND = { "#NUM!": "invalidNumber", "#N/A": "notAvailable", "#VALUE!": "invalidValue" };

await Office.onReady();
const response = await fetch(new URL(MODULE, document.baseURI));
if (!response.ok) {
  throw new Error(`cannot fetch ${MODULE}: HTTP ${String(response.status)}`);
}
setEngine(await load(await response.arrayBuffer()));
setErrorFactory((code, message) => {
  const kind = ERROR_KIND[code];
  return new CustomFunctions.Error(CustomFunctions.ErrorCode[kind] ?? kind, message);
});
for (const [id, fn] of Object.entries(FUNCTIONS)) {
  CustomFunctions.associate(id, fn as (...args: never[]) => unknown);
}
