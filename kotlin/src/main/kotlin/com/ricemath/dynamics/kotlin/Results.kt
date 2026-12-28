package com.ricemath.dynamics.kotlin

/**
 * A state of a system at one time, with the field names of the result of `freeResponse`,
 * `stepResponse` and the other single-time responses.
 *
 * @property u displacement, in length units
 * @property v speed, in length per time
 * @property a acceleration, in length per time squared
 */
public data class State(val u: Double, val v: Double, val a: Double)

/**
 * Reads the three values `[u, v, a]` of a result as a [State].
 *
 * @return the state with its field names
 * @throws IllegalArgumentException when the array has fewer than 3 values
 */
public fun DoubleArray.toState(): State {
    require(size >= 3) { "a state needs 3 values, found $size" }
    return State(this[0], this[1], this[2])
}

/**
 * Makes a measured number. A standard deviation of 0 is an exact input.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; finite and not negative
 * @return the measured number
 * @throws DynamicsException of kind BAD_STD_DEV when `stdDev` is negative, infinite or NaN
 */
public fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
