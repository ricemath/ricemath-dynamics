package com.ricemath.dynamics;

/**
 * Result of {@code modes}: the eigenvalues and the mode shapes, in single precision.
 *
 * @param omega2 the squared angular frequencies, rising
 * @param phi the mode shapes, n by n values, mode-major
 */
public record ModesF32(float[] omega2, float[] phi) {
}
