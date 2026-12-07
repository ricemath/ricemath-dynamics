// JavaScript wrapper of the dynamics WebAssembly module. It computes nothing: every number comes from the module.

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
 * Makes one precision object over a call export.
 * @param {Exports} ex
 * @param {'rm_dynamics_wasm_call' | 'rm_dynamics_wasm_call_f32'} callName
 * @param {string[]} names
 */
function precision(ex, callName, names) {
  const call = ex[callName];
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
    const [member, name, , shape] = row;
    api[member] = (/** @type {any[]} */ ...args) => {
      const out = invoke(name, args);
      if (shape === null) return out;
      if (typeof shape === 'string') return out[0];
      return Object.freeze(Object.fromEntries(shape.map((key, i) => [key, out[i]])));
    };
  }
  return Object.freeze(api);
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
  return {
    version: text(ex.memory, ex.rm_dynamics_wasm_version(), 128),
    exports: ex,
    functionNames: Object.freeze(functionNames),
    f64: precision(ex, 'rm_dynamics_wasm_call', functionNames),
    f32: precision(ex, 'rm_dynamics_wasm_call_f32', functionNames),
  };
}
