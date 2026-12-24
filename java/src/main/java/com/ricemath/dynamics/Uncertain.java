package com.ricemath.dynamics;

import java.util.List;

/**
 * One output with its standard deviation and its gradient (the partial derivatives with respect
 * to each input, in the order of the inputs of the function). The value has the same bits as the
 * plain result. An output can be unavailable: its value, standard deviation and gradient then throw
 * the exception of the library with the reason, and {@link #isAvailable()} is false.
 *
 * @param value the value
 * @param stdDev the standard deviation, in the unit of the value
 * @param gradient the partial derivatives of the value
 * @param warnings texts "near_limit: input", empty when none
 * @param unavailableReason the reason when the output is unavailable, otherwise null
 */
public record Uncertain(double value, double stdDev, double[] gradient, List<String> warnings,
        String unavailableReason) {
    /**
     * Copies the arrays and lists, so the record cannot change.
     */
    public Uncertain {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    private void need() {
        if (unavailableReason != null) {
            throw new DynamicsException(ErrorKind.UNAVAILABLE, "", unavailableReason);
        }
    }

    /**
     * Tells if the output has a correct value and standard deviation.
     *
     * @return true when available
     */
    public boolean isAvailable() {
        return unavailableReason == null;
    }

    /**
     * Returns the value.
     *
     * @return the value
     * @throws DynamicsException of kind UNAVAILABLE when the output is unavailable
     */
    @Override
    public double value() {
        need();
        return value;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the standard deviation
     * @throws DynamicsException of kind UNAVAILABLE when the output is unavailable
     */
    @Override
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Returns a copy of the gradient.
     *
     * @return the partial derivatives
     * @throws DynamicsException of kind UNAVAILABLE when the output is unavailable
     */
    @Override
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    /**
     * Shows "value +/- std_dev" and the warnings, or the reason.
     *
     * @return the text
     */
    @Override
    public String toString() {
        if (unavailableReason != null) {
            return "unavailable: " + unavailableReason;
        }
        StringBuilder s = new StringBuilder().append(value).append(" +/- ").append(stdDev);
        for (String w : warnings) {
            s.append(" (warning: ").append(w).append(')');
        }
        return s.toString();
    }
}
