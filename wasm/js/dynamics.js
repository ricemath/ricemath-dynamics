// @generated number forms by tools/gen_wasm_number_forms.py; other sections maintained by hand.
// JavaScript wrapper of the dynamics WebAssembly module. It computes nothing: every number comes from the module.

// BEGIN GENERATED NUMBER FORMS
const NUMBER_FORMS = [
  [
    "rayleighRatioBatch",
    "rayleighRatio",
    "a0 a1 omega",
    "batch"
  ],
  [
    "rayleighRatioBatchF32",
    "rayleighRatioBatch",
    "a0 a1 omega",
    "f32"
  ],
  [
    "rayleighRatioBatchRatio",
    "rayleighRatioBatch",
    "a0 a1 omega",
    "ratio"
  ],
  [
    "rayleighRatioBatchI64",
    "rayleighRatioBatch",
    "a0 a1 omega",
    "integer"
  ],
  [
    "cqcCorrelationBatch",
    "cqcCorrelation",
    "beta zeta",
    "batch"
  ],
  [
    "cqcCorrelationBatchF32",
    "cqcCorrelationBatch",
    "beta zeta",
    "f32"
  ],
  [
    "cqcCorrelationBatchRatio",
    "cqcCorrelationBatch",
    "beta zeta",
    "ratio"
  ],
  [
    "cqcCorrelationBatchI64",
    "cqcCorrelationBatch",
    "beta zeta",
    "integer"
  ],
  [
    "centralDifferenceF32",
    "centralDifference",
    "omega zeta dt u0 v0 p",
    "f32"
  ],
  [
    "rayleighCoefficientsF32",
    "rayleighCoefficients",
    "omegaI omegaJ zetaI zetaJ",
    "f32"
  ],
  [
    "zetaFromDecayF32",
    "zetaFromDecay",
    "uFirst uLast cycles",
    "f32"
  ],
  [
    "zetaFromHalfPowerF32",
    "zetaFromHalfPower",
    "f1 f2",
    "f32"
  ],
  [
    "rayleighDampingMatrixF32",
    "rayleighDampingMatrix",
    "a0 a1 n m k",
    "f32"
  ],
  [
    "modalDampingMatrixF32",
    "modalDampingMatrix",
    "n m phi omega2 zeta",
    "f32"
  ],
  [
    "modalDampingRatiosF32",
    "modalDampingRatios",
    "n c phi omega2",
    "f32"
  ],
  [
    "freeResponseF32",
    "freeResponse",
    "omega zeta u0 v0 t",
    "f32"
  ],
  [
    "harmonicResponseF32",
    "harmonicResponse",
    "zeta r",
    "f32"
  ],
  [
    "resonancePeakF32",
    "resonancePeak",
    "zeta",
    "f32"
  ],
  [
    "participationF32",
    "participation",
    "n m phi iota",
    "f32"
  ],
  [
    "srssF32",
    "srss",
    "r",
    "f32"
  ],
  [
    "cqcCorrelationF32",
    "cqcCorrelation",
    "beta zeta",
    "f32"
  ],
  [
    "cqcF32",
    "cqc",
    "zeta count r omega",
    "f32"
  ],
  [
    "modalTimeHistoryF32",
    "modalTimeHistory",
    "zeta dt n dof omega2 phi gamma ag",
    "f32"
  ],
  [
    "modalForceFrfF32",
    "modalForceFrf",
    "zeta w n omega2 phi force",
    "f32"
  ],
  [
    "modalGroundFrfF32",
    "modalGroundFrf",
    "zeta w n omega2 phi gamma",
    "f32"
  ],
  [
    "modesF32",
    "modes",
    "n k m",
    "f32"
  ],
  [
    "newmarkF32",
    "newmark",
    "omega zeta gamma beta dt u0 v0 p",
    "f32"
  ],
  [
    "newmarkBilinearF32",
    "newmarkBilinear",
    "omega zeta yieldForce hardening dt p",
    "f32"
  ],
  [
    "newmarkMdofF32",
    "newmarkMdof",
    "n dt m c k u0 v0 p",
    "f32"
  ],
  [
    "piecewiseExactF32",
    "piecewiseExact",
    "omega zeta dt u0 v0 p",
    "f32"
  ],
  [
    "piecewisePeakF32",
    "piecewisePeak",
    "omega zeta dt p",
    "f32"
  ],
  [
    "energyHistoryF32",
    "energyHistory",
    "omega zeta dt ag",
    "f32"
  ],
  [
    "inputEnergySpectrumF32",
    "inputEnergySpectrum",
    "dt zeta count periods ag",
    "f32"
  ],
  [
    "stepResponseF32",
    "stepResponse",
    "omega zeta t",
    "f32"
  ],
  [
    "rectangularPulseResponseF32",
    "rectangularPulseResponse",
    "omega zeta td t",
    "f32"
  ],
  [
    "rampStepResponseF32",
    "rampStepResponse",
    "omega zeta tr t",
    "f32"
  ],
  [
    "halfSinePulseResponseF32",
    "halfSinePulseResponse",
    "omega zeta td t",
    "f32"
  ],
  [
    "triangularPulseResponseF32",
    "triangularPulseResponse",
    "omega zeta td t",
    "f32"
  ],
  [
    "responseSpectrumF32",
    "responseSpectrum",
    "dt zeta count periods ag",
    "f32"
  ],
  [
    "responseSpectrumTotalF32",
    "responseSpectrumTotal",
    "dt zeta count periods ag",
    "f32"
  ],
  [
    "ductilityDemandF32",
    "ductilityDemand",
    "omega zeta yieldForce hardening dt ag",
    "f32"
  ],
  [
    "yieldStrengthForDuctilityF32",
    "yieldStrengthForDuctility",
    "omega zeta mu hardening dt ag",
    "f32"
  ],
  [
    "constantDuctilitySpectrumF32",
    "constantDuctilitySpectrum",
    "dt zeta mu hardening count periods ag",
    "f32"
  ]
];
// END GENERATED NUMBER FORMS

/** Status codes: the kinds of the C API, and the status of a call that the module refused. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  UNSTABLE: 2,
  NOT_POSITIVE_DEFINITE: 3,
  NOT_CONVERGED: 4,
  NULL_POINTER: 5,
  PANIC: 6,
  UNKNOWN_ERROR: 7,
  BAD_CALL: 100,
});

/** Error of a call: `status`, `code` name, `input` (detail field) and `reason`. */
export class DynamicsError extends Error {
  /**
   * @param {number} status Status number (a kind, or 100).
   * @param {string} code Name of the status.
   * @param {string} input Field of the detail record.
   * @param {string} reason Reason of the detail record.
   * @param {number} [fullCode] Full code of the detail record.
   */
  constructor(status, code, input, reason, fullCode = status) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'DynamicsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.fullCode = fullCode;
  }
}

// Detail record (wasm32 layout of the C struct): code i32 @0, field [32] @48, reason [128] @80.
const DETAIL_CODE = 0;
const DETAIL_FIELD = 48;
const DETAIL_REASON = 80;

/**
 * One row for each function: [member, function name, argument names, result fields].
 * Result fields: null for a list (Float64Array), a name for one number, an array of names for a frozen object.
 * @type {ReadonlyArray<readonly [string, string, string, (string | string[] | null)]>}
 */
const TABLE = /** @type {Array<[string, string, string, (string | string[] | null)]>} */ ([
  ['freeResponse', 'free_response', 'omega zeta u0 v0 t', ['u', 'v', 'a']],
  ['centralDifference', 'central_difference', 'omega zeta dt u0 v0 p', null],
  ['rayleighCoefficients', 'rayleigh_coefficients', 'omegaI omegaJ zetaI zetaJ', ['a0', 'a1']],
  ['rayleighRatio', 'rayleigh_ratio', 'a0 a1 omega', 'zeta'],
  ['zetaFromDecay', 'zeta_from_decay', 'uFirst uLast cycles', 'zeta'],
  ['zetaFromHalfPower', 'zeta_from_half_power', 'f1 f2', 'zeta'],
  ['rayleighDampingMatrix', 'rayleigh_damping_matrix', 'a0 a1 n m k', null],
  ['modalDampingMatrix', 'modal_damping_matrix', 'n m phi omega2 zeta', null],
  ['modalDampingRatios', 'modal_damping_ratios', 'n c phi omega2', null],
  ['harmonicResponse', 'harmonic_response', 'zeta r', ['rd', 'phase', 'rv', 'ra', 'tr']],
  ['resonancePeak', 'resonance_peak', 'zeta', ['r', 'rd']],
  ['modesWorkLen', 'modes_work_len', 'n', 'length'],
  ['modes', 'modes', 'n k m', null],
  ['newmark', 'newmark', 'omega zeta gamma beta dt u0 v0 p', null],
  ['newmarkBilinear', 'newmark_bilinear', 'omega zeta yieldForce hardening dt p', null],
  ['newmarkMdofWorkLen', 'newmark_mdof_work_len', 'n', 'length'],
  ['newmarkMdof', 'newmark_mdof', 'n dt m c k u0 v0 p', null],
  ['piecewiseExact', 'piecewise_exact', 'omega zeta dt u0 v0 p', null],
  ['piecewisePeak', 'piecewise_peak', 'omega zeta dt p', 'peak'],
  ['energyHistory', 'energy_history', 'omega zeta dt ag', null],
  ['inputEnergySpectrum', 'input_energy_spectrum', 'dt zeta count periods ag', null],
  ['participation', 'participation', 'n m phi iota', ['gamma', 'mEff']],
  ['srss', 'srss', 'r', 'value'],
  ['cqcCorrelation', 'cqc_correlation', 'beta zeta', 'value'],
  ['cqc', 'cqc', 'zeta count r omega', 'value'],
  ['modalTimeHistory', 'modal_time_history', 'zeta dt n dof omega2 phi gamma ag', null],
  ['modalForceFrf', 'modal_force_frf', 'zeta w n omega2 phi force', null],
  ['modalGroundFrf', 'modal_ground_frf', 'zeta w n omega2 phi gamma', null],
  ['stepResponse', 'step_response', 'omega zeta t', ['u', 'v']],
  ['rectangularPulseResponse', 'rectangular_pulse_response', 'omega zeta td t', ['u', 'v']],
  ['rampStepResponse', 'ramp_step_response', 'omega zeta tr t', ['u', 'v']],
  ['halfSinePulseResponse', 'half_sine_pulse_response', 'omega zeta td t', ['u', 'v']],
  ['triangularPulseResponse', 'triangular_pulse_response', 'omega zeta td t', ['u', 'v']],
  ['responseSpectrum', 'response_spectrum', 'dt zeta count periods ag', null],
  ['responseSpectrumTotal', 'response_spectrum_total', 'dt zeta count periods ag', null],
  ['ductilityDemand', 'ductility_demand', 'omega zeta yieldForce hardening dt ag', 'mu'],
  ['yieldStrengthForDuctility', 'yield_strength_for_ductility', 'omega zeta mu hardening dt ag', 'yieldForce'],
  ['constantDuctilitySpectrum', 'constant_ductility_spectrum', 'dt zeta mu hardening count periods ag', null],
  ['sdofFromPeriod', 'sdof_from_period', 'period zeta', ['omega', 'zeta']],
  ['sdofFromMassStiffness', 'sdof_from_mass_stiffness', 'm k c', ['omega', 'zeta']],
  ['sdofPeriod', 'sdof_period', 'omega zeta', 'period'],
  ['sdofDampedOmega', 'sdof_damped_omega', 'omega zeta', 'dampedOmega'],
]).map(([member, name, args, result]) => Object.freeze(/** @type {const} */ ([member, name, args, result])));

/**
 * Exports of the module that this wrapper uses.
 * @typedef {object} Exports
 * @property {WebAssembly.Memory} memory
 * @property {(status: number) => number} rm_dynamics_wasm_status_name
 * @property {(count: number) => number} rm_dynamics_wasm_args
 * @property {() => number} rm_dynamics_wasm_error_ptr
 * @property {() => number} rm_dynamics_wasm_result_len
 * @property {() => number} rm_dynamics_wasm_result_ptr
 * @property {() => number} rm_dynamics_wasm_function_count
 * @property {(index: number) => number} rm_dynamics_wasm_function_name
 * @property {() => number} rm_dynamics_wasm_version
 * @property {(number: number) => number} rm_dynamics_wasm_call
 * @property {(number: number) => number} rm_dynamics_wasm_call_f32
 * @property {(number: number) => number} [rm_dynamics_wasm_call_u]
 * @property {(number: number) => number} [rm_dynamics_wasm_call_u_f32]
 * @property {() => number} [rm_dynamics_wasm_uncertain_count]
 * @property {(index: number) => number} rm_dynamics_wasm_uncertain_name
 * @property {(output: number) => number} rm_dynamics_wasm_reason
 */

/**
 * Reads a zero-terminated UTF-8 text.
 * @param {WebAssembly.Memory} memory
 * @param {number} at
 * @param {number} max
 * @returns {string}
 */
function text(memory, at, max = 4096) {
  const bytes = new Uint8Array(memory.buffer, at, Math.min(max, memory.buffer.byteLength - at));
  const end = bytes.indexOf(0);
  return new TextDecoder().decode(end < 0 ? bytes : bytes.subarray(0, end));
}

/**
 * Refuse a new form's input without changing the plain call path.
 * @param {string} input
 * @param {string} reason
 * @returns {never}
 */
function numberError(input, reason) {
  throw new DynamicsError(STATUS.INVALID_INPUT, 'invalid_input', input, reason);
}

/**
 * Check one signed 64-bit integer before conversion to a JavaScript number.
 * @param {any} value
 * @param {string} input
 * @returns {bigint}
 */
function integer64(value, input) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    return numberError(input, 'give a bigint in the signed 64-bit range');
  }
  return value;
}

/**
 * Divide exact integers with one rounding to binary64 (nearest, ties to even).
 * @param {bigint} numerator
 * @param {bigint} denominator
 * @returns {number}
 */
function ratioNumber(numerator, denominator) {
  const negative = (numerator < 0n) !== (denominator < 0n);
  let n = numerator < 0n ? -numerator : numerator;
  let d = denominator < 0n ? -denominator : denominator;
  if (n === 0n) return 0;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) exponent -= 1;
  const shift = 52 - exponent;
  if (shift >= 0) n <<= BigInt(shift);
  else d <<= BigInt(-shift);
  let q = n / d;
  const twice = 2n * (n % d);
  if (twice > d || (twice === d && q % 2n !== 0n)) q += 1n;
  return (negative ? -1 : 1) * Number(q) * 2 ** (exponent - 52);
}

/**
 * Convert each exact input only once, without silently rounding an integer.
 * @param {any} value
 * @param {string} input
 * @returns {number}
 */
function ratioInput(value, input) {
  if (typeof value === 'bigint') {
    const n = integer64(value, input);
    const out = Number(n);
    if (BigInt(out) !== n) return numberError(input, 'the integer is not exactly representable in f64');
    return out;
  }
  if (value === null || typeof value !== 'object' || !('num' in value) || !('den' in value)) {
    return numberError(input, 'give a bigint or { num, den } with bigint parts');
  }
  const n = integer64(value.num, input);
  const d = integer64(value.den, input);
  if (d === 0n) return numberError(input, 'the denominator must not be zero');
  return ratioNumber(n, d);
}

/**
 * Map a scalar or list while preserving the wrapper's existing array layout.
 * @param {any} value
 * @param {(value: any) => number} convert
 * @returns {number | number[]}
 */
function mapInput(value, convert) {
  if (value !== null && typeof value === 'object' && typeof value.length === 'number') {
    return Array.from(value, convert);
  }
  return convert(value);
}

/**
 * Round numeric inputs explicitly and refuse finite values outside f32.
 * @param {any} value
 * @param {string} input
 * @returns {number}
 */
function singleInput(value, input) {
  if (typeof value !== 'number') return numberError(input, 'give a number');
  const rounded = Math.fround(value);
  if (Number.isFinite(value) && !Number.isFinite(rounded)) return numberError(input, 'outside the range of f32');
  return rounded;
}

/**
 * Install only the forms enabled by the generated index.
 * @param {Record<string, (...args: any[]) => any>} api
 * @param {Record<string, (...args: any[]) => any>} single
 */
function numberForms(api, single) {
  for (const [member, base, argText, kind] of NUMBER_FORMS) {
    const inputs = argText.split(' ');
    api[member] = (...args) => {
      if (args.length !== inputs.length) return numberError(member, `needs ${inputs.length} arguments`);
      if (kind === 'batch') {
        const arrays = args.map(a => typeof a === 'number' ? [a] : a);
        const n = arrays[0]?.length;
        if (!Number.isSafeInteger(n) || n < 0 || n > 16_777_216 || arrays.some(a => a?.length !== n)) {
          return numberError(member, 'lists must have one length up to 16777216');
        }
        // The JavaScript wrapper owns output memory. Each module call is scalar.
        return Float64Array.from({ length: n }, (_, i) => api[base](...arrays.map(a => a[i])));
      }
      if (kind === 'integer') {
        return api[base](...args.map((a, i) => mapInput(a, x => ratioInput(integer64(x, inputs[i]), inputs[i]))));
      }
      if (kind === 'ratio') {
        return api[base](...args.map((a, i) => mapInput(a, x => ratioInput(x, inputs[i]))));
      }
      const result = single[base](...args.map((a, i) => mapInput(a, x => singleInput(x, inputs[i]))));
      const values = typeof result === 'number' ? [result] : Object.values(result);
      if (values.some(value => !Number.isFinite(value))) return numberError('f32 result', 'outside the range of f32');
      return result;
    };
  }
}

/**
 * Makes one precision object over a call export.
 * @param {Exports} ex
 * @param {'rm_dynamics_wasm_call' | 'rm_dynamics_wasm_call_f32'} callName
 * @param {string[]} names
 * @param {string[]} uncertainNames Names of the functions that take numbers with an uncertainty.
 */
function precision(ex, callName, names, uncertainNames) {
  const call = ex[callName];
  const callU = ex[callName === 'rm_dynamics_wasm_call' ? 'rm_dynamics_wasm_call_u' : 'rm_dynamics_wasm_call_u_f32'];
  const memory = ex.memory;
  /**
   * @param {number} status
   * @param {string} input
   * @param {string} reason
   * @param {number} [full]
   */
  const fail = (status, input, reason, full) => {
    const code = text(memory, ex.rm_dynamics_wasm_status_name(status));
    return new DynamicsError(status, code, input, reason, full);
  };
  /**
   * @param {ArrayLike<any>} values
   * @returns {number[]}
   */
  const flat = (values) => {
    const out = [];
    for (const v of Array.from(values)) {
      if (typeof v === 'number') out.push(v);
      else if (v && typeof v.length === 'number') for (const x of Array.from(v)) out.push(Number(x));
      else out.push(Number(v));
    }
    return out;
  };
  /**
   * @param {string} name
   * @param {ArrayLike<any>} args
   * @returns {Float64Array}
   */
  const invoke = (name, args) => {
    const number = names.indexOf(name);
    if (number < 0) throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', '', `unknown function name: ${name}`);
    const values = flat(args);
    const at = ex.rm_dynamics_wasm_args(values.length);
    if (at === 0 && values.length > 0) throw fail(STATUS.BAD_CALL, '', 'the list has too many values');
    new Float64Array(memory.buffer, at, values.length).set(values);
    const status = call(number);
    // Views are made after the call: the memory can grow.
    if (status !== 0) {
      const d = ex.rm_dynamics_wasm_error_ptr();
      const view = new DataView(memory.buffer);
      throw fail(
        status === STATUS.BAD_CALL ? status : status & 0xff,
        text(memory, d + DETAIL_FIELD, 32),
        text(memory, d + DETAIL_REASON, 128),
        view.getInt32(d + DETAIL_CODE, true),
      );
    }
    const len = ex.rm_dynamics_wasm_result_len();
    const result = ex.rm_dynamics_wasm_result_ptr();
    return Float64Array.from(new Float64Array(memory.buffer, result, len));
  };

  /**
   * A record `{ value, stdDev }` of the caller (a plain object), looked for only after the plain
   * path found that an argument is not a number.
   * @param {any} a
   * @returns {boolean}
   */
  const isRecord = (a) => {
    if (a === null || typeof a !== 'object' || Array.isArray(a) || ArrayBuffer.isView(a)) return false;
    const proto = Object.getPrototypeOf(a);
    if (proto !== Object.prototype && proto !== null) {
      if (a.constructor && a.constructor.name === 'Uncertain') {
        throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', '',
          'an Uncertain object of the RiceMath uncertain library is not accepted: its correlations would be lost; give { value, stdDev } records and the gradient');
      }
      return false;
    }
    return 'value' in a || 'stdDev' in a;
  };
  /**
   * @param {string} member
   * @param {string} name
   * @param {string[]} inputs
   * @param {(string | string[] | null)} shape
   * @param {any[]} args
   */
  const invokeUncertain = (member, name, inputs, shape, args) => {
    const number = uncertainNames.indexOf(name);
    if (number < 0 || callU === undefined || shape === null) {
      throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', '', `${member} does not take numbers with an uncertainty`);
    }
    if (args.length !== inputs.length) {
      throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', '', `${member} needs ${inputs.length} arguments`);
    }
    /** @type {number[]} */
    const values = [];
    /** @type {number[]} */
    const devs = [];
    /** @type {number[]} */
    const extra = [];
    args.forEach((a, i) => {
      const exactOnly = name === 'zeta_from_decay' && i === 2;
      if (isRecord(a)) {
        if (exactOnly) throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', inputs[i], 'cycles is an exact input: give a number');
        const { value, stdDev } = a;
        if (typeof value !== 'number' || typeof stdDev !== 'number') {
          throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', inputs[i], 'a record has the numbers value and stdDev');
        }
        values.push(value);
        devs.push(stdDev);
      } else if (typeof a === 'number') {
        if (exactOnly) extra.push(a);
        else { values.push(a); devs.push(0); }
      } else {
        throw new DynamicsError(STATUS.BAD_CALL, 'bad_call', inputs[i], 'an input is a number or a { value, stdDev } record');
      }
    });
    const list = values.concat(devs, extra);
    const at = ex.rm_dynamics_wasm_args(list.length);
    new Float64Array(memory.buffer, at, list.length).set(list);
    const status = callU(number);
    if (status !== 0) {
      const d = ex.rm_dynamics_wasm_error_ptr();
      const view = new DataView(memory.buffer);
      throw fail(
        status === STATUS.BAD_CALL ? status : status & 0xff,
        text(memory, d + DETAIL_FIELD, 32),
        text(memory, d + DETAIL_REASON, 128),
        view.getInt32(d + DETAIL_CODE, true),
      );
    }
    const n = values.length;
    const len = ex.rm_dynamics_wasm_result_len();
    const raw = Float64Array.from(new Float64Array(memory.buffer, ex.rm_dynamics_wasm_result_ptr(), len));
    const keys = typeof shape === 'string' ? [shape] : shape;
    /** @type {Array<{ kind: string, input: string, output: string }>} */
    const warnings = [];
    /** @type {Record<string, string>} */
    const unavailable = {};
    /** @type {Record<string, any>} */
    const outputs = {};
    keys.forEach((key, k) => {
      const base = k * (3 + n);
      const note = raw[base + 2];
      const gradient = Object.freeze(Array.from(raw.subarray(base + 3, base + 3 + n)));
      if ((note & 255) === 2) {
        const p = ex.rm_dynamics_wasm_reason(k);
        unavailable[key] = p === 0 ? 'unavailable' : text(memory, p, 256);
        outputs[key] = null;
        return;
      }
      if ((note & 255) === 1) {
        const input = inputs[(note >> 8) - 1];
        warnings.push(Object.freeze({ kind: 'near_limit', input, output: key }));
      }
      outputs[key] = Object.freeze({ value: raw[base], stdDev: raw[base + 1], gradient });
    });
    for (const w of warnings) {
      // The warning is never silent: the result has it and the console shows it.
      globalThis.console?.warn?.(`ricemath dynamics ${name}: near_limit: ${w.input} (output ${w.output})`);
    }
    const extras = { warnings: Object.freeze(warnings), unavailable: Object.freeze(unavailable) };
    return Object.freeze(typeof shape === 'string' ? { ...outputs[shape], ...extras } : { ...outputs, ...extras });
  };
  /** @type {Record<string, (...args: any[]) => any>} */
  const api = {
    /**
     * @param {string} name Function name.
     * @param {ArrayLike<number | ArrayLike<number>>} args Values; lists are flattened in order.
     * @returns {Float64Array}
     */
    call: (name, args) => invoke(name, args),
  };
  for (const row of TABLE) {
    const [member, name, argText, shape] = row;
    const inputs = argText.split(' ');
    api[member] = (/** @type {any[]} */ ...args) => {
      for (const a of args) {
        if (typeof a !== 'number' && isRecord(a)) return invokeUncertain(member, name, inputs, shape, args);
      }
      const out = invoke(name, args);
      if (shape === null) return out;
      if (typeof shape === 'string') return out[0];
      return Object.freeze(Object.fromEntries(shape.map((key, i) => [key, out[i]])));
    };
  }
  return api;
}

/** File name of the module packaged next to this file by wasm/build-npm.sh. */
const WASM_FILE = 'dynamics.wasm';

/**
 * Reads the packaged module: readFile in Node, fetch in a browser.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  const proc = /** @type {{ process?: { versions?: { node?: string } } }} */ (/** @type {unknown} */ (globalThis)).process;
  if (url.protocol === 'file:' && proc?.versions?.node) {
    // Specifiers in variables: this file has no Node type declarations.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = /** @type {{ readFile(path: string): Promise<Uint8Array> }} */ (await import(fsName));
    const nodeUrl = /** @type {{ fileURLToPath(url: URL): string }} */ (await import(urlName));
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module. With no argument, loads the dynamics.wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packaged();
  const bytes = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const instance = await WebAssembly.instantiate(module, {});
  const ex = /** @type {Exports} */ (/** @type {unknown} */ (instance.exports));
  const functionNames = [];
  const count = ex.rm_dynamics_wasm_function_count();
  for (let i = 0; i < count; i += 1) functionNames.push(text(ex.memory, ex.rm_dynamics_wasm_function_name(i), 128));
  const uncertainNames = [];
  const uncertainCount = ex.rm_dynamics_wasm_uncertain_count?.() ?? 0;
  for (let i = 0; i < uncertainCount; i += 1) uncertainNames.push(text(ex.memory, ex.rm_dynamics_wasm_uncertain_name(i), 128));
  const f64 = precision(ex, 'rm_dynamics_wasm_call', functionNames, uncertainNames);
  const f32 = precision(ex, 'rm_dynamics_wasm_call_f32', functionNames, uncertainNames);
  numberForms(f64, f32);
  numberForms(f32, f32);
  return {
    version: text(ex.memory, ex.rm_dynamics_wasm_version(), 128),
    exports: ex,
    functionNames: Object.freeze(functionNames),
    f64: Object.freeze(f64),
    f32: Object.freeze(f32),
  };
}
