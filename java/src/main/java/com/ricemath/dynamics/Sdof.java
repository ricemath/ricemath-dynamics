package com.ricemath.dynamics;

/**
 * A single degree of freedom system, in double precision.
 *
 * @param omega natural angular frequency, in radians per time unit
 * @param zeta damping ratio, no unit
 */
public record Sdof(double omega, double zeta) {
}
