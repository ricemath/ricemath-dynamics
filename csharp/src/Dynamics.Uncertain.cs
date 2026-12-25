namespace RiceMath.Dynamics;

/// <summary>Methods that accept numbers with an uncertainty, under the same names as the plain methods.</summary>
public static partial class Dynamics
{
    /// <summary>Uncertain form of <c>RayleighCoefficients</c> [a0, a1]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RayleighCoefficients(Measured omegaI, Measured omegaJ, Measured zetaI, Measured zetaJ) =>
        Measure("rayleigh_coefficients", 2, -1, new[] { "omega_i", "omega_j", "zeta_i", "zeta_j" }, omegaI, omegaJ, zetaI, zetaJ);
    /// <summary>Lower-level form of <see cref="RayleighCoefficients(Measured, Measured, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RayleighCoefficientsPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("rayleigh_coefficients", 2, -1, new[] { "omega_i", "omega_j", "zeta_i", "zeta_j" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>RayleighRatio</c>: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain RayleighRatio(Measured a0, Measured a1, Measured omega) =>
        Single(Measure("rayleigh_ratio", 1, -1, new[] { "a0", "a1", "omega" }, a0, a1, omega));
    /// <summary>Lower-level form of <see cref="RayleighRatio(Measured, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RayleighRatioPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("rayleigh_ratio", 1, -1, new[] { "a0", "a1", "omega" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>ZetaFromDecay</c>: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain ZetaFromDecay(Measured uFirst, Measured uLast, uint cycles) =>
        Single(Measure("zeta_from_decay", 1, (int)cycles, new[] { "u_first", "u_last" }, uFirst, uLast));
    /// <summary>Lower-level form of <see cref="ZetaFromDecay(Measured, Measured, uint)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <param name="cycles">The number of cycles.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] ZetaFromDecayPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, uint cycles) =>
        Propagate("zeta_from_decay", 1, (int)cycles, new[] { "u_first", "u_last" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>ZetaFromHalfPower</c>: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain ZetaFromHalfPower(Measured f1, Measured f2) =>
        Single(Measure("zeta_from_half_power", 1, -1, new[] { "f1", "f2" }, f1, f2));
    /// <summary>Lower-level form of <see cref="ZetaFromHalfPower(Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] ZetaFromHalfPowerPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("zeta_from_half_power", 1, -1, new[] { "f1", "f2" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>CqcCorrelation</c>: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain CqcCorrelation(Measured beta, Measured zeta) =>
        Single(Measure("cqc_correlation", 1, -1, new[] { "beta", "zeta" }, beta, zeta));
    /// <summary>Lower-level form of <see cref="CqcCorrelation(Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] CqcCorrelationPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("cqc_correlation", 1, -1, new[] { "beta", "zeta" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>HarmonicResponse</c> [rd, phase, rv, ra, tr]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] HarmonicResponse(Measured zeta, Measured r) =>
        Measure("harmonic_response", 5, -1, new[] { "zeta", "r" }, zeta, r);
    /// <summary>Lower-level form of <see cref="HarmonicResponse(Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] HarmonicResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("harmonic_response", 5, -1, new[] { "zeta", "r" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>ResonancePeak</c> [ratio, amplification]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] ResonancePeak(Measured zeta) =>
        Measure("resonance_peak", 2, -1, new[] { "zeta" }, zeta);
    /// <summary>Lower-level form of <see cref="ResonancePeak(Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] ResonancePeakPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("resonance_peak", 2, -1, new[] { "zeta" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>FreeResponse</c> [u, v, a]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] FreeResponse(MeasuredSdof sys, Measured u0, Measured v0, Measured t) =>
        Measure("free_response", 3, -1, new[] { "omega", "zeta", "u0", "v0", "t" }, sys.Omega, sys.Zeta, u0, v0, t);
    /// <summary>Lower-level form of <see cref="FreeResponse(MeasuredSdof, Measured, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] FreeResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("free_response", 3, -1, new[] { "omega", "zeta", "u0", "v0", "t" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>StepResponse</c> [u, v]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] StepResponse(MeasuredSdof sys, Measured t) =>
        Measure("step_response", 2, -1, new[] { "omega", "zeta", "t" }, sys.Omega, sys.Zeta, t);
    /// <summary>Lower-level form of <see cref="StepResponse(MeasuredSdof, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] StepResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("step_response", 2, -1, new[] { "omega", "zeta", "t" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>RectangularPulseResponse</c> [u, v]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RectangularPulseResponse(MeasuredSdof sys, Measured td, Measured t) =>
        Measure("rectangular_pulse_response", 2, -1, new[] { "omega", "zeta", "td", "t" }, sys.Omega, sys.Zeta, td, t);
    /// <summary>Lower-level form of <see cref="RectangularPulseResponse(MeasuredSdof, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RectangularPulseResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("rectangular_pulse_response", 2, -1, new[] { "omega", "zeta", "td", "t" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>RampStepResponse</c> [u, v]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RampStepResponse(MeasuredSdof sys, Measured tr, Measured t) =>
        Measure("ramp_step_response", 2, -1, new[] { "omega", "zeta", "tr", "t" }, sys.Omega, sys.Zeta, tr, t);
    /// <summary>Lower-level form of <see cref="RampStepResponse(MeasuredSdof, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] RampStepResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("ramp_step_response", 2, -1, new[] { "omega", "zeta", "tr", "t" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>HalfSinePulseResponse</c> [u, v]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] HalfSinePulseResponse(MeasuredSdof sys, Measured td, Measured t) =>
        Measure("half_sine_pulse_response", 2, -1, new[] { "omega", "zeta", "td", "t" }, sys.Omega, sys.Zeta, td, t);
    /// <summary>Lower-level form of <see cref="HalfSinePulseResponse(MeasuredSdof, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] HalfSinePulseResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("half_sine_pulse_response", 2, -1, new[] { "omega", "zeta", "td", "t" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>TriangularPulseResponse</c> [u, v]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] TriangularPulseResponse(MeasuredSdof sys, Measured td, Measured t) =>
        Measure("triangular_pulse_response", 2, -1, new[] { "omega", "zeta", "td", "t" }, sys.Omega, sys.Zeta, td, t);
    /// <summary>Lower-level form of <see cref="TriangularPulseResponse(MeasuredSdof, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] TriangularPulseResponsePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("triangular_pulse_response", 2, -1, new[] { "omega", "zeta", "td", "t" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>SdofNew</c> [omega, zeta]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofNew(Measured omega, Measured zeta) =>
        Measure("sdof_new", 2, -1, new[] { "omega", "zeta" }, omega, zeta);
    /// <summary>Lower-level form of <see cref="SdofNew(Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofNewPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("sdof_new", 2, -1, new[] { "omega", "zeta" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>SdofFromPeriod</c> [omega, zeta]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofFromPeriod(Measured period, Measured zeta) =>
        Measure("sdof_from_period", 2, -1, new[] { "period", "zeta" }, period, zeta);
    /// <summary>Lower-level form of <see cref="SdofFromPeriod(Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofFromPeriodPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("sdof_from_period", 2, -1, new[] { "period", "zeta" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>SdofFromMassStiffness</c> [omega, zeta]: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofFromMassStiffness(Measured m, Measured k, Measured c) =>
        Measure("sdof_from_mass_stiffness", 2, -1, new[] { "m", "k", "c" }, m, k, c);
    /// <summary>Lower-level form of <see cref="SdofFromMassStiffness(Measured, Measured, Measured)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofFromMassStiffnessPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("sdof_from_mass_stiffness", 2, -1, new[] { "m", "k", "c" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>SdofPeriod</c>: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain SdofPeriod(MeasuredSdof sys) =>
        Single(Measure("sdof_period", 1, -1, new[] { "omega", "zeta" }, sys.Omega, sys.Zeta));
    /// <summary>Lower-level form of <see cref="SdofPeriod(MeasuredSdof)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofPeriodPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("sdof_period", 1, -1, new[] { "omega", "zeta" }, value, stdDev, corr);
    /// <summary>Uncertain form of <c>SdofDampedOmega</c>: the same name, one <see cref="Measured"/> for each input, in the order of the plain method.</summary>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain SdofDampedOmega(MeasuredSdof sys) =>
        Single(Measure("sdof_damped_omega", 1, -1, new[] { "omega", "zeta" }, sys.Omega, sys.Zeta));
    /// <summary>Lower-level form of <see cref="SdofDampedOmega(MeasuredSdof)"/>: values, standard deviations and a correlation matrix (row-major, n by n; empty for independent inputs).</summary>
    /// <param name="value">The nominal values, in the order of the inputs.</param>
    /// <param name="stdDev">The standard deviations.</param>
    /// <param name="corr">The correlation matrix, or an empty span.</param>
    /// <returns>The outputs, in the order of the plain result.</returns>
    public static Uncertain[] SdofDampedOmegaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr) =>
        Propagate("sdof_damped_omega", 1, -1, new[] { "omega", "zeta" }, value, stdDev, corr);
}
