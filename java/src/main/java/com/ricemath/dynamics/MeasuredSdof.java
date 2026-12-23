package com.ricemath.dynamics;

import java.util.Objects;

/**
 * A single degree of freedom system with measured parameters: the uncertain form of {@link Sdof}.
 *
 * @param omega natural angular frequency
 * @param zeta damping ratio
 */
public record MeasuredSdof(Measured omega, Measured zeta) {
    /**
     * Checks that both parameters are present.
     */
    public MeasuredSdof {
        Objects.requireNonNull(omega, "omega");
        Objects.requireNonNull(zeta, "zeta");
    }

    /**
     * Makes a system whose parameters are exact.
     *
     * @param sys the plain system
     * @return the measured system with standard deviations 0
     */
    public static MeasuredSdof exact(Sdof sys) {
        return new MeasuredSdof(Measured.exact(sys.omega()), Measured.exact(sys.zeta()));
    }
}
