// Declarations of dynamics.js, written by hand.

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  UNSTABLE: 2;
  NOT_POSITIVE_DEFINITE: 3;
  NOT_CONVERGED: 4;
  NULL_POINTER: 5;
  PANIC: 6;
  UNKNOWN_ERROR: 7;
  BAD_CALL: 100;
}>;

export class DynamicsError extends Error {
  constructor(status: number, code: string, input: string, reason: string, fullCode?: number);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
  readonly fullCode: number;
}

/** A number, or a list of numbers that is flattened in order. */
export type Arg = number | ArrayLike<number>;
export type Source = ArrayBuffer | ArrayBufferView | WebAssembly.Module;

export type FreeState = Readonly<{ u: number; v: number; a: number }>;
export type Rayleigh = Readonly<{ a0: number; a1: number }>;
export type Harmonic = Readonly<{ rd: number; phase: number; rv: number; ra: number; tr: number }>;
export type Peak = Readonly<{ r: number; rd: number }>;
export type Participation = Readonly<{ gamma: number; mEff: number }>;
export type PulseState = Readonly<{ u: number; v: number }>;

export interface Functions {
  call(name: string, args: ArrayLike<Arg>): Float64Array;
  freeResponse(omega: Arg, zeta: Arg, u0: Arg, v0: Arg, t: Arg): FreeState;
  centralDifference(omega: Arg, zeta: Arg, dt: Arg, u0: Arg, v0: Arg, p: Arg): Float64Array;
  rayleighCoefficients(omegaI: Arg, omegaJ: Arg, zetaI: Arg, zetaJ: Arg): Rayleigh;
  rayleighRatio(a0: Arg, a1: Arg, omega: Arg): number;
  zetaFromDecay(uFirst: Arg, uLast: Arg, cycles: Arg): number;
  zetaFromHalfPower(f1: Arg, f2: Arg): number;
  rayleighDampingMatrix(a0: Arg, a1: Arg, n: Arg, m: Arg, k: Arg): Float64Array;
  modalDampingMatrix(n: Arg, m: Arg, phi: Arg, omega2: Arg, zeta: Arg): Float64Array;
  modalDampingRatios(n: Arg, c: Arg, phi: Arg, omega2: Arg): Float64Array;
  harmonicResponse(zeta: Arg, r: Arg): Harmonic;
  resonancePeak(zeta: Arg): Peak;
  modesWorkLen(n: Arg): number;
  modes(n: Arg, k: Arg, m: Arg): Float64Array;
  newmark(omega: Arg, zeta: Arg, gamma: Arg, beta: Arg, dt: Arg, u0: Arg, v0: Arg, p: Arg): Float64Array;
  newmarkBilinear(omega: Arg, zeta: Arg, yieldForce: Arg, hardening: Arg, dt: Arg, p: Arg): Float64Array;
  newmarkMdofWorkLen(n: Arg): number;
  newmarkMdof(n: Arg, dt: Arg, m: Arg, c: Arg, k: Arg, u0: Arg, v0: Arg, p: Arg): Float64Array;
  piecewiseExact(omega: Arg, zeta: Arg, dt: Arg, u0: Arg, v0: Arg, p: Arg): Float64Array;
  piecewisePeak(omega: Arg, zeta: Arg, dt: Arg, p: Arg): number;
  energyHistory(omega: Arg, zeta: Arg, dt: Arg, ag: Arg): Float64Array;
  inputEnergySpectrum(dt: Arg, zeta: Arg, count: Arg, periods: Arg, ag: Arg): Float64Array;
  participation(n: Arg, m: Arg, phi: Arg, iota: Arg): Participation;
  srss(r: Arg): number;
  cqcCorrelation(beta: Arg, zeta: Arg): number;
  cqc(zeta: Arg, count: Arg, r: Arg, omega: Arg): number;
  modalTimeHistory(zeta: Arg, dt: Arg, n: Arg, dof: Arg, omega2: Arg, phi: Arg, gamma: Arg, ag: Arg): Float64Array;
  modalForceFrf(zeta: Arg, w: Arg, n: Arg, omega2: Arg, phi: Arg, force: Arg): Float64Array;
  modalGroundFrf(zeta: Arg, w: Arg, n: Arg, omega2: Arg, phi: Arg, gamma: Arg): Float64Array;
  stepResponse(omega: Arg, zeta: Arg, t: Arg): PulseState;
  rectangularPulseResponse(omega: Arg, zeta: Arg, td: Arg, t: Arg): PulseState;
  rampStepResponse(omega: Arg, zeta: Arg, tr: Arg, t: Arg): PulseState;
  halfSinePulseResponse(omega: Arg, zeta: Arg, td: Arg, t: Arg): PulseState;
  triangularPulseResponse(omega: Arg, zeta: Arg, td: Arg, t: Arg): PulseState;
  responseSpectrum(dt: Arg, zeta: Arg, count: Arg, periods: Arg, ag: Arg): Float64Array;
  responseSpectrumTotal(dt: Arg, zeta: Arg, count: Arg, periods: Arg, ag: Arg): Float64Array;
  ductilityDemand(omega: Arg, zeta: Arg, yieldForce: Arg, hardening: Arg, dt: Arg, ag: Arg): number;
  yieldStrengthForDuctility(omega: Arg, zeta: Arg, mu: Arg, hardening: Arg, dt: Arg, ag: Arg): number;
  constantDuctilitySpectrum(dt: Arg, zeta: Arg, mu: Arg, hardening: Arg, count: Arg, periods: Arg, ag: Arg): Float64Array;
}

export type Precision = Functions;

export interface Dynamics {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/** With no argument, loads the dynamics.wasm file packaged next to dynamics.js. */
export function load(source?: Source): Promise<Dynamics>;
