import type { Dynamics } from "../../wasm/js/dynamics.d.ts";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

interface DynamicsErrorLike extends Error {
  readonly status: number;
  readonly input: string;
  readonly reason: string;
}

const INVALID_INPUT = 1;
const NOT_CONVERGED = 4;

let current: Dynamics | undefined;
let makeError: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Install the loaded wasm module. */
export function setEngine(module: Dynamics): void {
  current = module;
}

/** The loaded module; throws before `setEngine`. */
export function engine(): Dynamics {
  if (current === undefined) {
    throw new Error("engine not loaded: call setEngine first");
  }
  return current;
}

/** Replace the error constructor (the add-in passes `CustomFunctions.Error`). */
export function setErrorFactory(factory: ErrorFactory): void {
  makeError = factory;
}

/** An Excel error value for a cell of a result matrix. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return makeError(code, message);
}

function isDynamicsError(e: unknown): e is DynamicsErrorLike {
  return e instanceof Error && e.name === "DynamicsError" && "status" in e;
}

/** Run a wrapper call; a `DynamicsError` becomes an Excel error, other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (e) {
    if (!isDynamicsError(e)) {
      throw e;
    }
    if (e.status === INVALID_INPUT || e.status === NOT_CONVERGED) {
      throw makeError("#NUM!", `invalid input ${e.input}: ${e.reason}`);
    }
    throw makeError("#VALUE!", e.reason);
  }
}
