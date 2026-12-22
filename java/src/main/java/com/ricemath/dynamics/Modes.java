package com.ricemath.dynamics;

/**
 * Result of {@code modes}: the eigenvalues and the mode shapes, in double precision.
 *
 * @param omega2 the squared angular frequencies, rising
 * @param phi the mode shapes, n by n values, mode-major
 */
public record Modes(double[] omega2, double[] phi) {
}
