package com.ricemath.dynamics;

/**
 * A single degree of freedom system, in single precision.
 *
 * @param omega natural angular frequency, in radians per time unit
 * @param zeta damping ratio, no unit
 */
public record SdofF32(float omega, float zeta) {
}
