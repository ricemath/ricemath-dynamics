import { DynamicsError } from "../../wasm/js/dynamics.js";
import { call, engine } from "./engine.ts";

/**
 * Free vibration of a single-degree-of-freedom oscillator with initial state.
 * @customfunction FREE
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param u0 Initial displacement in length units.
 * @param v0 Initial velocity in length units per second.
 * @param t Time in seconds, 0 or more.
 * @returns One row: displacement u, velocity v, acceleration a.
 */
export function free(omega: number, zeta: number, u0: number, v0: number, t: number): number[][] {
  const r = call(() => engine().f64.freeResponse(omega, zeta, u0, v0, t));
  return [[r.u, r.v, r.a]];
}

/**
 * Central difference time stepping of a damped oscillator under a load history.
 * @customfunction CENTRAL
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param dt Time step in seconds, above 0.
 * @param u0 Initial displacement in length units.
 * @param v0 Initial velocity in length units per second.
 * @param p Load per unit mass in length/s2, a nonempty finite range read row by row.
 * @returns A column of u, v, a per step: length, length/s, length/s2.
 */
export function central(
  omega: number,
  zeta: number,
  dt: number,
  u0: number,
  v0: number,
  p: number[][],
): number[][] {
  const out = call(() => engine().f64.centralDifference(omega, zeta, dt, u0, v0, p.flat()));
  return Array.from(out, (x) => [x]);
}

/**
 * Rayleigh damping coefficients a0 and a1 that give two target damping ratios.
 * @customfunction RAYLEIGH_COEFFICIENTS
 * @param omegaI First circular frequency in rad/s, above 0.
 * @param omegaJ Second circular frequency in rad/s, above 0.
 * @param zetaI Damping ratio at the first frequency, dimensionless.
 * @param zetaJ Damping ratio at the second frequency, dimensionless.
 * @returns One row: a0 in 1/s, a1 in s.
 */
export function rayleighCoefficients(
  omegaI: number,
  omegaJ: number,
  zetaI: number,
  zetaJ: number,
): number[][] {
  const r = call(() => engine().f64.rayleighCoefficients(omegaI, omegaJ, zetaI, zetaJ));
  return [[r.a0, r.a1]];
}

/**
 * Damping ratio that Rayleigh damping gives at one frequency.
 * @customfunction RAYLEIGH_RATIO
 * @param a0 Mass-proportional coefficient in 1/s.
 * @param a1 Stiffness-proportional coefficient in s.
 * @param omega Circular frequency in rad/s, above 0.
 * @returns Damping ratio, dimensionless.
 */
export function rayleighRatio(a0: number, a1: number, omega: number): number {
  return call(() => engine().f64.rayleighRatio(a0, a1, omega));
}

function whole(x: number, name: string): number {
  if (!Number.isInteger(x) || x < 0 || x > 16777216) {
    throw new DynamicsError(1, "invalid_input", name, "must be a whole number from 0 to 16777216");
  }
  return x;
}

function column(v: ArrayLike<number>): number[][] {
  return Array.from(v, (x) => [x]);
}

/**
 * Damping ratio from the decay of free vibration peaks.
 * @customfunction ZETA_FROM_DECAY
 * @param uFirst First peak amplitude in length units, above 0.
 * @param uLast Last peak amplitude in length units, above 0 and no greater than uFirst.
 * @param cycles Number of cycles between the peaks, a whole number from 1 to 16777216.
 * @returns Damping ratio, dimensionless.
 */
export function zetaFromDecay(uFirst: number, uLast: number, cycles: number): number {
  return call(() => engine().f64.zetaFromDecay(uFirst, uLast, whole(cycles, "cycles")));
}

/**
 * Damping ratio from the half-power bandwidth.
 * @customfunction ZETA_FROM_HALF_POWER
 * @param f1 Lower half-power frequency in Hz, above 0.
 * @param f2 Upper half-power frequency in Hz, above f1.
 * @returns Damping ratio, dimensionless.
 */
export function zetaFromHalfPower(f1: number, f2: number): number {
  return call(() => engine().f64.zetaFromHalfPower(f1, f2));
}

/**
 * Rayleigh damping matrix C = a0 M + a1 K.
 * @customfunction RAYLEIGH_DAMPING_MATRIX
 * @param a0 Mass-proportional coefficient in 1/s.
 * @param a1 Stiffness-proportional coefficient in s.
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @param m Mass matrix in mass units, a finite n by n range.
 * @param k Stiffness matrix in force/length, a finite n by n range.
 * @returns A column of n*n damping entries in mass/s, in row-major order.
 */
export function rayleighDampingMatrix(
  a0: number,
  a1: number,
  n: number,
  m: number[][],
  k: number[][],
): number[][] {
  const f = engine().f64;
  return column(call(() => f.rayleighDampingMatrix(a0, a1, whole(n, "n"), m.flat(), k.flat())));
}

/**
 * Damping matrix from modal damping ratios.
 * @customfunction MODAL_DAMPING_MATRIX
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @param m Mass matrix in mass units, a finite n by n range.
 * @param phi Mass-normalized mode shapes in 1/sqrt(mass), a finite n by n range.
 * @param omega2 Squared circular frequencies in rad2/s2, n finite values above 0.
 * @param zeta Modal damping ratios, dimensionless, n finite values of 0 or more.
 * @returns A column of n*n damping entries in mass/s, in row-major order.
 */
export function modalDampingMatrix(
  n: number,
  m: number[][],
  phi: number[][],
  omega2: number[][],
  zeta: number[][],
): number[][] {
  const f = engine().f64;
  const [fm, fp, fo, fz] = [m, phi, omega2, zeta].map((x) => x.flat());
  return column(
    call(() => f.modalDampingMatrix(whole(n, "n"), fm ?? [], fp ?? [], fo ?? [], fz ?? [])),
  );
}

/**
 * Modal damping ratios of a damping matrix.
 * @customfunction MODAL_DAMPING_RATIOS
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @param c Damping matrix in mass/s, a finite n by n range.
 * @param phi Mass-normalized mode shapes in 1/sqrt(mass), a finite n by n range.
 * @param omega2 Squared circular frequencies in rad2/s2, n finite values above 0.
 * @returns A column of n damping ratios, dimensionless.
 */
export function modalDampingRatios(
  n: number,
  c: number[][],
  phi: number[][],
  omega2: number[][],
): number[][] {
  const f = engine().f64;
  return column(
    call(() => f.modalDampingRatios(whole(n, "n"), c.flat(), phi.flat(), omega2.flat())),
  );
}

/**
 * Steady-state response of a damped oscillator to harmonic load.
 * @customfunction HARMONIC_RESPONSE
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param r Frequency ratio, dimensionless, 0 or more.
 * @returns One row: rd, phase in rad, rv, ra, tr (dimensionless factors).
 */
export function harmonicResponse(zeta: number, r: number): number[][] {
  const h = call(() => engine().f64.harmonicResponse(zeta, r));
  return [[h.rd, h.phase, h.rv, h.ra, h.tr]];
}

/**
 * Peak of the displacement amplification factor.
 * @customfunction RESONANCE_PEAK
 * @param zeta Damping ratio, dimensionless, above 0.
 * @returns One row: frequency ratio r and amplification rd, dimensionless.
 */
export function resonancePeak(zeta: number): number[][] {
  const p = call(() => engine().f64.resonancePeak(zeta));
  return [[p.r, p.rd]];
}

/**
 * Length of the work area that MODES needs.
 * @customfunction MODES_WORK_LEN
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @returns Number of values.
 */
export function modesWorkLen(n: number): number {
  return call(() => engine().f64.modesWorkLen(whole(n, "n")));
}

/**
 * Squared circular frequencies and mode shapes of K and M.
 * @customfunction MODES
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @param k Stiffness matrix in force/length, a finite n by n range.
 * @param m Mass matrix in mass units, a finite n by n range.
 * @returns A column: n values omega2 in rad2/s2, then the mode shapes row by row.
 */
export function modes(n: number, k: number[][], m: number[][]): number[][] {
  const f = engine().f64;
  return column(call(() => f.modes(whole(n, "n"), k.flat(), m.flat())));
}

/**
 * Newmark time stepping of a damped oscillator.
 * @customfunction NEWMARK
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param gamma Newmark gamma, dimensionless, finite and above 0.
 * @param beta Newmark beta, dimensionless, finite and above 0.
 * @param dt Time step in seconds, above 0.
 * @param u0 Initial displacement in length units.
 * @param v0 Initial velocity in length units per second.
 * @param p Load per unit mass in length/s2, a nonempty finite range read row by row.
 * @returns A column of u, v, a per step: length, length/s, length/s2.
 */
export function newmark(
  omega: number,
  zeta: number,
  gamma: number,
  beta: number,
  dt: number,
  u0: number,
  v0: number,
  p: number[][],
): number[][] {
  const f = engine().f64;
  return column(call(() => f.newmark(omega, zeta, gamma, beta, dt, u0, v0, p.flat())));
}

/**
 * Newmark time stepping of a bilinear oscillator.
 * @customfunction NEWMARK_BILINEAR
 * @param omega Initial circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param yieldForce Yield force per unit mass, above 0.
 * @param hardening Post-yield stiffness ratio, dimensionless, finite and between 0 and 1.
 * @param dt Time step in seconds, above 0.
 * @param p Load per unit mass in length/s2, a nonempty finite range read row by row.
 * @returns A column of u, v, a, fs per step: length, length/s, length/s2, force/mass.
 */
export function newmarkBilinear(
  omega: number,
  zeta: number,
  yieldForce: number,
  hardening: number,
  dt: number,
  p: number[][],
): number[][] {
  const f = engine().f64;
  return column(call(() => f.newmarkBilinear(omega, zeta, yieldForce, hardening, dt, p.flat())));
}

/**
 * Length of the work area that NEWMARK_MDOF needs.
 * @customfunction NEWMARK_MDOF_WORK_LEN
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @returns Number of values.
 */
export function newmarkMdofWorkLen(n: number): number {
  return call(() => engine().f64.newmarkMdofWorkLen(whole(n, "n")));
}

/**
 * Newmark time stepping of a multi-degree-of-freedom system.
 * @customfunction NEWMARK_MDOF
 * @param n Number of degrees of freedom, a whole number from 1 to 16777216.
 * @param dt Time step in seconds, above 0.
 * @param m Mass matrix in mass units, a finite n by n range.
 * @param c Damping matrix in mass/s, a finite n by n range.
 * @param k Stiffness matrix in force/length, a finite n by n range.
 * @param u0 Initial displacements in length units, n finite values.
 * @param v0 Initial velocities in length/s, n finite values.
 * @param p Force history, a nonempty finite range read row by row, n values per step.
 * @returns A column of u, v, a blocks per step in length, length/s, length/s2.
 */
export function newmarkMdof(
  n: number,
  dt: number,
  m: number[][],
  c: number[][],
  k: number[][],
  u0: number[][],
  v0: number[][],
  p: number[][],
): number[][] {
  const f = engine().f64;
  const [fm, fc, fk, fu, fv, fp] = [m, c, k, u0, v0, p].map((x) => x.flat());
  return column(
    call(() =>
      f.newmarkMdof(whole(n, "n"), dt, fm ?? [], fc ?? [], fk ?? [], fu ?? [], fv ?? [], fp ?? []),
    ),
  );
}

/**
 * Exact response of a damped oscillator to a piecewise linear load.
 * @customfunction PIECEWISE_EXACT
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param dt Time step in seconds, above 0.
 * @param u0 Initial displacement in length units.
 * @param v0 Initial velocity in length units per second.
 * @param p Load per unit mass in length/s2, a nonempty finite range read row by row.
 * @returns A column of u, v, a per step: length, length/s, length/s2.
 */
export function piecewiseExact(
  omega: number,
  zeta: number,
  dt: number,
  u0: number,
  v0: number,
  p: number[][],
): number[][] {
  const f = engine().f64;
  return column(call(() => f.piecewiseExact(omega, zeta, dt, u0, v0, p.flat())));
}

/**
 * Peak displacement of a damped oscillator under a piecewise linear load.
 * @customfunction PIECEWISE_PEAK
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param dt Time step in seconds, above 0.
 * @param p Load per unit mass in length/s2, a nonempty finite range read row by row.
 * @returns Peak absolute displacement in length units.
 */
export function piecewisePeak(omega: number, zeta: number, dt: number, p: number[][]): number {
  return call(() => engine().f64.piecewisePeak(omega, zeta, dt, p.flat()));
}

/**
 * Energy history of a damped oscillator under ground acceleration.
 * @customfunction ENERGY_HISTORY
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param dt Time step in seconds, above 0.
 * @param ag Ground acceleration in length/s2, a nonempty finite range read row by row.
 * @returns A column of kinetic, damping, strain, input energy per step, in length2/s2.
 */
export function energyHistory(omega: number, zeta: number, dt: number, ag: number[][]): number[][] {
  return column(call(() => engine().f64.energyHistory(omega, zeta, dt, ag.flat())));
}

/**
 * Input energy spectrum for a list of periods.
 * @customfunction INPUT_ENERGY_SPECTRUM
 * @param dt Time step in seconds, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @param periods Periods in seconds, above 0, a range read row by row.
 * @param ag Ground acceleration in length/s2, a nonempty finite range read row by row.
 * @returns A column of peak input energy (length2/s2), equivalent velocity (length/s) per period.
 */
export function inputEnergySpectrum(
  dt: number,
  zeta: number,
  periods: number[][],
  ag: number[][],
): number[][] {
  const t = periods.flat();
  const f = engine().f64;
  return column(call(() => f.inputEnergySpectrum(dt, zeta, t.length, t, ag.flat())));
}
type Range = number[][];
/** Participation factor and effective modal mass.
 * @customfunction PARTICIPATION
 * @param n Number of modes, a whole number from 1 to 16777216.
 * @param m Mass matrix in mass units, n by n finite values read row by row.
 * @param phi Mode shape in consistent units, n finite values; positive modal mass.
 * @param iota Influence vector, n finite dimensionless values.
 * @returns One row: gamma (inverse phi units), effective mass (mass). */
export function participation(n: number, m: Range, phi: Range, iota: Range): Range {
  const r = call(() =>
    engine().f64.participation(whole(n, "n"), m.flat(), phi.flat(), iota.flat()),
  );
  return [[r.gamma, r.mEff]];
}
/** Square root of the sum of squared modal responses.
 * @customfunction SRSS
 * @param r Modal responses in consistent units, nonempty and finite.
 * @returns Combined response in the units of r. */
export function srss(r: Range): number {
  return call(() => engine().f64.srss(r.flat()));
}
/** Correlation coefficient of two modes with common damping.
 * @customfunction CQC_CORRELATION
 * @param beta Frequency ratio, dimensionless, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and above 0.
 * @returns Dimensionless correlation coefficient. */
export function cqcCorrelation(beta: number, zeta: number): number {
  return call(() => engine().f64.cqcCorrelation(beta, zeta));
}
/** Complete quadratic combination of modal responses.
 * @customfunction CQC
 * @param zeta Damping ratio, dimensionless, finite and above 0.
 * @param r Modal responses in consistent units, nonempty and finite.
 * @param omega Modal circular frequencies in rad/s, positive finite values matching r.
 * @returns Combined response in the units of r. */
export function cqc(zeta: number, r: Range, omega: Range): number {
  return call(() => engine().f64.cqc(zeta, r.flat().length, r.flat(), omega.flat()));
}
/** Relative displacement history from modal superposition.
 * @customfunction MODAL_TIME_HISTORY
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param dt Sample interval in seconds, finite and above 0.
 * @param n Number of modes, a whole number from 1 to 16777216.
 * @param dof Degree of freedom, a whole number from 0 to n minus 1.
 * @param omega2 Squared modal frequencies in rad2/s2, n finite values above 0.
 * @param phi Mode shapes in 1/sqrt(mass), n by n finite values read row by row.
 * @param gamma Participation factors in sqrt(mass), n finite values.
 * @param ag Ground acceleration in length/s2, nonempty finite range read row by row.
 * @returns A column of relative displacements in length units. */
export function modalTimeHistory(
  zeta: number,
  dt: number,
  n: number,
  dof: number,
  omega2: Range,
  phi: Range,
  gamma: Range,
  ag: Range,
): Range {
  const f = engine().f64;
  const w = omega2.flat(),
    p = phi.flat(),
    g = gamma.flat();
  return column(
    call(() => f.modalTimeHistory(zeta, dt, whole(n, "n"), whole(dof, "dof"), w, p, g, ag.flat())),
  );
}
/** Modal displacement frequency response to a harmonic force.
 * @customfunction MODAL_FORCE_FRF
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param w Excitation frequency in rad/s, finite and 0 or more; no undamped resonance.
 * @param n Number of modes, a whole number from 1 to 16777216.
 * @param omega2 Squared modal frequencies in rad2/s2, n finite values above 0.
 * @param phi Mode shapes in 1/sqrt(mass), n by n finite values read row by row.
 * @param force Force vector in force units, n finite values.
 * @returns A column of real, imaginary displacement pairs in length units. */
export function modalForceFrf(
  zeta: number,
  w: number,
  n: number,
  omega2: Range,
  phi: Range,
  force: Range,
): Range {
  const f = engine().f64;
  return column(
    call(() => f.modalForceFrf(zeta, w, whole(n, "n"), omega2.flat(), phi.flat(), force.flat())),
  );
}
/** Modal displacement frequency response per unit ground acceleration.
 * @customfunction MODAL_GROUND_FRF
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param w Excitation frequency in rad/s, finite and 0 or more; no undamped resonance.
 * @param n Number of modes, a whole number from 1 to 16777216.
 * @param omega2 Squared modal frequencies in rad2/s2, n finite values above 0.
 * @param phi Mode shapes in 1/sqrt(mass), n by n finite values read row by row.
 * @param gamma Participation factors in sqrt(mass), n finite values.
 * @returns A column of real, imaginary relative displacement pairs in s2. */
export function modalGroundFrf(
  zeta: number,
  w: number,
  n: number,
  omega2: Range,
  phi: Range,
  gamma: Range,
): Range {
  const f = engine().f64;
  return column(
    call(() => f.modalGroundFrf(zeta, w, whole(n, "n"), omega2.flat(), phi.flat(), gamma.flat())),
  );
}
/** Unit step response from rest.
 * @customfunction STEP_RESPONSE
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param t Time in seconds, finite and 0 or more.
 * @returns One row: u (dimensionless), v (1/s), per unit static deflection. */
export function stepResponse(omega: number, zeta: number, t: number): Range {
  const r = call(() => engine().f64.stepResponse(omega, zeta, t));
  return [[r.u, r.v]];
}
/** Rectangular pulse response from rest.
 * @customfunction RECTANGULAR_PULSE_RESPONSE
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param td Pulse duration in seconds, finite and above 0.
 * @param t Time in seconds, finite and 0 or more.
 * @returns One row: u (dimensionless), v (1/s), per unit static deflection. */
export function rectangularPulseResponse(
  omega: number,
  zeta: number,
  td: number,
  t: number,
): Range {
  const r = call(() => engine().f64.rectangularPulseResponse(omega, zeta, td, t));
  return [[r.u, r.v]];
}
/** Ramp to constant load response from rest.
 * @customfunction RAMP_STEP_RESPONSE
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param tr Rise time in seconds, finite and above 0.
 * @param t Time in seconds, finite and 0 or more.
 * @returns One row: u (dimensionless), v (1/s), per unit static deflection. */
export function rampStepResponse(omega: number, zeta: number, tr: number, t: number): Range {
  const r = call(() => engine().f64.rampStepResponse(omega, zeta, tr, t));
  return [[r.u, r.v]];
}
/** Half-sine pulse response from rest.
 * @customfunction HALF_SINE_PULSE_RESPONSE
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param td Pulse duration in seconds, finite and above 0.
 * @param t Time in seconds, finite and 0 or more.
 * @returns One row: u (dimensionless), v (1/s), per unit static deflection. */
export function halfSinePulseResponse(omega: number, zeta: number, td: number, t: number): Range {
  const r = call(() => engine().f64.halfSinePulseResponse(omega, zeta, td, t));
  return [[r.u, r.v]];
}
/** Symmetric triangular pulse response from rest.
 * @customfunction TRIANGULAR_PULSE_RESPONSE
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param td Pulse duration in seconds, finite and above 0.
 * @param t Time in seconds, finite and 0 or more.
 * @returns One row: u (dimensionless), v (1/s), per unit static deflection. */
export function triangularPulseResponse(omega: number, zeta: number, td: number, t: number): Range {
  const r = call(() => engine().f64.triangularPulseResponse(omega, zeta, td, t));
  return [[r.u, r.v]];
}
/** Elastic displacement and pseudo response spectrum.
 * @customfunction RESPONSE_SPECTRUM
 * @param dt Sample interval in seconds, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param periods Periods in seconds, nonempty finite range with each value above 0.
 * @param ag Ground acceleration in length/s2, nonempty finite range read row by row.
 * @returns A column of SD (length), PSV (length/s), PSA (length/s2) per period. */
export function responseSpectrum(dt: number, zeta: number, periods: Range, ag: Range): Range {
  const f = engine().f64,
    t = periods.flat();
  return column(call(() => f.responseSpectrum(dt, zeta, t.length, t, ag.flat())));
}
/** Relative velocity and total acceleration response spectrum.
 * @customfunction RESPONSE_SPECTRUM_TOTAL
 * @param dt Sample interval in seconds, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param periods Periods in seconds, nonempty finite range with each value above 0.
 * @param ag Ground acceleration in length/s2, nonempty finite range read row by row.
 * @returns A column of SV (length/s), SA (length/s2) per period. */
export function responseSpectrumTotal(dt: number, zeta: number, periods: Range, ag: Range): Range {
  const f = engine().f64,
    t = periods.flat();
  return column(call(() => f.responseSpectrumTotal(dt, zeta, t.length, t, ag.flat())));
}
/** Peak displacement divided by yield displacement.
 * @customfunction DUCTILITY_DEMAND
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param yieldForce Yield force per unit mass in length/s2, finite and above 0.
 * @param hardening Post-yield stiffness ratio, dimensionless, finite and in [0, 1].
 * @param dt Sample interval in seconds, finite and above 0.
 * @param ag Ground acceleration in length/s2, nonempty finite range read row by row.
 * @returns Dimensionless ductility demand. */
export function ductilityDemand(
  omega: number,
  zeta: number,
  yieldForce: number,
  hardening: number,
  dt: number,
  ag: Range,
): number {
  return call(() =>
    engine().f64.ductilityDemand(omega, zeta, yieldForce, hardening, dt, ag.flat()),
  );
}
/** Yield strength for a target ductility.
 * @customfunction YIELD_STRENGTH_FOR_DUCTILITY
 * @param omega Circular frequency in rad/s, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param mu Target ductility, dimensionless, finite and at least 1.
 * @param hardening Post-yield stiffness ratio, dimensionless, finite and in [0, 1].
 * @param dt Sample interval in seconds, finite and above 0.
 * @param ag Ground acceleration in length/s2, nonempty finite range read row by row.
 * @returns Yield force per unit mass in length/s2. */
export function yieldStrengthForDuctility(
  omega: number,
  zeta: number,
  mu: number,
  hardening: number,
  dt: number,
  ag: Range,
): number {
  return call(() =>
    engine().f64.yieldStrengthForDuctility(omega, zeta, mu, hardening, dt, ag.flat()),
  );
}
/** Yield strength spectrum for constant ductility.
 * @customfunction CONSTANT_DUCTILITY_SPECTRUM
 * @param dt Sample interval in seconds, finite and above 0.
 * @param zeta Damping ratio, dimensionless, finite and 0 or more.
 * @param mu Target ductility, dimensionless, finite and at least 1.
 * @param hardening Post-yield stiffness ratio, dimensionless, finite and in [0, 1].
 * @param periods Periods in seconds, nonempty finite range with each value above 0.
 * @param ag Ground acceleration in length/s2, nonempty finite range read row by row.
 * @returns A column of yield force/mass (length/s2), yield displacement (length), reduction factor per period. */
export function constantDuctilitySpectrum(
  dt: number,
  zeta: number,
  mu: number,
  hardening: number,
  periods: Range,
  ag: Range,
): Range {
  const f = engine().f64,
    t = periods.flat();
  return column(
    call(() => f.constantDuctilitySpectrum(dt, zeta, mu, hardening, t.length, t, ag.flat())),
  );
}

/**
 * Natural circular frequency and damping ratio of an oscillator from its period.
 * @customfunction SDOF_FROM_PERIOD
 * @param period Natural period in seconds, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @returns One row: omega in rad/s and zeta, dimensionless.
 */
export function sdofFromPeriod(period: number, zeta: number): number[][] {
  const s = call(() => engine().f64.sdofFromPeriod(period, zeta));
  return [[s.omega, s.zeta]];
}

/**
 * Natural circular frequency and damping ratio of an oscillator from mass, stiffness and damping.
 * @customfunction SDOF_FROM_MASS_STIFFNESS
 * @param m Mass, above 0.
 * @param k Stiffness, above 0.
 * @param c Viscous damping coefficient, 0 or more.
 * @returns One row: omega in rad/s and zeta, dimensionless.
 */
export function sdofFromMassStiffness(m: number, k: number, c: number): number[][] {
  const s = call(() => engine().f64.sdofFromMassStiffness(m, k, c));
  return [[s.omega, s.zeta]];
}

/**
 * Natural period of an oscillator.
 * @customfunction SDOF_PERIOD
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @returns Natural period in seconds.
 */
export function sdofPeriod(omega: number, zeta: number): number {
  return call(() => engine().f64.sdofPeriod(omega, zeta));
}

/**
 * Damped circular frequency of an oscillator; 0 for critical damping or overdamping.
 * @customfunction SDOF_DAMPED_OMEGA
 * @param omega Natural circular frequency in rad/s, above 0.
 * @param zeta Damping ratio, dimensionless, 0 or more.
 * @returns Damped circular frequency in rad/s.
 */
export function sdofDampedOmega(omega: number, zeta: number): number {
  return call(() => engine().f64.sdofDampedOmega(omega, zeta));
}
