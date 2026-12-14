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
 * @param p Load history per unit mass, a range read row by row.
 * @returns A column of the response, one value per step.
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
