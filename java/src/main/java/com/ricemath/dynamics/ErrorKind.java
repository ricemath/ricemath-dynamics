package com.ricemath.dynamics;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An input value is not allowed. */
    INVALID_INPUT,
    /** The method is not stable for these settings. */
    UNSTABLE,
    /** A matrix is not positive definite. */
    NOT_POSITIVE_DEFINITE,
    /** An iteration did not converge. */
    NOT_CONVERGED,
    /** A required pointer was null. */
    NULL_POINTER,
    /** The library stopped with an internal panic. */
    PANIC,
    /** The library gave an error that this binding does not know. */
    UNKNOWN_ERROR,
    /** A Java argument has the wrong length or size, so the library was not called. */
    INVALID_ARGUMENT,
    /** The native library could not be loaded. */
    LIBRARY_UNAVAILABLE,
    /** A standard deviation is negative, infinite or NaN. */
    BAD_STD_DEV,
    /** A correlation matrix is not valid. */
    BAD_CORRELATION,
    /** An output has no correct standard deviation, or no output is left. */
    UNAVAILABLE
}
