// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathDynamics

public struct RayleighCoefficientsUncertain: Sendable, Equatable {
    public let a0: MeasuredOut
    public let a1: MeasuredOut
    public init(a0: MeasuredOut, a1: MeasuredOut) {
        self.a0 = a0
        self.a1 = a1
    }
}

/// Uncertain rayleigh_coefficients.
public func rayleighCoefficientsUncertain(_ omegaI: Measured, omegaJ: Measured, zetaI: Measured, zetaJ: Measured) throws -> RayleighCoefficientsUncertain {
    var out = rm_dynamics_rayleigh_coefficients_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_coefficients_u(omegaI.c, omegaJ.c, zetaI.c, zetaJ.c, &out, &detail)
    try check(code, detail)
    return RayleighCoefficientsUncertain(a0: MeasuredOut(out.a0), a1: MeasuredOut(out.a1))
}

/// Uncertain rayleigh_ratio.
public func rayleighRatioUncertain(_ a0: Measured, a1: Measured, omega: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rayleigh_ratio_u(a0.c, a1.c, omega.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Uncertain zeta_from_decay.
public func zetaFromDecayUncertain(_ uFirst: Measured, uLast: Measured, cycles: UInt32) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_zeta_from_decay_u(uFirst.c, uLast.c, cycles, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Uncertain zeta_from_half_power.
public func zetaFromHalfPowerUncertain(_ f1: Measured, f2: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_zeta_from_half_power_u(f1.c, f2.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Uncertain cqc_correlation.
public func cqcCorrelationUncertain(_ beta: Measured, zeta: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_cqc_correlation_u(beta.c, zeta.c, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

public struct HarmonicResponseUncertain: Sendable, Equatable {
    public let rd: MeasuredOut
    public let phase: MeasuredOut
    public let rv: MeasuredOut
    public let ra: MeasuredOut
    public let tr: MeasuredOut
    public init(rd: MeasuredOut, phase: MeasuredOut, rv: MeasuredOut, ra: MeasuredOut, tr: MeasuredOut) {
        self.rd = rd
        self.phase = phase
        self.rv = rv
        self.ra = ra
        self.tr = tr
    }
}

/// Uncertain harmonic_response.
public func harmonicResponseUncertain(_ zeta: Measured, r: Measured) throws -> HarmonicResponseUncertain {
    var out = rm_dynamics_harmonic_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_harmonic_response_u(zeta.c, r.c, &out, &detail)
    try check(code, detail)
    return HarmonicResponseUncertain(rd: MeasuredOut(out.rd), phase: MeasuredOut(out.phase), rv: MeasuredOut(out.rv), ra: MeasuredOut(out.ra), tr: MeasuredOut(out.tr))
}

public struct ResonancePeakUncertain: Sendable, Equatable {
    public let ratio: MeasuredOut
    public let amplification: MeasuredOut
    public init(ratio: MeasuredOut, amplification: MeasuredOut) {
        self.ratio = ratio
        self.amplification = amplification
    }
}

/// Uncertain resonance_peak.
public func resonancePeakUncertain(_ zeta: Measured) throws -> ResonancePeakUncertain {
    var out = rm_dynamics_resonance_peak_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_resonance_peak_u(zeta.c, &out, &detail)
    try check(code, detail)
    return ResonancePeakUncertain(ratio: MeasuredOut(out.ratio), amplification: MeasuredOut(out.amplification))
}

public struct FreeResponseUncertain: Sendable, Equatable {
    public let u: MeasuredOut
    public let v: MeasuredOut
    public let a: MeasuredOut
    public init(u: MeasuredOut, v: MeasuredOut, a: MeasuredOut) {
        self.u = u
        self.v = v
        self.a = a
    }
}

/// Uncertain free_response.
public func freeResponseUncertain(_ sys: UncertainSdof, u0: Measured, v0: Measured, t: Measured) throws -> FreeResponseUncertain {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_dynamics_free_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_free_response_u(&sysC, u0.c, v0.c, t.c, &out, &detail)
    try check(code, detail)
    return FreeResponseUncertain(u: MeasuredOut(out.u), v: MeasuredOut(out.v), a: MeasuredOut(out.a))
}

public struct StepResponseUncertain: Sendable, Equatable {
    public let u: MeasuredOut
    public let v: MeasuredOut
    public init(u: MeasuredOut, v: MeasuredOut) {
        self.u = u
        self.v = v
    }
}

/// Uncertain step_response.
public func stepResponseUncertain(_ sys: UncertainSdof, t: Measured) throws -> StepResponseUncertain {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_dynamics_step_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_step_response_u(&sysC, t.c, &out, &detail)
    try check(code, detail)
    return StepResponseUncertain(u: MeasuredOut(out.u), v: MeasuredOut(out.v))
}

public struct RectangularPulseResponseUncertain: Sendable, Equatable {
    public let u: MeasuredOut
    public let v: MeasuredOut
    public init(u: MeasuredOut, v: MeasuredOut) {
        self.u = u
        self.v = v
    }
}

/// Uncertain rectangular_pulse_response.
public func rectangularPulseResponseUncertain(_ sys: UncertainSdof, td: Measured, t: Measured) throws -> RectangularPulseResponseUncertain {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_dynamics_rectangular_pulse_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_rectangular_pulse_response_u(&sysC, td.c, t.c, &out, &detail)
    try check(code, detail)
    return RectangularPulseResponseUncertain(u: MeasuredOut(out.u), v: MeasuredOut(out.v))
}

public struct RampStepResponseUncertain: Sendable, Equatable {
    public let u: MeasuredOut
    public let v: MeasuredOut
    public init(u: MeasuredOut, v: MeasuredOut) {
        self.u = u
        self.v = v
    }
}

/// Uncertain ramp_step_response.
public func rampStepResponseUncertain(_ sys: UncertainSdof, tr: Measured, t: Measured) throws -> RampStepResponseUncertain {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_dynamics_ramp_step_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_ramp_step_response_u(&sysC, tr.c, t.c, &out, &detail)
    try check(code, detail)
    return RampStepResponseUncertain(u: MeasuredOut(out.u), v: MeasuredOut(out.v))
}

public struct HalfSinePulseResponseUncertain: Sendable, Equatable {
    public let u: MeasuredOut
    public let v: MeasuredOut
    public init(u: MeasuredOut, v: MeasuredOut) {
        self.u = u
        self.v = v
    }
}

/// Uncertain half_sine_pulse_response.
public func halfSinePulseResponseUncertain(_ sys: UncertainSdof, td: Measured, t: Measured) throws -> HalfSinePulseResponseUncertain {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_dynamics_half_sine_pulse_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_half_sine_pulse_response_u(&sysC, td.c, t.c, &out, &detail)
    try check(code, detail)
    return HalfSinePulseResponseUncertain(u: MeasuredOut(out.u), v: MeasuredOut(out.v))
}

public struct TriangularPulseResponseUncertain: Sendable, Equatable {
    public let u: MeasuredOut
    public let v: MeasuredOut
    public init(u: MeasuredOut, v: MeasuredOut) {
        self.u = u
        self.v = v
    }
}

/// Uncertain triangular_pulse_response.
public func triangularPulseResponseUncertain(_ sys: UncertainSdof, td: Measured, t: Measured) throws -> TriangularPulseResponseUncertain {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_dynamics_triangular_pulse_response_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_triangular_pulse_response_u(&sysC, td.c, t.c, &out, &detail)
    try check(code, detail)
    return TriangularPulseResponseUncertain(u: MeasuredOut(out.u), v: MeasuredOut(out.v))
}

public struct SdofUncertain: Sendable, Equatable {
    public let omega: MeasuredOut
    public let zeta: MeasuredOut
    public init(omega: MeasuredOut, zeta: MeasuredOut) {
        self.omega = omega
        self.zeta = zeta
    }
}

/// Uncertain Sdof::new.
public func sdofNewUncertain(_ omega: Measured, zeta: Measured) throws -> SdofUncertain {
    var out = rm_dynamics_sdof_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_new_u(omega.c, zeta.c, &out, &detail)
    try check(code, detail)
    return SdofUncertain(omega: MeasuredOut(out.omega), zeta: MeasuredOut(out.zeta))
}

/// Uncertain Sdof::from_period.
public func sdofFromPeriodUncertain(_ period: Measured, zeta: Measured) throws -> SdofUncertain {
    var out = rm_dynamics_sdof_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_from_period_u(period.c, zeta.c, &out, &detail)
    try check(code, detail)
    return SdofUncertain(omega: MeasuredOut(out.omega), zeta: MeasuredOut(out.zeta))
}

/// Uncertain Sdof::from_mass_stiffness.
public func sdofFromMassStiffnessUncertain(_ m: Measured, k: Measured, c: Measured) throws -> SdofUncertain {
    var out = rm_dynamics_sdof_u_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_from_mass_stiffness_u(m.c, k.c, c.c, &out, &detail)
    try check(code, detail)
    return SdofUncertain(omega: MeasuredOut(out.omega), zeta: MeasuredOut(out.zeta))
}

/// Uncertain Sdof::period.
public func sdofPeriodUncertain(_ sys: UncertainSdof) throws -> MeasuredOut {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_measured_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_period_u(&sysC, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}

/// Uncertain Sdof::damped_omega.
public func sdofDampedOmegaUncertain(_ sys: UncertainSdof) throws -> MeasuredOut {
    var sysC = rm_dynamics_sdof_u(omega: sys.omega.c, zeta: sys.zeta.c)
    var out = rm_measured_out()
    var detail = rm_dynamics_error_detail()
    let code = rm_dynamics_sdof_damped_omega_u(&sysC, &out, &detail)
    try check(code, detail)
    return MeasuredOut(out)
}
