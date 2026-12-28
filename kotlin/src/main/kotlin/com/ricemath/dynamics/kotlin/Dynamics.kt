// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
@file:Suppress("unused")

package com.ricemath.dynamics.kotlin

import com.ricemath.dynamics.Dynamics as JavaDynamics

/**
 * A single degree of freedom system, in double precision.
 */
public typealias Sdof = com.ricemath.dynamics.Sdof

/**
 * A single degree of freedom system, in single precision.
 */
public typealias SdofF32 = com.ricemath.dynamics.SdofF32

/**
 * Result of `modes`, in double precision.
 */
public typealias Modes = com.ricemath.dynamics.Modes

/**
 * Result of `modes`, in single precision.
 */
public typealias ModesF32 = com.ricemath.dynamics.ModesF32

/**
 * A measured number: a value and its standard deviation.
 */
public typealias Measured = com.ricemath.dynamics.Measured

/**
 * A single degree of freedom system with measured parameters.
 */
public typealias MeasuredSdof = com.ricemath.dynamics.MeasuredSdof

/**
 * A result with its standard deviation, gradient and warnings.
 */
public typealias Uncertain = com.ricemath.dynamics.Uncertain

/**
 * The kind of an error of the library.
 */
public typealias ErrorKind = com.ricemath.dynamics.ErrorKind

/**
 * The error that a call throws when the library rejects an input.
 */
public typealias DynamicsException = com.ricemath.dynamics.DynamicsException

/**
 * Returns the number of work values that `modes` uses.
 *
 * @param n number of degrees of freedom
 * @return the work length
 */
public fun modesWorkLen(n: Int): Long =
    JavaDynamics.modesWorkLen(n)

/**
 * Returns the number of work values that the multi-degree Newmark method uses.
 *
 * @param n number of degrees of freedom
 * @return the work length
 */
public fun newmarkMdofWorkLen(n: Int): Long =
    JavaDynamics.newmarkMdofWorkLen(n)

/**
 * Returns the version text of the C library.
 *
 * @return the version
 */
public fun version(): String =
    JavaDynamics.version()

/**
 * Newmark: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
 *
 * @param sys the system
 * @param gamma Newmark gamma setting
 * @param beta Newmark beta setting, or the frequency ratio
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param init start displacement and speed, two values `[u0, v0]`
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun newmark(sys: Sdof, gamma: Double, beta: Double, dt: Double, p: DoubleArray, init: DoubleArray): DoubleArray =
    JavaDynamics.newmark(sys, gamma, beta, dt, p, init)

/**
 * Newmark: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
 *
 * @param sys the system
 * @param gamma Newmark gamma setting
 * @param beta Newmark beta setting, or the frequency ratio
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param init start displacement and speed, two values `[u0, v0]`
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun newmark(sys: SdofF32, gamma: Float, beta: Float, dt: Float, p: FloatArray, init: FloatArray): FloatArray =
    JavaDynamics.newmark(sys, gamma, beta, dt, p, init)

/**
 * Central difference: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
 *
 * @param sys the system
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param init start displacement and speed, two values `[u0, v0]`
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun centralDifference(sys: Sdof, dt: Double, p: DoubleArray, init: DoubleArray): DoubleArray =
    JavaDynamics.centralDifference(sys, dt, p, init)

/**
 * Central difference: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
 *
 * @param sys the system
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param init start displacement and speed, two values `[u0, v0]`
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun centralDifference(sys: SdofF32, dt: Float, p: FloatArray, init: FloatArray): FloatArray =
    JavaDynamics.centralDifference(sys, dt, p, init)

/**
 * Exact steps: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
 *
 * @param sys the system
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param init start displacement and speed, two values `[u0, v0]`
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun piecewiseExact(sys: Sdof, dt: Double, p: DoubleArray, init: DoubleArray): DoubleArray =
    JavaDynamics.piecewiseExact(sys, dt, p, init)

/**
 * Exact steps: p has n samples; init is [u0,v0]; out has n rows [u,v,a] in sample order.
 *
 * @param sys the system
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param init start displacement and speed, two values `[u0, v0]`
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun piecewiseExact(sys: SdofF32, dt: Float, p: FloatArray, init: FloatArray): FloatArray =
    JavaDynamics.piecewiseExact(sys, dt, p, init)

/**
 * Peak: p has n samples in time order; out holds one peak displacement.
 *
 * @param sys the system
 * @param dt time step
 * @param p load per unit mass at each time step
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun piecewisePeak(sys: Sdof, dt: Double, p: DoubleArray): Double =
    JavaDynamics.piecewisePeak(sys, dt, p)

/**
 * Peak: p has n samples in time order; out holds one peak displacement.
 *
 * @param sys the system
 * @param dt time step
 * @param p load per unit mass at each time step
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun piecewisePeak(sys: SdofF32, dt: Float, p: FloatArray): Float =
    JavaDynamics.piecewisePeak(sys, dt, p)

/**
 * Spectrum: ag has ag_len time samples; periods has periods_len values; out has periods_len rows [SD,PSV,PSA] in period order. Earlier rows remain written if a later computed omega overflows.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun responseSpectrum(ag: DoubleArray, dt: Double, zeta: Double, periods: DoubleArray): DoubleArray =
    JavaDynamics.responseSpectrum(ag, dt, zeta, periods)

/**
 * Spectrum: ag has ag_len time samples; periods has periods_len values; out has periods_len rows [SD,PSV,PSA] in period order. Earlier rows remain written if a later computed omega overflows.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun responseSpectrum(ag: FloatArray, dt: Float, zeta: Float, periods: FloatArray): FloatArray =
    JavaDynamics.responseSpectrum(ag, dt, zeta, periods)

/**
 * Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on NotPositiveDefinite or NotConverged.
 *
 * @param k stiffness matrix, row-major, n by n values
 * @param m mass matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @return the eigenvalues and mode shapes
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modes(k: DoubleArray, m: DoubleArray, n: Int): Modes =
    JavaDynamics.modes(k, m, n)

/**
 * Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on NotPositiveDefinite or NotConverged.
 *
 * @param k stiffness matrix, row-major, n by n values
 * @param m mass matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @return the eigenvalues and mode shapes
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modes(k: FloatArray, m: FloatArray, n: Int): ModesF32 =
    JavaDynamics.modes(k, m, n)

/**
 * Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is [gamma,effective mass].
 *
 * @param m mass matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @param phi mode shapes
 * @param iota influence vector
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun participation(m: DoubleArray, n: Int, phi: DoubleArray, iota: DoubleArray): DoubleArray =
    JavaDynamics.participation(m, n, phi, iota)

/**
 * Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is [gamma,effective mass].
 *
 * @param m mass matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @param phi mode shapes
 * @param iota influence vector
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun participation(m: FloatArray, n: Int, phi: FloatArray, iota: FloatArray): FloatArray =
    JavaDynamics.participation(m, n, phi, iota)

/**
 * SRSS: r holds n responses in mode order; out holds one combined response.
 *
 * @param r responses in mode order
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun srss(r: DoubleArray): Double =
    JavaDynamics.srss(r)

/**
 * SRSS: r holds n responses in mode order; out holds one combined response.
 *
 * @param r responses in mode order
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun srss(r: FloatArray): Float =
    JavaDynamics.srss(r)

/**
 * CQC: r holds r_len responses and omega holds omega_len frequencies in matching mode order; out holds one combined response.
 *
 * @param r responses in mode order
 * @param omega angular frequency
 * @param zeta damping ratio
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun cqc(r: DoubleArray, omega: DoubleArray, zeta: Double): Double =
    JavaDynamics.cqc(r, omega, zeta)

/**
 * CQC: r holds r_len responses and omega holds omega_len frequencies in matching mode order; out holds one combined response.
 *
 * @param r responses in mode order
 * @param omega angular frequency
 * @param zeta damping ratio
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun cqc(r: FloatArray, omega: FloatArray, zeta: Float): Float =
    JavaDynamics.cqc(r, omega, zeta)

/**
 * Returns the system from angular frequency and damping ratio.
 *
 * @param omega angular frequency
 * @param zeta damping ratio
 * @return the system
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofNew(omega: Double, zeta: Double): Sdof =
    JavaDynamics.sdofNew(omega, zeta)

/**
 * Returns the system from angular frequency and damping ratio.
 *
 * @param omega angular frequency
 * @param zeta damping ratio
 * @return the system
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofNew(omega: Float, zeta: Float): SdofF32 =
    JavaDynamics.sdofNew(omega, zeta)

/**
 * Returns the system from period and damping ratio.
 *
 * @param period natural period
 * @param zeta damping ratio
 * @return the system
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofFromPeriod(period: Double, zeta: Double): Sdof =
    JavaDynamics.sdofFromPeriod(period, zeta)

/**
 * Returns the system from period and damping ratio.
 *
 * @param period natural period
 * @param zeta damping ratio
 * @return the system
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofFromPeriod(period: Float, zeta: Float): SdofF32 =
    JavaDynamics.sdofFromPeriod(period, zeta)

/**
 * Returns the system from mass, stiffness and viscous damping.
 *
 * @param m mass matrix, row-major, n by n values
 * @param k stiffness matrix, row-major, n by n values
 * @param c damping matrix, row-major, n by n values
 * @return the system
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofFromMassStiffness(m: Double, k: Double, c: Double): Sdof =
    JavaDynamics.sdofFromMassStiffness(m, k, c)

/**
 * Returns the system from mass, stiffness and viscous damping.
 *
 * @param m mass matrix, row-major, n by n values
 * @param k stiffness matrix, row-major, n by n values
 * @param c damping matrix, row-major, n by n values
 * @return the system
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofFromMassStiffness(m: Float, k: Float, c: Float): SdofF32 =
    JavaDynamics.sdofFromMassStiffness(m, k, c)

/**
 * Returns harmonic factors [rd, phase, rv, ra, tr].
 *
 * @param zeta damping ratio
 * @param r responses in mode order
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun harmonicResponse(zeta: Double, r: Double): DoubleArray =
    JavaDynamics.harmonicResponse(zeta, r)

/**
 * Returns harmonic factors [rd, phase, rv, ra, tr].
 *
 * @param zeta damping ratio
 * @param r responses in mode order
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun harmonicResponse(zeta: Float, r: Float): FloatArray =
    JavaDynamics.harmonicResponse(zeta, r)

/**
 * Returns the resonance peak [r_peak, rd_peak].
 *
 * @param zeta damping ratio
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun resonancePeak(zeta: Double): DoubleArray =
    JavaDynamics.resonancePeak(zeta)

/**
 * Returns the resonance peak [r_peak, rd_peak].
 *
 * @param zeta damping ratio
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun resonancePeak(zeta: Float): FloatArray =
    JavaDynamics.resonancePeak(zeta)

/**
 * Returns Rayleigh coefficients [a0, a1].
 *
 * @param omegaI first angular frequency
 * @param omegaJ second angular frequency
 * @param zetaI first damping ratio
 * @param zetaJ second damping ratio
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rayleighCoefficients(omegaI: Double, omegaJ: Double, zetaI: Double, zetaJ: Double): DoubleArray =
    JavaDynamics.rayleighCoefficients(omegaI, omegaJ, zetaI, zetaJ)

/**
 * Returns Rayleigh coefficients [a0, a1].
 *
 * @param omegaI first angular frequency
 * @param omegaJ second angular frequency
 * @param zetaI first damping ratio
 * @param zetaJ second damping ratio
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rayleighCoefficients(omegaI: Float, omegaJ: Float, zetaI: Float, zetaJ: Float): FloatArray =
    JavaDynamics.rayleighCoefficients(omegaI, omegaJ, zetaI, zetaJ)

/**
 * Returns the Rayleigh damping ratio at omega.
 *
 * @param a0 mass-proportional coefficient
 * @param a1 stiffness-proportional coefficient
 * @param omega angular frequency
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rayleighRatio(a0: Double, a1: Double, omega: Double): Double =
    JavaDynamics.rayleighRatio(a0, a1, omega)

/**
 * Returns the Rayleigh damping ratio at omega.
 *
 * @param a0 mass-proportional coefficient
 * @param a1 stiffness-proportional coefficient
 * @param omega angular frequency
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rayleighRatio(a0: Float, a1: Float, omega: Float): Float =
    JavaDynamics.rayleighRatio(a0, a1, omega)

/**
 * Returns damping ratio from free decay peaks separated by cycles.
 *
 * @param uFirst first peak
 * @param uLast last peak
 * @param cycles number of cycles between the two peaks
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun zetaFromDecay(uFirst: Double, uLast: Double, cycles: Int): Double =
    JavaDynamics.zetaFromDecay(uFirst, uLast, cycles)

/**
 * Returns damping ratio from free decay peaks separated by cycles.
 *
 * @param uFirst first peak
 * @param uLast last peak
 * @param cycles number of cycles between the two peaks
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun zetaFromDecay(uFirst: Float, uLast: Float, cycles: Int): Float =
    JavaDynamics.zetaFromDecay(uFirst, uLast, cycles)

/**
 * Returns damping ratio from displacement half-power frequencies.
 *
 * @param f1 lower half-power frequency
 * @param f2 upper half-power frequency
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun zetaFromHalfPower(f1: Double, f2: Double): Double =
    JavaDynamics.zetaFromHalfPower(f1, f2)

/**
 * Returns damping ratio from displacement half-power frequencies.
 *
 * @param f1 lower half-power frequency
 * @param f2 upper half-power frequency
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun zetaFromHalfPower(f1: Float, f2: Float): Float =
    JavaDynamics.zetaFromHalfPower(f1, f2)

/**
 * Returns the equal-damping CQC correlation coefficient.
 *
 * @param beta Newmark beta setting, or the frequency ratio
 * @param zeta damping ratio
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun cqcCorrelation(beta: Double, zeta: Double): Double =
    JavaDynamics.cqcCorrelation(beta, zeta)

/**
 * Returns the equal-damping CQC correlation coefficient.
 *
 * @param beta Newmark beta setting, or the frequency ratio
 * @param zeta damping ratio
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun cqcCorrelation(beta: Float, zeta: Float): Float =
    JavaDynamics.cqcCorrelation(beta, zeta)

/**
 * Returns the natural period.
 *
 * @param sys the system
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofPeriod(sys: Sdof): Double =
    JavaDynamics.sdofPeriod(sys)

/**
 * Returns the natural period.
 *
 * @param sys the system
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofPeriod(sys: SdofF32): Float =
    JavaDynamics.sdofPeriod(sys)

/**
 * Returns damped angular frequency, or zero for critical or overdamping.
 *
 * @param sys the system
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofDampedOmega(sys: Sdof): Double =
    JavaDynamics.sdofDampedOmega(sys)

/**
 * Returns damped angular frequency, or zero for critical or overdamping.
 *
 * @param sys the system
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun sdofDampedOmega(sys: SdofF32): Float =
    JavaDynamics.sdofDampedOmega(sys)

/**
 * Returns free vibration [u, v, a] at time t.
 *
 * @param sys the system
 * @param u0 start displacement
 * @param v0 start speed
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun freeResponse(sys: Sdof, u0: Double, v0: Double, t: Double): DoubleArray =
    JavaDynamics.freeResponse(sys, u0, v0, t)

/**
 * Returns free vibration [u, v, a] at time t.
 *
 * @param sys the system
 * @param u0 start displacement
 * @param v0 start speed
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun freeResponse(sys: SdofF32, u0: Float, v0: Float, t: Float): FloatArray =
    JavaDynamics.freeResponse(sys, u0, v0, t)

/**
 * Returns step response [u, v] per unit static deflection.
 *
 * @param sys the system
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun stepResponse(sys: Sdof, t: Double): DoubleArray =
    JavaDynamics.stepResponse(sys, t)

/**
 * Returns step response [u, v] per unit static deflection.
 *
 * @param sys the system
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun stepResponse(sys: SdofF32, t: Float): FloatArray =
    JavaDynamics.stepResponse(sys, t)

/**
 * Returns rectangular pulse response [u, v] per unit static deflection.
 *
 * @param sys the system
 * @param td pulse length
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rectangularPulseResponse(sys: Sdof, td: Double, t: Double): DoubleArray =
    JavaDynamics.rectangularPulseResponse(sys, td, t)

/**
 * Returns rectangular pulse response [u, v] per unit static deflection.
 *
 * @param sys the system
 * @param td pulse length
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rectangularPulseResponse(sys: SdofF32, td: Float, t: Float): FloatArray =
    JavaDynamics.rectangularPulseResponse(sys, td, t)

/**
 * Returns ramp step response [u, v] per unit static deflection.
 *
 * @param sys the system
 * @param tr rise time
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rampStepResponse(sys: Sdof, tr: Double, t: Double): DoubleArray =
    JavaDynamics.rampStepResponse(sys, tr, t)

/**
 * Returns ramp step response [u, v] per unit static deflection.
 *
 * @param sys the system
 * @param tr rise time
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rampStepResponse(sys: SdofF32, tr: Float, t: Float): FloatArray =
    JavaDynamics.rampStepResponse(sys, tr, t)

/**
 * m,k,c have n n values.
 *
 * @param a0 mass-proportional coefficient
 * @param a1 stiffness-proportional coefficient
 * @param m mass matrix, row-major, n by n values
 * @param k stiffness matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rayleighDampingMatrix(a0: Double, a1: Double, m: DoubleArray, k: DoubleArray, n: Int): DoubleArray =
    JavaDynamics.rayleighDampingMatrix(a0, a1, m, k, n)

/**
 * m,k,c have n n values.
 *
 * @param a0 mass-proportional coefficient
 * @param a1 stiffness-proportional coefficient
 * @param m mass matrix, row-major, n by n values
 * @param k stiffness matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun rayleighDampingMatrix(a0: Float, a1: Float, m: FloatArray, k: FloatArray, n: Int): FloatArray =
    JavaDynamics.rayleighDampingMatrix(a0, a1, m, k, n)

/**
 * m,phi,work,c have n n values; omega2,zeta have n.
 *
 * @param m mass matrix, row-major, n by n values
 * @param phi mode shapes
 * @param omega2 squared angular frequencies
 * @param zeta damping ratio
 * @param n number of degrees of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalDampingMatrix(m: DoubleArray, phi: DoubleArray, omega2: DoubleArray, zeta: DoubleArray, n: Int): DoubleArray =
    JavaDynamics.modalDampingMatrix(m, phi, omega2, zeta, n)

/**
 * m,phi,work,c have n n values; omega2,zeta have n.
 *
 * @param m mass matrix, row-major, n by n values
 * @param phi mode shapes
 * @param omega2 squared angular frequencies
 * @param zeta damping ratio
 * @param n number of degrees of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalDampingMatrix(m: FloatArray, phi: FloatArray, omega2: FloatArray, zeta: FloatArray, n: Int): FloatArray =
    JavaDynamics.modalDampingMatrix(m, phi, omega2, zeta, n)

/**
 * c,phi have n n values; omega2,zeta have n.
 *
 * @param c damping matrix, row-major, n by n values
 * @param phi mode shapes
 * @param omega2 squared angular frequencies
 * @param n number of degrees of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalDampingRatios(c: DoubleArray, phi: DoubleArray, omega2: DoubleArray, n: Int): DoubleArray =
    JavaDynamics.modalDampingRatios(c, phi, omega2, n)

/**
 * c,phi have n n values; omega2,zeta have n.
 *
 * @param c damping matrix, row-major, n by n values
 * @param phi mode shapes
 * @param omega2 squared angular frequencies
 * @param n number of degrees of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalDampingRatios(c: FloatArray, phi: FloatArray, omega2: FloatArray, n: Int): FloatArray =
    JavaDynamics.modalDampingRatios(c, phi, omega2, n)

/**
 * p has samples values; out has samples rows [u,v,a,plastic displacement].
 *
 * @param sys the system
 * @param yieldForce yield force
 * @param hardening hardening ratio
 * @param dt time step
 * @param p load per unit mass at each time step
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun newmarkBilinear(sys: Sdof, yieldForce: Double, hardening: Double, dt: Double, p: DoubleArray): DoubleArray =
    JavaDynamics.newmarkBilinear(sys, yieldForce, hardening, dt, p)

/**
 * p has samples values; out has samples rows [u,v,a,plastic displacement].
 *
 * @param sys the system
 * @param yieldForce yield force
 * @param hardening hardening ratio
 * @param dt time step
 * @param p load per unit mass at each time step
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun newmarkBilinear(sys: SdofF32, yieldForce: Float, hardening: Float, dt: Float, p: FloatArray): FloatArray =
    JavaDynamics.newmarkBilinear(sys, yieldForce, hardening, dt, p)

/**
 * m,c,k have n n values; u0,v0 have n; p has p_len values (sample-major); out has 3 p_len values; work has newmark_mdof_work_len(n). Work may change on error.
 *
 * @param m mass matrix, row-major, n by n values
 * @param c damping matrix, row-major, n by n values
 * @param k stiffness matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param u0 start displacement
 * @param v0 start speed
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun newmarkMdof(m: DoubleArray, c: DoubleArray, k: DoubleArray, n: Int, dt: Double, p: DoubleArray, u0: DoubleArray, v0: DoubleArray): DoubleArray =
    JavaDynamics.newmarkMdof(m, c, k, n, dt, p, u0, v0)

/**
 * m,c,k have n n values; u0,v0 have n; p has p_len values (sample-major); out has 3 p_len values; work has newmark_mdof_work_len(n). Work may change on error.
 *
 * @param m mass matrix, row-major, n by n values
 * @param c damping matrix, row-major, n by n values
 * @param k stiffness matrix, row-major, n by n values
 * @param n number of degrees of freedom
 * @param dt time step
 * @param p load per unit mass at each time step
 * @param u0 start displacement
 * @param v0 start speed
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun newmarkMdof(m: FloatArray, c: FloatArray, k: FloatArray, n: Int, dt: Float, p: FloatArray, u0: FloatArray, v0: FloatArray): FloatArray =
    JavaDynamics.newmarkMdof(m, c, k, n, dt, p, u0, v0)

/**
 * ag has samples values; out has samples rows [kinetic,strain,damping,input].
 *
 * @param sys the system
 * @param dt time step
 * @param ag ground acceleration at each time step
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun energyHistory(sys: Sdof, dt: Double, ag: DoubleArray): DoubleArray =
    JavaDynamics.energyHistory(sys, dt, ag)

/**
 * ag has samples values; out has samples rows [kinetic,strain,damping,input].
 *
 * @param sys the system
 * @param dt time step
 * @param ag ground acceleration at each time step
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun energyHistory(sys: SdofF32, dt: Float, ag: FloatArray): FloatArray =
    JavaDynamics.energyHistory(sys, dt, ag)

/**
 * ag has samples values; periods has periods_len values; out has periods_len pairs. Earlier rows may change on error.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun inputEnergySpectrum(ag: DoubleArray, dt: Double, zeta: Double, periods: DoubleArray): DoubleArray =
    JavaDynamics.inputEnergySpectrum(ag, dt, zeta, periods)

/**
 * ag has samples values; periods has periods_len values; out has periods_len pairs. Earlier rows may change on error.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun inputEnergySpectrum(ag: FloatArray, dt: Float, zeta: Float, periods: FloatArray): FloatArray =
    JavaDynamics.inputEnergySpectrum(ag, dt, zeta, periods)

/**
 * omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
 *
 * @param omega2 squared angular frequencies
 * @param phi mode shapes
 * @param n number of degrees of freedom
 * @param gamma Newmark gamma setting
 * @param zeta damping ratio
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param dof zero-based index of the degree of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalTimeHistory(omega2: DoubleArray, phi: DoubleArray, n: Int, gamma: DoubleArray, zeta: Double, ag: DoubleArray, dt: Double, dof: Int): DoubleArray =
    JavaDynamics.modalTimeHistory(omega2, phi, n, gamma, zeta, ag, dt, dof)

/**
 * omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
 *
 * @param omega2 squared angular frequencies
 * @param phi mode shapes
 * @param n number of degrees of freedom
 * @param gamma Newmark gamma setting
 * @param zeta damping ratio
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param dof zero-based index of the degree of freedom
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalTimeHistory(omega2: FloatArray, phi: FloatArray, n: Int, gamma: FloatArray, zeta: Float, ag: FloatArray, dt: Float, dof: Int): FloatArray =
    JavaDynamics.modalTimeHistory(omega2, phi, n, gamma, zeta, ag, dt, dof)

/**
 * omega2,force have n values; phi has n n; out has n [real,imaginary] pairs.
 *
 * @param omega2 squared angular frequencies
 * @param phi mode shapes
 * @param n number of degrees of freedom
 * @param zeta damping ratio
 * @param force force vector
 * @param w forcing angular frequency
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalForceFrf(omega2: DoubleArray, phi: DoubleArray, n: Int, zeta: Double, force: DoubleArray, w: Double): DoubleArray =
    JavaDynamics.modalForceFrf(omega2, phi, n, zeta, force, w)

/**
 * omega2,force have n values; phi has n n; out has n [real,imaginary] pairs.
 *
 * @param omega2 squared angular frequencies
 * @param phi mode shapes
 * @param n number of degrees of freedom
 * @param zeta damping ratio
 * @param force force vector
 * @param w forcing angular frequency
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalForceFrf(omega2: FloatArray, phi: FloatArray, n: Int, zeta: Float, force: FloatArray, w: Float): FloatArray =
    JavaDynamics.modalForceFrf(omega2, phi, n, zeta, force, w)

/**
 * omega2,gamma have n values; phi has n n; out has n [real,imaginary] pairs.
 *
 * @param omega2 squared angular frequencies
 * @param phi mode shapes
 * @param n number of degrees of freedom
 * @param gamma Newmark gamma setting
 * @param zeta damping ratio
 * @param w forcing angular frequency
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalGroundFrf(omega2: DoubleArray, phi: DoubleArray, n: Int, gamma: DoubleArray, zeta: Double, w: Double): DoubleArray =
    JavaDynamics.modalGroundFrf(omega2, phi, n, gamma, zeta, w)

/**
 * omega2,gamma have n values; phi has n n; out has n [real,imaginary] pairs.
 *
 * @param omega2 squared angular frequencies
 * @param phi mode shapes
 * @param n number of degrees of freedom
 * @param gamma Newmark gamma setting
 * @param zeta damping ratio
 * @param w forcing angular frequency
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun modalGroundFrf(omega2: FloatArray, phi: FloatArray, n: Int, gamma: FloatArray, zeta: Float, w: Float): FloatArray =
    JavaDynamics.modalGroundFrf(omega2, phi, n, gamma, zeta, w)

/**
 * ag has samples values; periods has periods_len values; work has samples triples; out has periods_len [SD,total acceleration] pairs. Work and earlier rows may change on error.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun responseSpectrumTotal(ag: DoubleArray, dt: Double, zeta: Double, periods: DoubleArray): DoubleArray =
    JavaDynamics.responseSpectrumTotal(ag, dt, zeta, periods)

/**
 * ag has samples values; periods has periods_len values; work has samples triples; out has periods_len [SD,total acceleration] pairs. Work and earlier rows may change on error.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun responseSpectrumTotal(ag: FloatArray, dt: Float, zeta: Float, periods: FloatArray): FloatArray =
    JavaDynamics.responseSpectrumTotal(ag, dt, zeta, periods)

/**
 * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
 *
 * @param sys the system
 * @param yieldForce yield force
 * @param hardening hardening ratio
 * @param dt time step
 * @param ag ground acceleration at each time step
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun ductilityDemand(sys: Sdof, yieldForce: Double, hardening: Double, dt: Double, ag: DoubleArray): Double =
    JavaDynamics.ductilityDemand(sys, yieldForce, hardening, dt, ag)

/**
 * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
 *
 * @param sys the system
 * @param yieldForce yield force
 * @param hardening hardening ratio
 * @param dt time step
 * @param ag ground acceleration at each time step
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun ductilityDemand(sys: SdofF32, yieldForce: Float, hardening: Float, dt: Float, ag: FloatArray): Float =
    JavaDynamics.ductilityDemand(sys, yieldForce, hardening, dt, ag)

/**
 * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
 *
 * @param sys the system
 * @param mu target ductility
 * @param hardening hardening ratio
 * @param dt time step
 * @param ag ground acceleration at each time step
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun yieldStrengthForDuctility(sys: Sdof, mu: Double, hardening: Double, dt: Double, ag: DoubleArray): Double =
    JavaDynamics.yieldStrengthForDuctility(sys, mu, hardening, dt, ag)

/**
 * ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
 *
 * @param sys the system
 * @param mu target ductility
 * @param hardening hardening ratio
 * @param dt time step
 * @param ag ground acceleration at each time step
 * @return the result value
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun yieldStrengthForDuctility(sys: SdofF32, mu: Float, hardening: Float, dt: Float, ag: FloatArray): Float =
    JavaDynamics.yieldStrengthForDuctility(sys, mu, hardening, dt, ag)

/**
 * ag has samples values; periods has periods_len; work has samples quadruples; out has periods_len [yield force,SD,ductility] triples. Work and earlier rows may change on error.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param mu target ductility
 * @param hardening hardening ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun constantDuctilitySpectrum(ag: DoubleArray, dt: Double, zeta: Double, mu: Double, hardening: Double, periods: DoubleArray): DoubleArray =
    JavaDynamics.constantDuctilitySpectrum(ag, dt, zeta, mu, hardening, periods)

/**
 * ag has samples values; periods has periods_len; work has samples quadruples; out has periods_len [yield force,SD,ductility] triples. Work and earlier rows may change on error.
 *
 * @param ag ground acceleration at each time step
 * @param dt time step
 * @param zeta damping ratio
 * @param mu target ductility
 * @param hardening hardening ratio
 * @param periods natural periods
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun constantDuctilitySpectrum(ag: FloatArray, dt: Float, zeta: Float, mu: Float, hardening: Float, periods: FloatArray): FloatArray =
    JavaDynamics.constantDuctilitySpectrum(ag, dt, zeta, mu, hardening, periods)

/**
 * Returns half_sine_pulse_response [u,v].
 *
 * @param sys the system
 * @param td pulse length
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun halfSinePulseResponse(sys: Sdof, td: Double, t: Double): DoubleArray =
    JavaDynamics.halfSinePulseResponse(sys, td, t)

/**
 * Returns half_sine_pulse_response [u,v].
 *
 * @param sys the system
 * @param td pulse length
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun halfSinePulseResponse(sys: SdofF32, td: Float, t: Float): FloatArray =
    JavaDynamics.halfSinePulseResponse(sys, td, t)

/**
 * Returns triangular_pulse_response [u,v].
 *
 * @param sys the system
 * @param td pulse length
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun triangularPulseResponse(sys: Sdof, td: Double, t: Double): DoubleArray =
    JavaDynamics.triangularPulseResponse(sys, td, t)

/**
 * Returns triangular_pulse_response [u,v].
 *
 * @param sys the system
 * @param td pulse length
 * @param t time
 * @return the result values, in the order of the C library
 * @throws DynamicsException when the library rejects the input or a length is wrong
 */
public fun triangularPulseResponse(sys: SdofF32, td: Float, t: Float): FloatArray =
    JavaDynamics.triangularPulseResponse(sys, td, t)

/**
 * Uncertain form of rayleighCoefficients  [a0, a1]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param omegaI measured input omega_i
 * @param omegaJ measured input omega_j
 * @param zetaI measured input zeta_i
 * @param zetaJ measured input zeta_j
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun rayleighCoefficients(omegaI: Measured, omegaJ: Measured, zetaI: Measured, zetaJ: Measured): Array<Uncertain> =
    JavaDynamics.rayleighCoefficients(omegaI, omegaJ, zetaI, zetaJ)

/**
 * Lower-level form of rayleighCoefficients  [a0, a1]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun rayleighCoefficientsPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.rayleighCoefficientsPropagate(value, stdDev, corr)

/**
 * Uncertain form of rayleighRatio: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param a0 measured input a0
 * @param a1 measured input a1
 * @param omega measured input omega
 * @return the result with its standard deviation, gradient and warnings
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun rayleighRatio(a0: Measured, a1: Measured, omega: Measured): Uncertain =
    JavaDynamics.rayleighRatio(a0, a1, omega)

/**
 * Lower-level form of rayleighRatio: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun rayleighRatioPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.rayleighRatioPropagate(value, stdDev, corr)

/**
 * Uncertain form of zetaFromDecay: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param uFirst measured input u_first
 * @param uLast measured input u_last
 * @param cycles number of cycles, an exact count
 * @return the result with its standard deviation, gradient and warnings
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun zetaFromDecay(uFirst: Measured, uLast: Measured, cycles: Int): Uncertain =
    JavaDynamics.zetaFromDecay(uFirst, uLast, cycles)

/**
 * Lower-level form of zetaFromDecay: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @param cycles number of cycles, an exact count
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun zetaFromDecayPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null, cycles: Int): Array<Uncertain> =
    JavaDynamics.zetaFromDecayPropagate(value, stdDev, corr, cycles)

/**
 * Uncertain form of zetaFromHalfPower: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param f1 measured input f1
 * @param f2 measured input f2
 * @return the result with its standard deviation, gradient and warnings
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun zetaFromHalfPower(f1: Measured, f2: Measured): Uncertain =
    JavaDynamics.zetaFromHalfPower(f1, f2)

/**
 * Lower-level form of zetaFromHalfPower: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun zetaFromHalfPowerPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.zetaFromHalfPowerPropagate(value, stdDev, corr)

/**
 * Uncertain form of cqcCorrelation: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param beta measured input beta
 * @param zeta measured input zeta
 * @return the result with its standard deviation, gradient and warnings
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun cqcCorrelation(beta: Measured, zeta: Measured): Uncertain =
    JavaDynamics.cqcCorrelation(beta, zeta)

/**
 * Lower-level form of cqcCorrelation: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun cqcCorrelationPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.cqcCorrelationPropagate(value, stdDev, corr)

/**
 * Uncertain form of harmonicResponse  [rd, phase, rv, ra, tr]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param zeta measured input zeta
 * @param r measured input r
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun harmonicResponse(zeta: Measured, r: Measured): Array<Uncertain> =
    JavaDynamics.harmonicResponse(zeta, r)

/**
 * Lower-level form of harmonicResponse  [rd, phase, rv, ra, tr]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun harmonicResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.harmonicResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of resonancePeak  [ratio, amplification]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param zeta measured input zeta
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun resonancePeak(zeta: Measured): Array<Uncertain> =
    JavaDynamics.resonancePeak(zeta)

/**
 * Lower-level form of resonancePeak  [ratio, amplification]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun resonancePeakPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.resonancePeakPropagate(value, stdDev, corr)

/**
 * Uncertain form of freeResponse  [u, v, a]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @param u0 measured input u0
 * @param v0 measured input v0
 * @param t measured input t
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun freeResponse(sys: MeasuredSdof, u0: Measured, v0: Measured, t: Measured): Array<Uncertain> =
    JavaDynamics.freeResponse(sys, u0, v0, t)

/**
 * Lower-level form of freeResponse  [u, v, a]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun freeResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.freeResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of stepResponse  [u, v]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @param t measured input t
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun stepResponse(sys: MeasuredSdof, t: Measured): Array<Uncertain> =
    JavaDynamics.stepResponse(sys, t)

/**
 * Lower-level form of stepResponse  [u, v]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun stepResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.stepResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of rectangularPulseResponse  [u, v]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @param td measured input td
 * @param t measured input t
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun rectangularPulseResponse(sys: MeasuredSdof, td: Measured, t: Measured): Array<Uncertain> =
    JavaDynamics.rectangularPulseResponse(sys, td, t)

/**
 * Lower-level form of rectangularPulseResponse  [u, v]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun rectangularPulseResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.rectangularPulseResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of rampStepResponse  [u, v]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @param tr measured input tr
 * @param t measured input t
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun rampStepResponse(sys: MeasuredSdof, tr: Measured, t: Measured): Array<Uncertain> =
    JavaDynamics.rampStepResponse(sys, tr, t)

/**
 * Lower-level form of rampStepResponse  [u, v]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun rampStepResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.rampStepResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of halfSinePulseResponse  [u, v]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @param td measured input td
 * @param t measured input t
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun halfSinePulseResponse(sys: MeasuredSdof, td: Measured, t: Measured): Array<Uncertain> =
    JavaDynamics.halfSinePulseResponse(sys, td, t)

/**
 * Lower-level form of halfSinePulseResponse  [u, v]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun halfSinePulseResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.halfSinePulseResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of triangularPulseResponse  [u, v]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @param td measured input td
 * @param t measured input t
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun triangularPulseResponse(sys: MeasuredSdof, td: Measured, t: Measured): Array<Uncertain> =
    JavaDynamics.triangularPulseResponse(sys, td, t)

/**
 * Lower-level form of triangularPulseResponse  [u, v]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun triangularPulseResponsePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.triangularPulseResponsePropagate(value, stdDev, corr)

/**
 * Uncertain form of sdofNew  [omega, zeta]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param omega measured input omega
 * @param zeta measured input zeta
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun sdofNew(omega: Measured, zeta: Measured): Array<Uncertain> =
    JavaDynamics.sdofNew(omega, zeta)

/**
 * Lower-level form of sdofNew  [omega, zeta]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun sdofNewPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.sdofNewPropagate(value, stdDev, corr)

/**
 * Uncertain form of sdofFromPeriod  [omega, zeta]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param period measured input period
 * @param zeta measured input zeta
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun sdofFromPeriod(period: Measured, zeta: Measured): Array<Uncertain> =
    JavaDynamics.sdofFromPeriod(period, zeta)

/**
 * Lower-level form of sdofFromPeriod  [omega, zeta]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun sdofFromPeriodPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.sdofFromPeriodPropagate(value, stdDev, corr)

/**
 * Uncertain form of sdofFromMassStiffness  [omega, zeta]: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param m measured input m
 * @param k measured input k
 * @param c measured input c
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun sdofFromMassStiffness(m: Measured, k: Measured, c: Measured): Array<Uncertain> =
    JavaDynamics.sdofFromMassStiffness(m, k, c)

/**
 * Lower-level form of sdofFromMassStiffness  [omega, zeta]: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun sdofFromMassStiffnessPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.sdofFromMassStiffnessPropagate(value, stdDev, corr)

/**
 * Uncertain form of sdofPeriod: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @return the result with its standard deviation, gradient and warnings
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun sdofPeriod(sys: MeasuredSdof): Uncertain =
    JavaDynamics.sdofPeriod(sys)

/**
 * Lower-level form of sdofPeriod: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun sdofPeriodPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.sdofPeriodPropagate(value, stdDev, corr)

/**
 * Uncertain form of sdofDampedOmega: the same name, one [Measured] for each input, in the order of the plain method.
 * The value has the same bits as the plain result.
 *
 * @param sys the system, with a measured omega and zeta
 * @return the result with its standard deviation, gradient and warnings
 * @throws DynamicsException when an input is rejected, or no output is available
 */
public fun sdofDampedOmega(sys: MeasuredSdof): Uncertain =
    JavaDynamics.sdofDampedOmega(sys)

/**
 * Lower-level form of sdofDampedOmega: arrays and an optional correlation matrix.
 *
 * @param value nominal values, in the order of the inputs (omega and zeta of the system first)
 * @param stdDev standard deviations, one for each value
 * @param corr row-major correlation matrix, or null for independent inputs
 * @return one result for each output, in the order of the plain method
 * @throws DynamicsException when an input or the matrix is rejected, or no output is available
 */
public fun sdofDampedOmegaPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> =
    JavaDynamics.sdofDampedOmegaPropagate(value, stdDev, corr)
