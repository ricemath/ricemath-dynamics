// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathDynamics

/// Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
public func newmark(_ sys: Sdof, gamma: Double, beta: Double, dt: Double, p: [Double], initial: [Double]) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_newmark(&sysC, gamma, beta, dt, p, p.count, initial, &out, &detail)
    try check(code, detail)
    return out
}

/// Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
public func newmark(_ sys: SdofFloat, gamma: Float, beta: Float, dt: Float, p: [Float], initial: [Float]) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_newmark_f32(&sysC, gamma, beta, dt, p, p.count, initial, &out, &detail)
    try check(code, detail)
    return out
}

/// Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
public func centralDifference(_ sys: Sdof, dt: Double, p: [Double], initial: [Double]) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_central_difference(&sysC, dt, p, p.count, initial, &out, &detail)
    try check(code, detail)
    return out
}

/// Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
public func centralDifference(_ sys: SdofFloat, dt: Float, p: [Float], initial: [Float]) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_central_difference_f32(&sysC, dt, p, p.count, initial, &out, &detail)
    try check(code, detail)
    return out
}

/// Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
public func piecewiseExact(_ sys: Sdof, dt: Double, p: [Double], initial: [Double]) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_piecewise_exact(&sysC, dt, p, p.count, initial, &out, &detail)
    try check(code, detail)
    return out
}

/// Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.
public func piecewiseExact(_ sys: SdofFloat, dt: Float, p: [Float], initial: [Float]) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_piecewise_exact_f32(&sysC, dt, p, p.count, initial, &out, &detail)
    try check(code, detail)
    return out
}

/// Peak: p has n samples in time order; out holds one peak displacement.
public func piecewisePeak(_ sys: Sdof, dt: Double, p: [Double]) throws -> Double {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_piecewise_peak(&sysC, dt, p, p.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Peak: p has n samples in time order; out holds one peak displacement.
public func piecewisePeak(_ sys: SdofFloat, dt: Float, p: [Float]) throws -> Float {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_piecewise_peak_f32(&sysC, dt, p, p.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows.
public func responseSpectrum(_ ag: [Double], dt: Double, zeta: Double, periods: [Double]) throws -> [Double] {
    var out = [Double](repeating: 0, count: 3*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_response_spectrum(ag, ag.count, dt, zeta, periods, periods.count, &out, &detail)
    try check(code, detail)
    return out
}

/// Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows.
public func responseSpectrum(_ ag: [Float], dt: Float, zeta: Float, periods: [Float]) throws -> [Float] {
    var out = [Float](repeating: 0, count: 3*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_response_spectrum_f32(ag, ag.count, dt, zeta, periods, periods.count, &out, &detail)
    try check(code, detail)
    return out
}

public struct Modes: Sendable, Equatable {
    public let omega2: [Double]
    public let phi: [Double]
    public init(omega2: [Double], phi: [Double]) {
        self.omega2 = omega2
        self.phi = phi
    }
}

/// Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`.
public func modes(_ k: [Double], m: [Double], n: Int) throws -> Modes {
    var omega2 = [Double](repeating: 0, count: n)
    var phi = [Double](repeating: 0, count: n*n)
    var work = [Double](repeating: 0, count: rm_dynamics_modes_work_len(n))
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modes(k, m, n, &omega2, &phi, &work, &detail)
    try check(code, detail)
    return Modes(omega2: omega2, phi: phi)
}

public struct ModesFloat: Sendable, Equatable {
    public let omega2: [Float]
    public let phi: [Float]
    public init(omega2: [Float], phi: [Float]) {
        self.omega2 = omega2
        self.phi = phi
    }
}

/// Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`.
public func modes(_ k: [Float], m: [Float], n: Int) throws -> ModesFloat {
    var omega2 = [Float](repeating: 0, count: n)
    var phi = [Float](repeating: 0, count: n*n)
    var work = [Float](repeating: 0, count: rm_dynamics_modes_work_len(n))
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modes_f32(k, m, n, &omega2, &phi, &work, &detail)
    try check(code, detail)
    return ModesFloat(omega2: omega2, phi: phi)
}

/// Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.
public func participation(_ m: [Double], n: Int, phi: [Double], iota: [Double]) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_participation(m, n, phi, iota, &out, &detail)
    try check(code, detail)
    return out
}

/// Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.
public func participation(_ m: [Float], n: Int, phi: [Float], iota: [Float]) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_participation_f32(m, n, phi, iota, &out, &detail)
    try check(code, detail)
    return out
}

/// SRSS: r holds n responses in mode order; out holds one combined response.
public func srss(_ r: [Double]) throws -> Double {
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_srss(r, r.count, &out, &detail)
    try check(code, detail)
    return out
}

/// SRSS: r holds n responses in mode order; out holds one combined response.
public func srss(_ r: [Float]) throws -> Float {
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_srss_f32(r, r.count, &out, &detail)
    try check(code, detail)
    return out
}

/// CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response.
public func cqc(_ r: [Double], omega: [Double], zeta: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_cqc(r, r.count, omega, omega.count, zeta, &out, &detail)
    try check(code, detail)
    return out
}

/// CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response.
public func cqc(_ r: [Float], omega: [Float], zeta: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_cqc_f32(r, r.count, omega, omega.count, zeta, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the system from angular frequency and damping ratio.
public func sdofNew(_ omega: Double, zeta: Double) throws -> Sdof {
    var out = rm_dynamics_sdof(omega: 0, zeta: 0)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_new(omega, zeta, &out, &detail)
    try check(code, detail)
    return Sdof(omega: out.omega, zeta: out.zeta)
}

/// Returns the system from angular frequency and damping ratio.
public func sdofNew(_ omega: Float, zeta: Float) throws -> SdofFloat {
    var out = rm_dynamics_sdof_f32(omega: 0, zeta: 0)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_new_f32(omega, zeta, &out, &detail)
    try check(code, detail)
    return SdofFloat(omega: out.omega, zeta: out.zeta)
}

/// Returns the system from period and damping ratio.
public func sdofFromPeriod(_ period: Double, zeta: Double) throws -> Sdof {
    var out = rm_dynamics_sdof(omega: 0, zeta: 0)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_from_period(period, zeta, &out, &detail)
    try check(code, detail)
    return Sdof(omega: out.omega, zeta: out.zeta)
}

/// Returns the system from period and damping ratio.
public func sdofFromPeriod(_ period: Float, zeta: Float) throws -> SdofFloat {
    var out = rm_dynamics_sdof_f32(omega: 0, zeta: 0)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_from_period_f32(period, zeta, &out, &detail)
    try check(code, detail)
    return SdofFloat(omega: out.omega, zeta: out.zeta)
}

/// Returns the system from mass, stiffness and viscous damping.
public func sdofFromMassStiffness(_ m: Double, k: Double, c: Double) throws -> Sdof {
    var out = rm_dynamics_sdof(omega: 0, zeta: 0)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_from_mass_stiffness(m, k, c, &out, &detail)
    try check(code, detail)
    return Sdof(omega: out.omega, zeta: out.zeta)
}

/// Returns the system from mass, stiffness and viscous damping.
public func sdofFromMassStiffness(_ m: Float, k: Float, c: Float) throws -> SdofFloat {
    var out = rm_dynamics_sdof_f32(omega: 0, zeta: 0)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_from_mass_stiffness_f32(m, k, c, &out, &detail)
    try check(code, detail)
    return SdofFloat(omega: out.omega, zeta: out.zeta)
}

/// Returns harmonic factors [rd, phase, rv, ra, tr].
public func harmonicResponse(_ zeta: Double, r: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 5)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_harmonic_response(zeta, r, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns harmonic factors [rd, phase, rv, ra, tr].
public func harmonicResponse(_ zeta: Float, r: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 5)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_harmonic_response_f32(zeta, r, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the resonance peak `[r_peak, rd_peak]`.
public func resonancePeak(_ zeta: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_resonance_peak(zeta, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the resonance peak `[r_peak, rd_peak]`.
public func resonancePeak(_ zeta: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_resonance_peak_f32(zeta, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns Rayleigh coefficients [a0, a1].
public func rayleighCoefficients(_ omegaI: Double, omegaJ: Double, zetaI: Double, zetaJ: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_coefficients(omegaI, omegaJ, zetaI, zetaJ, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns Rayleigh coefficients [a0, a1].
public func rayleighCoefficients(_ omegaI: Float, omegaJ: Float, zetaI: Float, zetaJ: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_coefficients_f32(omegaI, omegaJ, zetaI, zetaJ, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the Rayleigh damping ratio at omega.
public func rayleighRatio(_ a0: Double, a1: Double, omega: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_ratio(a0, a1, omega, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the Rayleigh damping ratio at omega.
public func rayleighRatio(_ a0: Float, a1: Float, omega: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_ratio_f32(a0, a1, omega, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns damping ratio from free decay peaks separated by cycles.
public func zetaFromDecay(_ uFirst: Double, uLast: Double, cycles: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_zeta_from_decay(uFirst, uLast, cycles, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns damping ratio from free decay peaks separated by cycles.
public func zetaFromDecay(_ uFirst: Float, uLast: Float, cycles: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_zeta_from_decay_f32(uFirst, uLast, cycles, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns damping ratio from displacement half-power frequencies.
public func zetaFromHalfPower(_ f1: Double, f2: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_zeta_from_half_power(f1, f2, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns damping ratio from displacement half-power frequencies.
public func zetaFromHalfPower(_ f1: Float, f2: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_zeta_from_half_power_f32(f1, f2, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the equal-damping CQC correlation coefficient.
public func cqcCorrelation(_ beta: Double, zeta: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_cqc_correlation(beta, zeta, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the equal-damping CQC correlation coefficient.
public func cqcCorrelation(_ beta: Float, zeta: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_cqc_correlation_f32(beta, zeta, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the natural period.
public func sdofPeriod(_ sys: Sdof) throws -> Double {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_period(&sysC, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns the natural period.
public func sdofPeriod(_ sys: SdofFloat) throws -> Float {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_period_f32(&sysC, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns damped angular frequency, or zero for critical or overdamping.
public func sdofDampedOmega(_ sys: Sdof) throws -> Double {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_damped_omega(&sysC, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns damped angular frequency, or zero for critical or overdamping.
public func sdofDampedOmega(_ sys: SdofFloat) throws -> Float {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_damped_omega_f32(&sysC, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns free vibration [u, v, a] at time t.
public func freeResponse(_ sys: Sdof, u0: Double, v0: Double, t: Double) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 3)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_free_response(&sysC, u0, v0, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns free vibration [u, v, a] at time t.
public func freeResponse(_ sys: SdofFloat, u0: Float, v0: Float, t: Float) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 3)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_free_response_f32(&sysC, u0, v0, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns step response [u, v] per unit static deflection.
public func stepResponse(_ sys: Sdof, t: Double) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_step_response(&sysC, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns step response [u, v] per unit static deflection.
public func stepResponse(_ sys: SdofFloat, t: Float) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_step_response_f32(&sysC, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns rectangular pulse response [u, v] per unit static deflection.
public func rectangularPulseResponse(_ sys: Sdof, td: Double, t: Double) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rectangular_pulse_response(&sysC, td, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns rectangular pulse response [u, v] per unit static deflection.
public func rectangularPulseResponse(_ sys: SdofFloat, td: Float, t: Float) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rectangular_pulse_response_f32(&sysC, td, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns ramp step response [u, v] per unit static deflection.
public func rampStepResponse(_ sys: Sdof, tr: Double, t: Double) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_ramp_step_response(&sysC, tr, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns ramp step response [u, v] per unit static deflection.
public func rampStepResponse(_ sys: SdofFloat, tr: Float, t: Float) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_ramp_step_response_f32(&sysC, tr, t, &out, &detail)
    try check(code, detail)
    return out
}

/// m,k,c have n n values.
public func rayleighDampingMatrix(_ a0: Double, a1: Double, m: [Double], k: [Double], n: Int) throws -> [Double] {
    var c = [Double](repeating: 0, count: n*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_damping_matrix(a0, a1, m, k, n, &c, &detail)
    try check(code, detail)
    return c
}

/// m,k,c have n n values.
public func rayleighDampingMatrix(_ a0: Float, a1: Float, m: [Float], k: [Float], n: Int) throws -> [Float] {
    var c = [Float](repeating: 0, count: n*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_damping_matrix_f32(a0, a1, m, k, n, &c, &detail)
    try check(code, detail)
    return c
}

/// m,phi,work,c have n n values; omega2,zeta have n.
public func modalDampingMatrix(_ m: [Double], phi: [Double], omega2: [Double], zeta: [Double], n: Int) throws -> [Double] {
    var work = [Double](repeating: 0, count: n*n)
    var c = [Double](repeating: 0, count: n*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_damping_matrix(m, phi, omega2, zeta, n, &work, &c, &detail)
    try check(code, detail)
    return c
}

/// m,phi,work,c have n n values; omega2,zeta have n.
public func modalDampingMatrix(_ m: [Float], phi: [Float], omega2: [Float], zeta: [Float], n: Int) throws -> [Float] {
    var work = [Float](repeating: 0, count: n*n)
    var c = [Float](repeating: 0, count: n*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_damping_matrix_f32(m, phi, omega2, zeta, n, &work, &c, &detail)
    try check(code, detail)
    return c
}

/// c,phi have n n values; omega2,zeta have n.
public func modalDampingRatios(_ c: [Double], phi: [Double], omega2: [Double], n: Int) throws -> [Double] {
    var zeta = [Double](repeating: 0, count: n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_damping_ratios(c, phi, omega2, n, &zeta, &detail)
    try check(code, detail)
    return zeta
}

/// c,phi have n n values; omega2,zeta have n.
public func modalDampingRatios(_ c: [Float], phi: [Float], omega2: [Float], n: Int) throws -> [Float] {
    var zeta = [Float](repeating: 0, count: n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_damping_ratios_f32(c, phi, omega2, n, &zeta, &detail)
    try check(code, detail)
    return zeta
}

/// p has samples values; out has samples rows `[u,v,a,plastic displacement]`.
public func newmarkBilinear(_ sys: Sdof, yieldForce: Double, hardening: Double, dt: Double, p: [Double]) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 4*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_newmark_bilinear(&sysC, yieldForce, hardening, dt, p, p.count, &out, &detail)
    try check(code, detail)
    return out
}

/// p has samples values; out has samples rows `[u,v,a,plastic displacement]`.
public func newmarkBilinear(_ sys: SdofFloat, yieldForce: Float, hardening: Float, dt: Float, p: [Float]) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 4*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_newmark_bilinear_f32(&sysC, yieldForce, hardening, dt, p, p.count, &out, &detail)
    try check(code, detail)
    return out
}

/// m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error.
public func newmarkMdof(_ m: [Double], c: [Double], k: [Double], n: Int, dt: Double, p: [Double], u0: [Double], v0: [Double]) throws -> [Double] {
    var work = [Double](repeating: 0, count: rm_dynamics_newmark_mdof_work_len(n))
    var out = [Double](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_newmark_mdof(m, c, k, n, dt, p, p.count, u0, v0, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error.
public func newmarkMdof(_ m: [Float], c: [Float], k: [Float], n: Int, dt: Float, p: [Float], u0: [Float], v0: [Float]) throws -> [Float] {
    var work = [Float](repeating: 0, count: rm_dynamics_newmark_mdof_work_len(n))
    var out = [Float](repeating: 0, count: 3*p.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_newmark_mdof_f32(m, c, k, n, dt, p, p.count, u0, v0, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; out has samples rows `[kinetic,strain,damping,input]`.
public func energyHistory(_ sys: Sdof, dt: Double, ag: [Double]) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 4*ag.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_energy_history(&sysC, dt, ag, ag.count, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; out has samples rows `[kinetic,strain,damping,input]`.
public func energyHistory(_ sys: SdofFloat, dt: Float, ag: [Float]) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 4*ag.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_energy_history_f32(&sysC, dt, ag, ag.count, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error.
public func inputEnergySpectrum(_ ag: [Double], dt: Double, zeta: Double, periods: [Double]) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_input_energy_spectrum(ag, ag.count, dt, zeta, periods, periods.count, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error.
public func inputEnergySpectrum(_ ag: [Float], dt: Float, zeta: Float, periods: [Float]) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_input_energy_spectrum_f32(ag, ag.count, dt, zeta, periods, periods.count, &out, &detail)
    try check(code, detail)
    return out
}

/// omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
public func modalTimeHistory(_ omega2: [Double], phi: [Double], n: Int, gamma: [Double], zeta: Double, ag: [Double], dt: Double, dof: Int) throws -> [Double] {
    var work = [Double](repeating: 0, count: 3*ag.count)
    var out = [Double](repeating: 0, count: ag.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_time_history(omega2, phi, n, gamma, zeta, ag, ag.count, dt, dof, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.
public func modalTimeHistory(_ omega2: [Float], phi: [Float], n: Int, gamma: [Float], zeta: Float, ag: [Float], dt: Float, dof: Int) throws -> [Float] {
    var work = [Float](repeating: 0, count: 3*ag.count)
    var out = [Float](repeating: 0, count: ag.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_time_history_f32(omega2, phi, n, gamma, zeta, ag, ag.count, dt, dof, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs.
public func modalForceFrf(_ omega2: [Double], phi: [Double], n: Int, zeta: Double, force: [Double], w: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_force_frf(omega2, phi, n, zeta, force, w, &out, &detail)
    try check(code, detail)
    return out
}

/// omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs.
public func modalForceFrf(_ omega2: [Float], phi: [Float], n: Int, zeta: Float, force: [Float], w: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_force_frf_f32(omega2, phi, n, zeta, force, w, &out, &detail)
    try check(code, detail)
    return out
}

/// omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs.
public func modalGroundFrf(_ omega2: [Double], phi: [Double], n: Int, gamma: [Double], zeta: Double, w: Double) throws -> [Double] {
    var out = [Double](repeating: 0, count: 2*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_ground_frf(omega2, phi, n, gamma, zeta, w, &out, &detail)
    try check(code, detail)
    return out
}

/// omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs.
public func modalGroundFrf(_ omega2: [Float], phi: [Float], n: Int, gamma: [Float], zeta: Float, w: Float) throws -> [Float] {
    var out = [Float](repeating: 0, count: 2*n)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_modal_ground_frf_f32(omega2, phi, n, gamma, zeta, w, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.
public func responseSpectrumTotal(_ ag: [Double], dt: Double, zeta: Double, periods: [Double]) throws -> [Double] {
    var work = [Double](repeating: 0, count: 3*ag.count)
    var out = [Double](repeating: 0, count: 2*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_response_spectrum_total(ag, ag.count, dt, zeta, periods, periods.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.
public func responseSpectrumTotal(_ ag: [Float], dt: Float, zeta: Float, periods: [Float]) throws -> [Float] {
    var work = [Float](repeating: 0, count: 3*ag.count)
    var out = [Float](repeating: 0, count: 2*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_response_spectrum_total_f32(ag, ag.count, dt, zeta, periods, periods.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
public func ductilityDemand(_ sys: Sdof, yieldForce: Double, hardening: Double, dt: Double, ag: [Double]) throws -> Double {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var work = [Double](repeating: 0, count: 4*ag.count)
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_ductility_demand(&sysC, yieldForce, hardening, dt, ag, ag.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
public func ductilityDemand(_ sys: SdofFloat, yieldForce: Float, hardening: Float, dt: Float, ag: [Float]) throws -> Float {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var work = [Float](repeating: 0, count: 4*ag.count)
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_ductility_demand_f32(&sysC, yieldForce, hardening, dt, ag, ag.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
public func yieldStrengthForDuctility(_ sys: Sdof, mu: Double, hardening: Double, dt: Double, ag: [Double]) throws -> Double {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var work = [Double](repeating: 0, count: 4*ag.count)
    var out: Double = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_yield_strength_for_ductility(&sysC, mu, hardening, dt, ag, ag.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.
public func yieldStrengthForDuctility(_ sys: SdofFloat, mu: Float, hardening: Float, dt: Float, ag: [Float]) throws -> Float {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var work = [Float](repeating: 0, count: 4*ag.count)
    var out: Float = 0
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_yield_strength_for_ductility_f32(&sysC, mu, hardening, dt, ag, ag.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.
public func constantDuctilitySpectrum(_ ag: [Double], dt: Double, zeta: Double, mu: Double, hardening: Double, periods: [Double]) throws -> [Double] {
    var work = [Double](repeating: 0, count: 4*ag.count)
    var out = [Double](repeating: 0, count: 3*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_constant_ductility_spectrum(ag, ag.count, dt, zeta, mu, hardening, periods, periods.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.
public func constantDuctilitySpectrum(_ ag: [Float], dt: Float, zeta: Float, mu: Float, hardening: Float, periods: [Float]) throws -> [Float] {
    var work = [Float](repeating: 0, count: 4*ag.count)
    var out = [Float](repeating: 0, count: 3*periods.count)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_constant_ductility_spectrum_f32(ag, ag.count, dt, zeta, mu, hardening, periods, periods.count, &work, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns `half_sine_pulse_response` `[u,v]`.
public func halfSinePulseResponse(_ sys: Sdof, td: Double, t: Double) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_half_sine_pulse_response(&sysC, td, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns `half_sine_pulse_response` `[u,v]`.
public func halfSinePulseResponse(_ sys: SdofFloat, td: Float, t: Float) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_half_sine_pulse_response_f32(&sysC, td, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns `triangular_pulse_response` `[u,v]`.
public func triangularPulseResponse(_ sys: Sdof, td: Double, t: Double) throws -> [Double] {
    var sysC = rm_dynamics_sdof(omega: sys.omega, zeta: sys.zeta)
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_triangular_pulse_response(&sysC, td, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Returns `triangular_pulse_response` `[u,v]`.
public func triangularPulseResponse(_ sys: SdofFloat, td: Float, t: Float) throws -> [Float] {
    var sysC = rm_dynamics_sdof_f32(omega: sys.omega, zeta: sys.zeta)
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_triangular_pulse_response_f32(&sysC, td, t, &out, &detail)
    try check(code, detail)
    return out
}

/// Return the length of the work buffer.
public func modesWorkLen(_ n: Int) -> Int {
    Int(rm_dynamics_modes_work_len(n))
}

/// Return the length of the work buffer.
public func newmarkMdofWorkLen(_ n: Int) -> Int {
    Int(rm_dynamics_newmark_mdof_work_len(n))
}
