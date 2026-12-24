import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/dynamics.js";
import { setEngine } from "../src/engine.ts";
import * as u from "../src/uncertain.ts";
setEngine(await load(await readFile("target/wasm/ricemath_dynamics_wasm.wasm")));
const ex: [string, string, number[]][] = [
  ["FREE_U", "freeU", [2, 0.05, 1, 0, 1, 0, 0.002, 0.01, 0, 0.01]],
  ["RAYLEIGH_COEFFICIENTS_U", "rayleighCoefficientsU", [6, 20, 0.05, 0.03, 0.1, 0.1, 0.002, 0.002]],
  ["RAYLEIGH_RATIO_U", "rayleighRatioU", [0.1, 0.02, 3, 0.005, 0.001, 0.1]],
  ["ZETA_FROM_DECAY_U", "zetaFromDecayU", [1, 0.5, 3, 0.01, 0.01]],
  ["ZETA_FROM_HALF_POWER_U", "zetaFromHalfPowerU", [9, 11, 0.1, 0.1]],
  ["HARMONIC_RESPONSE_U", "harmonicResponseU", [0.05, 0.5, 0.002, 0.01]],
  ["RESONANCE_PEAK_U", "resonancePeakU", [0.05, 0.002]],
  ["CQC_CORRELATION_U", "cqcCorrelationU", [1.2, 0.05, 0.01, 0.002]],
  ["STEP_RESPONSE_U", "stepResponseU", [2, 0.05, 1, 0.05, 0.002, 0.01]],
  ["RECTANGULAR_PULSE_RESPONSE_U", "rectangularPulseResponseU", [2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01]],
  ["RAMP_STEP_RESPONSE_U", "rampStepResponseU", [2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01]],
  ["HALF_SINE_PULSE_RESPONSE_U", "halfSinePulseResponseU", [2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01]],
  ["TRIANGULAR_PULSE_RESPONSE_U", "triangularPulseResponseU", [2, 0.05, 0.5, 1, 0.05, 0.002, 0.01, 0.01]],
];
const f = u as unknown as Record<string, (...a: number[]) => (number | string | Error)[][]>;
for (const [id, fn, a] of ex) {
  const rows = f[fn]!(...a).map((row) =>
    row.map((v) => (typeof v === "number" ? v.toPrecision(12) : v instanceof Error ? v.message : v)).filter((c) => c !== "").join(" "),
  );
  console.log("=DYNAMICS." + id + "(" + a.join(", ") + ") -> " + rows.join(" ; "));
}
