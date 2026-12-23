package com.ricemath.dynamics;

/**
 * A measured number: a value and its standard deviation. The standard deviation has the unit of
 * the value (for a temperature it is a difference). A standard deviation of 0 is an exact input.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; finite and not negative
 */
public record Measured(double value, double stdDev) {
    /**
     * Checks the standard deviation.
     *
     * @throws DynamicsException of kind BAD_STD_DEV when stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0) || Double.isInfinite(stdDev)) {
            throw new DynamicsException(ErrorKind.BAD_STD_DEV, "std_dev",
                    "std_dev must be finite and not negative, found " + stdDev);
        }
    }

    /**
     * Makes an exact input (standard deviation 0).
     *
     * @param x the value
     * @return the measured number
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
