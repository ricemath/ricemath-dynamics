import { DynamicsError } from "../../wasm/js/dynamics.js";
import type { Notes, UFields, UOut } from "../../wasm/js/dynamics.d.ts";
import { call, cellError, engine } from "./engine.ts";

// A cell of a result row: a number, a note text or an Excel error.
export type Cell = number | string | Error;

// An empty or missing standard deviation cell counts as 0 (an exact input).
function sd(x: unknown): number {
  return x === null || x === undefined || x === "" ? 0 : Number(x);
}

function measured(value: number, dev: unknown): { value: number; stdDev: number } {
  return { value, stdDev: sd(dev) };
}

function note(input: string | undefined): string {
  return input === undefined
    ? ""
    : `near_limit: ${input} is within 2 standard deviations of its limit`;
}

function row(out: UOut | null | undefined, input: string | undefined, why: string): Cell[] {
  if (out === null || out === undefined) {
    return [cellError("#N/A", why), cellError("#N/A", why), why];
  }
  return [out.value, out.stdDev, note(input)];
}

function rows<K extends string>(r: UFields<K>, keys: readonly K[]): Cell[][] {
  return keys.map((key) =>
    row(
      r[key],
      r.warnings.find((w) => w.output === key)?.input,
      r.unavailable[key] ?? "unavailable",
    ),
  );
}

function scalar(r: UOut & Notes): Cell[][] {
  return [row(r, r.warnings[0]?.input, "unavailable")];
}

function whole(x: number, name: string): number {
  if (!Number.isInteger(x) || x < 0 || x > 16777216) {
    throw new DynamicsError(1, "invalid_input", name, "must be a whole number from 0 to 16777216");
  }
  return x;
}

/**
 * Free vibration of an oscillator with the standard deviation of each input.
 * @customfunction FREE_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param u0 Initial displacement in length units.
 * @param v0 Initial velocity in length units per second.
 * @param t Time in seconds, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdU0 Standard deviation of u0 in length units; an empty cell counts as 0.
 * @param sdV0 Standard deviation of v0 in length units per second; an empty cell counts as 0.
 * @param sdT Standard deviation of t in seconds; an empty cell counts as 0.
 * @returns Three rows (u, v, a): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function freeU(
  omega: number,
  zeta: number,
  u0: number,
  v0: number,
  t: number,
  sdOmega: number,
  sdZeta: number,
  sdU0: number,
  sdV0: number,
  sdT: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.freeResponse(
      measured(omega, sdOmega),
      measured(zeta, sdZeta),
      measured(u0, sdU0),
      measured(v0, sdV0),
      measured(t, sdT),
    ),
  );
  return rows(r, ["u", "v", "a"]);
}

/**
 * Rayleigh damping coefficients a0 and a1 with the standard deviation of each input.
 * @customfunction RAYLEIGH_COEFFICIENTS_U
 * @param omegaI First circular frequency in rad/s, above 0.
 * @param omegaJ Second circular frequency in rad/s, above 0.
 * @param zetaI Damping ratio at the first frequency, dimensionless.
 * @param zetaJ Damping ratio at the second frequency, dimensionless.
 * @param sdOmegaI Standard deviation of omegaI in rad/s; an empty cell counts as 0.
 * @param sdOmegaJ Standard deviation of omegaJ in rad/s; an empty cell counts as 0.
 * @param sdZetaI Standard deviation of zetaI; an empty cell counts as 0.
 * @param sdZetaJ Standard deviation of zetaJ; an empty cell counts as 0.
 * @returns Two rows (a0, a1): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function rayleighCoefficientsU(
  omegaI: number,
  omegaJ: number,
  zetaI: number,
  zetaJ: number,
  sdOmegaI: number,
  sdOmegaJ: number,
  sdZetaI: number,
  sdZetaJ: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.rayleighCoefficients(
      measured(omegaI, sdOmegaI),
      measured(omegaJ, sdOmegaJ),
      measured(zetaI, sdZetaI),
      measured(zetaJ, sdZetaJ),
    ),
  );
  return rows(r, ["a0", "a1"]);
}

/**
 * Damping ratio that Rayleigh damping gives at one frequency, with the standard deviation of each input.
 * @customfunction RAYLEIGH_RATIO_U
 * @param a0 Mass-proportional coefficient in 1/s.
 * @param a1 Stiffness-proportional coefficient in s.
 * @param omega Circular frequency in rad/s, above 0.
 * @param sdA0 Standard deviation of a0 in 1/s; an empty cell counts as 0.
 * @param sdA1 Standard deviation of a1 in s; an empty cell counts as 0.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @returns One row: value, standard deviation, note. The note is empty or has the near_limit warning.
 */
export function rayleighRatioU(
  a0: number,
  a1: number,
  omega: number,
  sdA0: number,
  sdA1: number,
  sdOmega: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.rayleighRatio(measured(a0, sdA0), measured(a1, sdA1), measured(omega, sdOmega)),
  );
  return scalar(r);
}

/**
 * Damping ratio from the decay of free vibration peaks, with the standard deviation of each measured input.
 * @customfunction ZETA_FROM_DECAY_U
 * @param uFirst First peak amplitude in length units, above 0.
 * @param uLast Last peak amplitude in length units, above 0 and no greater than uFirst.
 * @param cycles Number of cycles between the peaks, a whole number from 1 to 16777216; an exact input with no standard deviation.
 * @param sdUFirst Standard deviation of uFirst in length units; an empty cell counts as 0.
 * @param sdULast Standard deviation of uLast in length units; an empty cell counts as 0.
 * @returns One row: value, standard deviation, note. The note is empty or has the near_limit warning.
 */
export function zetaFromDecayU(
  uFirst: number,
  uLast: number,
  cycles: number,
  sdUFirst: number,
  sdULast: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.zetaFromDecay(
      measured(uFirst, sdUFirst),
      measured(uLast, sdULast),
      whole(cycles, "cycles"),
    ),
  );
  return scalar(r);
}

/**
 * Damping ratio from the half-power bandwidth, with the standard deviation of each input.
 * @customfunction ZETA_FROM_HALF_POWER_U
 * @param f1 Lower half-power frequency in Hz, above 0.
 * @param f2 Upper half-power frequency in Hz, above f1.
 * @param sdF1 Standard deviation of f1 in Hz; an empty cell counts as 0.
 * @param sdF2 Standard deviation of f2 in Hz; an empty cell counts as 0.
 * @returns One row: value, standard deviation, note. The note is empty or has the near_limit warning.
 */
export function zetaFromHalfPowerU(f1: number, f2: number, sdF1: number, sdF2: number): Cell[][] {
  const r = call(() => engine().f64.zetaFromHalfPower(measured(f1, sdF1), measured(f2, sdF2)));
  return scalar(r);
}

/**
 * Steady-state harmonic response with the standard deviation of each input.
 * @customfunction HARMONIC_RESPONSE_U
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param r Frequency ratio, dimensionless, 0 or more.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdR Standard deviation of r; an empty cell counts as 0.
 * @returns Five rows (rd, phase, rv, ra, tr): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function harmonicResponseU(zeta: number, r: number, sdZeta: number, sdR: number): Cell[][] {
  const h = call(() => engine().f64.harmonicResponse(measured(zeta, sdZeta), measured(r, sdR)));
  return rows(h, ["rd", "phase", "rv", "ra", "tr"]);
}

/**
 * Resonance peak of the displacement amplification with the standard deviation of the input.
 * @customfunction RESONANCE_PEAK_U
 * @param zeta Damping ratio, dimensionless, above 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @returns Two rows (r, rd): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function resonancePeakU(zeta: number, sdZeta: number): Cell[][] {
  const p = call(() => engine().f64.resonancePeak(measured(zeta, sdZeta)));
  return rows(p, ["r", "rd"]);
}

/**
 * CQC correlation coefficient with the standard deviation of each input.
 * @customfunction CQC_CORRELATION_U
 * @param beta Frequency ratio of two modes, dimensionless, above 0.
 * @param zeta Damping ratio, dimensionless, above 0.
 * @param sdBeta Standard deviation of beta; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @returns One row: value, standard deviation, note. The note is empty or has the near_limit warning.
 */
export function cqcCorrelationU(
  beta: number,
  zeta: number,
  sdBeta: number,
  sdZeta: number,
): Cell[][] {
  const r = call(() => engine().f64.cqcCorrelation(measured(beta, sdBeta), measured(zeta, sdZeta)));
  return scalar(r);
}

/**
 * Step load response with the standard deviation of each input.
 * @customfunction STEP_RESPONSE_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param t Time in seconds, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdT Standard deviation of t in seconds; an empty cell counts as 0.
 * @returns Two rows (u, v): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function stepResponseU(
  omega: number,
  zeta: number,
  t: number,
  sdOmega: number,
  sdZeta: number,
  sdT: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.stepResponse(measured(omega, sdOmega), measured(zeta, sdZeta), measured(t, sdT)),
  );
  return rows(r, ["u", "v"]);
}

/**
 * Rectangular pulse response with the standard deviation of each input.
 * @customfunction RECTANGULAR_PULSE_RESPONSE_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param td Pulse duration in seconds, above 0.
 * @param t Time in seconds, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdTd Standard deviation of td in seconds; an empty cell counts as 0.
 * @param sdT Standard deviation of t in seconds; an empty cell counts as 0.
 * @returns Two rows (u, v): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function rectangularPulseResponseU(
  omega: number,
  zeta: number,
  td: number,
  t: number,
  sdOmega: number,
  sdZeta: number,
  sdTd: number,
  sdT: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.rectangularPulseResponse(
      measured(omega, sdOmega),
      measured(zeta, sdZeta),
      measured(td, sdTd),
      measured(t, sdT),
    ),
  );
  return rows(r, ["u", "v"]);
}

/**
 * Ramp step response with the standard deviation of each input.
 * @customfunction RAMP_STEP_RESPONSE_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param tr Rise time in seconds, above 0.
 * @param t Time in seconds, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdTr Standard deviation of tr in seconds; an empty cell counts as 0.
 * @param sdT Standard deviation of t in seconds; an empty cell counts as 0.
 * @returns Two rows (u, v): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function rampStepResponseU(
  omega: number,
  zeta: number,
  tr: number,
  t: number,
  sdOmega: number,
  sdZeta: number,
  sdTr: number,
  sdT: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.rampStepResponse(
      measured(omega, sdOmega),
      measured(zeta, sdZeta),
      measured(tr, sdTr),
      measured(t, sdT),
    ),
  );
  return rows(r, ["u", "v"]);
}

/**
 * Half-sine pulse response with the standard deviation of each input.
 * @customfunction HALF_SINE_PULSE_RESPONSE_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param td Pulse duration in seconds, above 0.
 * @param t Time in seconds, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdTd Standard deviation of td in seconds; an empty cell counts as 0.
 * @param sdT Standard deviation of t in seconds; an empty cell counts as 0.
 * @returns Two rows (u, v): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function halfSinePulseResponseU(
  omega: number,
  zeta: number,
  td: number,
  t: number,
  sdOmega: number,
  sdZeta: number,
  sdTd: number,
  sdT: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.halfSinePulseResponse(
      measured(omega, sdOmega),
      measured(zeta, sdZeta),
      measured(td, sdTd),
      measured(t, sdT),
    ),
  );
  return rows(r, ["u", "v"]);
}

/**
 * Triangular pulse response with the standard deviation of each input.
 * @customfunction TRIANGULAR_PULSE_RESPONSE_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param td Pulse duration in seconds, above 0.
 * @param t Time in seconds, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @param sdTd Standard deviation of td in seconds; an empty cell counts as 0.
 * @param sdT Standard deviation of t in seconds; an empty cell counts as 0.
 * @returns Two rows (u, v): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function triangularPulseResponseU(
  omega: number,
  zeta: number,
  td: number,
  t: number,
  sdOmega: number,
  sdZeta: number,
  sdTd: number,
  sdT: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.triangularPulseResponse(
      measured(omega, sdOmega),
      measured(zeta, sdZeta),
      measured(td, sdTd),
      measured(t, sdT),
    ),
  );
  return rows(r, ["u", "v"]);
}

/**
 * Natural frequency and damping ratio from the period, with the standard deviation of each input.
 * @customfunction SDOF_FROM_PERIOD_U
 * @param period Natural period in seconds, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param sdPeriod Standard deviation of period in seconds; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @returns Two rows (omega, zeta): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function sdofFromPeriodU(
  period: number,
  zeta: number,
  sdPeriod: number,
  sdZeta: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.sdofFromPeriod(measured(period, sdPeriod), measured(zeta, sdZeta)),
  );
  return rows(r, ["omega", "zeta"]);
}

/**
 * Natural frequency and damping ratio from mass, stiffness and damping, with the standard deviation of each input.
 * @customfunction SDOF_FROM_MASS_STIFFNESS_U
 * @param m Mass, above 0.
 * @param k Stiffness, above 0.
 * @param c Viscous damping coefficient, 0 or more.
 * @param sdM Standard deviation of m; an empty cell counts as 0.
 * @param sdK Standard deviation of k; an empty cell counts as 0.
 * @param sdC Standard deviation of c; an empty cell counts as 0.
 * @returns Two rows (omega, zeta): value, standard deviation, note. The note is empty or has the near_limit warning; an unavailable output has #N/A and the reason.
 */
export function sdofFromMassStiffnessU(
  m: number,
  k: number,
  c: number,
  sdM: number,
  sdK: number,
  sdC: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.sdofFromMassStiffness(
      measured(m, sdM),
      measured(k, sdK),
      measured(c, sdC),
    ),
  );
  return rows(r, ["omega", "zeta"]);
}

/**
 * Natural period with the standard deviation of each input.
 * @customfunction SDOF_PERIOD_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @returns One row: value, standard deviation, note. The note is empty or has the near_limit warning.
 */
export function sdofPeriodU(
  omega: number,
  zeta: number,
  sdOmega: number,
  sdZeta: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.sdofPeriod(measured(omega, sdOmega), measured(zeta, sdZeta)),
  );
  return scalar(r);
}

/**
 * Damped circular frequency with the standard deviation of each input; the value is 0 for overdamping.
 * @customfunction SDOF_DAMPED_OMEGA_U
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param sdOmega Standard deviation of omega in rad/s; an empty cell counts as 0.
 * @param sdZeta Standard deviation of zeta; an empty cell counts as 0.
 * @returns One row: value, standard deviation, note. The note is empty or has the near_limit warning.
 */
export function sdofDampedOmegaU(
  omega: number,
  zeta: number,
  sdOmega: number,
  sdZeta: number,
): Cell[][] {
  const r = call(() =>
    engine().f64.sdofDampedOmega(measured(omega, sdOmega), measured(zeta, sdZeta)),
  );
  return scalar(r);
}
