namespace RiceMath.Dynamics;

/// <summary>The functions of the library. Each function has a <c>double</c> form and a <c>float</c> form.</summary>
public static unsafe partial class Dynamics
{
    /// <summary>Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.</summary>
    public static unsafe double[] Newmark(Sdof sys, double gamma, double beta, double dt, ReadOnlySpan<double> p, ReadOnlySpan<double> init)
    {
        Sdof* q_sys = &sys;
        Length("init", init.Length, 2);
        double[] result = Buffer<double>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (double* q_p = Pin(p))
        {
            fixed (double* q_init = Pin(init))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_newmark(q_sys, gamma, beta, dt, q_p, (nuint)p.Length, q_init, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * p.Length);
                }
            }
        }
    }

    /// <summary>Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.</summary>
    public static unsafe float[] Newmark(SdofF32 sys, float gamma, float beta, float dt, ReadOnlySpan<float> p, ReadOnlySpan<float> init)
    {
        SdofF32* q_sys = &sys;
        Length("init", init.Length, 2);
        float[] result = Buffer<float>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (float* q_p = Pin(p))
        {
            fixed (float* q_init = Pin(init))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_newmark_f32(q_sys, gamma, beta, dt, q_p, (nuint)p.Length, q_init, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * p.Length);
                }
            }
        }
    }

    /// <summary>Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.</summary>
    public static unsafe double[] CentralDifference(Sdof sys, double dt, ReadOnlySpan<double> p, ReadOnlySpan<double> init)
    {
        Sdof* q_sys = &sys;
        Length("init", init.Length, 2);
        double[] result = Buffer<double>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (double* q_p = Pin(p))
        {
            fixed (double* q_init = Pin(init))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_central_difference(q_sys, dt, q_p, (nuint)p.Length, q_init, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * p.Length);
                }
            }
        }
    }

    /// <summary>Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.</summary>
    public static unsafe float[] CentralDifference(SdofF32 sys, float dt, ReadOnlySpan<float> p, ReadOnlySpan<float> init)
    {
        SdofF32* q_sys = &sys;
        Length("init", init.Length, 2);
        float[] result = Buffer<float>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (float* q_p = Pin(p))
        {
            fixed (float* q_init = Pin(init))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_central_difference_f32(q_sys, dt, q_p, (nuint)p.Length, q_init, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * p.Length);
                }
            }
        }
    }

    /// <summary>Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.</summary>
    public static unsafe double[] PiecewiseExact(Sdof sys, double dt, ReadOnlySpan<double> p, ReadOnlySpan<double> init)
    {
        Sdof* q_sys = &sys;
        Length("init", init.Length, 2);
        double[] result = Buffer<double>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (double* q_p = Pin(p))
        {
            fixed (double* q_init = Pin(init))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_piecewise_exact(q_sys, dt, q_p, (nuint)p.Length, q_init, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * p.Length);
                }
            }
        }
    }

    /// <summary>Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.</summary>
    public static unsafe float[] PiecewiseExact(SdofF32 sys, float dt, ReadOnlySpan<float> p, ReadOnlySpan<float> init)
    {
        SdofF32* q_sys = &sys;
        Length("init", init.Length, 2);
        float[] result = Buffer<float>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (float* q_p = Pin(p))
        {
            fixed (float* q_init = Pin(init))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_piecewise_exact_f32(q_sys, dt, q_p, (nuint)p.Length, q_init, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * p.Length);
                }
            }
        }
    }

    /// <summary>Peak: p has n samples in time order; out holds one peak displacement.</summary>
    public static unsafe double PiecewisePeak(Sdof sys, double dt, ReadOnlySpan<double> p)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_p = Pin(p))
        {
            fixed (double* q_result = result)
            {
                int code = Native.rm_dynamics_piecewise_peak(q_sys, dt, q_p, (nuint)p.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return result[0];
            }
        }
    }

    /// <summary>Peak: p has n samples in time order; out holds one peak displacement.</summary>
    public static unsafe float PiecewisePeak(SdofF32 sys, float dt, ReadOnlySpan<float> p)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_p = Pin(p))
        {
            fixed (float* q_result = result)
            {
                int code = Native.rm_dynamics_piecewise_peak_f32(q_sys, dt, q_p, (nuint)p.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return result[0];
            }
        }
    }

    /// <summary>Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows.</summary>
    public static unsafe double[] ResponseSpectrum(ReadOnlySpan<double> ag, double dt, double zeta, ReadOnlySpan<double> periods)
    {
        double[] result = Buffer<double>(3L * periods.Length);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_periods = Pin(periods))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_response_spectrum(q_ag, (nuint)ag.Length, dt, zeta, q_periods, (nuint)periods.Length, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * periods.Length);
                }
            }
        }
    }

    /// <summary>Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows.</summary>
    public static unsafe float[] ResponseSpectrum(ReadOnlySpan<float> ag, float dt, float zeta, ReadOnlySpan<float> periods)
    {
        float[] result = Buffer<float>(3L * periods.Length);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_periods = Pin(periods))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_response_spectrum_f32(q_ag, (nuint)ag.Length, dt, zeta, q_periods, (nuint)periods.Length, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 3L * periods.Length);
                }
            }
        }
    }

    /// <summary>Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`.</summary>
    public static unsafe Modes Modes(ReadOnlySpan<double> k, ReadOnlySpan<double> m, int n)
    {
        long nn = Square(n);
        Length("k", k.Length, nn);
        Length("m", m.Length, nn);
        double[] omega2 = Buffer<double>(n);
        double[] phi = Buffer<double>(nn);
        double[] work = Buffer<double>(3 * nn);
        ErrorDetail detail = default;
        fixed (double* q_k = Pin(k))
        {
            fixed (double* q_m = Pin(m))
            {
                fixed (double* q_omega2 = omega2)
                {
                    fixed (double* q_phi = phi)
                    {
                        fixed (double* q_work = work)
                        {
                            int code = Native.rm_dynamics_modes(q_k, q_m, (nuint)n, q_omega2, q_phi, q_work, &detail);
                            if (code != 0)
                            {
                                throw DynamicsException.FromCode(code, in detail);
                            }
                            return new Modes(Fit(omega2, n), Fit(phi, nn));
                        }
                    }
                }
            }
        }
    }

    /// <summary>Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`.</summary>
    public static unsafe ModesF32 Modes(ReadOnlySpan<float> k, ReadOnlySpan<float> m, int n)
    {
        long nn = Square(n);
        Length("k", k.Length, nn);
        Length("m", m.Length, nn);
        float[] omega2 = Buffer<float>(n);
        float[] phi = Buffer<float>(nn);
        float[] work = Buffer<float>(3 * nn);
        ErrorDetail detail = default;
        fixed (float* q_k = Pin(k))
        {
            fixed (float* q_m = Pin(m))
            {
                fixed (float* q_omega2 = omega2)
                {
                    fixed (float* q_phi = phi)
                    {
                        fixed (float* q_work = work)
                        {
                            int code = Native.rm_dynamics_modes_f32(q_k, q_m, (nuint)n, q_omega2, q_phi, q_work, &detail);
                            if (code != 0)
                            {
                                throw DynamicsException.FromCode(code, in detail);
                            }
                            return new ModesF32(Fit(omega2, n), Fit(phi, nn));
                        }
                    }
                }
            }
        }
    }

    /// <summary>Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.</summary>
    public static unsafe double[] Participation(ReadOnlySpan<double> m, int n, ReadOnlySpan<double> phi, ReadOnlySpan<double> iota)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("phi", phi.Length, n);
        Length("iota", iota.Length, n);
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_m = Pin(m))
        {
            fixed (double* q_phi = Pin(phi))
            {
                fixed (double* q_iota = Pin(iota))
                {
                    fixed (double* q_result = result)
                    {
                        int code = Native.rm_dynamics_participation(q_m, (nuint)n, q_phi, q_iota, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2);
                    }
                }
            }
        }
    }

    /// <summary>Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.</summary>
    public static unsafe float[] Participation(ReadOnlySpan<float> m, int n, ReadOnlySpan<float> phi, ReadOnlySpan<float> iota)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("phi", phi.Length, n);
        Length("iota", iota.Length, n);
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_m = Pin(m))
        {
            fixed (float* q_phi = Pin(phi))
            {
                fixed (float* q_iota = Pin(iota))
                {
                    fixed (float* q_result = result)
                    {
                        int code = Native.rm_dynamics_participation_f32(q_m, (nuint)n, q_phi, q_iota, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2);
                    }
                }
            }
        }
    }

    /// <summary>SRSS: r holds n responses in mode order; out holds one combined response.</summary>
    public static unsafe double Srss(ReadOnlySpan<double> r)
    {
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_r = Pin(r))
        {
            fixed (double* q_result = result)
            {
                int code = Native.rm_dynamics_srss(q_r, (nuint)r.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return result[0];
            }
        }
    }

    /// <summary>SRSS: r holds n responses in mode order; out holds one combined response.</summary>
    public static unsafe float Srss(ReadOnlySpan<float> r)
    {
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_r = Pin(r))
        {
            fixed (float* q_result = result)
            {
                int code = Native.rm_dynamics_srss_f32(q_r, (nuint)r.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return result[0];
            }
        }
    }

    /// <summary>CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response.</summary>
    public static unsafe double Cqc(ReadOnlySpan<double> r, ReadOnlySpan<double> omega, double zeta)
    {
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_r = Pin(r))
        {
            fixed (double* q_omega = Pin(omega))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_cqc(q_r, (nuint)r.Length, q_omega, (nuint)omega.Length, zeta, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return result[0];
                }
            }
        }
    }

    /// <summary>CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response.</summary>
    public static unsafe float Cqc(ReadOnlySpan<float> r, ReadOnlySpan<float> omega, float zeta)
    {
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_r = Pin(r))
        {
            fixed (float* q_omega = Pin(omega))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_cqc_f32(q_r, (nuint)r.Length, q_omega, (nuint)omega.Length, zeta, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return result[0];
                }
            }
        }
    }

    /// <summary>Returns the system from angular frequency and damping ratio.</summary>
    public static unsafe Sdof SdofNew(double omega, double zeta)
    {
        Sdof result = default;
        ErrorDetail detail = default;
        int code = Native.rm_dynamics_sdof_new(omega, zeta, &result, &detail);
        if (code != 0)
        {
            throw DynamicsException.FromCode(code, in detail);
        }
        return result;
    }

    /// <summary>Returns the system from angular frequency and damping ratio.</summary>
    public static unsafe SdofF32 SdofNew(float omega, float zeta)
    {
        SdofF32 result = default;
        ErrorDetail detail = default;
        int code = Native.rm_dynamics_sdof_new_f32(omega, zeta, &result, &detail);
        if (code != 0)
        {
            throw DynamicsException.FromCode(code, in detail);
        }
        return result;
    }

    /// <summary>Returns the system from period and damping ratio.</summary>
    public static unsafe Sdof SdofFromPeriod(double period, double zeta)
    {
        Sdof result = default;
        ErrorDetail detail = default;
        int code = Native.rm_dynamics_sdof_from_period(period, zeta, &result, &detail);
        if (code != 0)
        {
            throw DynamicsException.FromCode(code, in detail);
        }
        return result;
    }

    /// <summary>Returns the system from period and damping ratio.</summary>
    public static unsafe SdofF32 SdofFromPeriod(float period, float zeta)
    {
        SdofF32 result = default;
        ErrorDetail detail = default;
        int code = Native.rm_dynamics_sdof_from_period_f32(period, zeta, &result, &detail);
        if (code != 0)
        {
            throw DynamicsException.FromCode(code, in detail);
        }
        return result;
    }

    /// <summary>Returns the system from mass, stiffness and viscous damping.</summary>
    public static unsafe Sdof SdofFromMassStiffness(double m, double k, double c)
    {
        Sdof result = default;
        ErrorDetail detail = default;
        int code = Native.rm_dynamics_sdof_from_mass_stiffness(m, k, c, &result, &detail);
        if (code != 0)
        {
            throw DynamicsException.FromCode(code, in detail);
        }
        return result;
    }

    /// <summary>Returns the system from mass, stiffness and viscous damping.</summary>
    public static unsafe SdofF32 SdofFromMassStiffness(float m, float k, float c)
    {
        SdofF32 result = default;
        ErrorDetail detail = default;
        int code = Native.rm_dynamics_sdof_from_mass_stiffness_f32(m, k, c, &result, &detail);
        if (code != 0)
        {
            throw DynamicsException.FromCode(code, in detail);
        }
        return result;
    }

    /// <summary>Returns harmonic factors [rd, phase, rv, ra, tr].</summary>
    public static unsafe double[] HarmonicResponse(double zeta, double r)
    {
        double[] result = Buffer<double>(5);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_harmonic_response(zeta, r, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 5);
        }
    }

    /// <summary>Returns harmonic factors [rd, phase, rv, ra, tr].</summary>
    public static unsafe float[] HarmonicResponse(float zeta, float r)
    {
        float[] result = Buffer<float>(5);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_harmonic_response_f32(zeta, r, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 5);
        }
    }

    /// <summary>Returns the resonance peak `[r_peak, rd_peak]`.</summary>
    public static unsafe double[] ResonancePeak(double zeta)
    {
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_resonance_peak(zeta, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns the resonance peak `[r_peak, rd_peak]`.</summary>
    public static unsafe float[] ResonancePeak(float zeta)
    {
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_resonance_peak_f32(zeta, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns Rayleigh coefficients [a0, a1].</summary>
    public static unsafe double[] RayleighCoefficients(double omegaI, double omegaJ, double zetaI, double zetaJ)
    {
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_rayleigh_coefficients(omegaI, omegaJ, zetaI, zetaJ, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns Rayleigh coefficients [a0, a1].</summary>
    public static unsafe float[] RayleighCoefficients(float omegaI, float omegaJ, float zetaI, float zetaJ)
    {
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_rayleigh_coefficients_f32(omegaI, omegaJ, zetaI, zetaJ, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns the Rayleigh damping ratio at omega.</summary>
    public static unsafe double RayleighRatio(double a0, double a1, double omega)
    {
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_rayleigh_ratio(a0, a1, omega, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns the Rayleigh damping ratio at omega.</summary>
    public static unsafe float RayleighRatio(float a0, float a1, float omega)
    {
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_rayleigh_ratio_f32(a0, a1, omega, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns damping ratio from free decay peaks separated by cycles.</summary>
    public static unsafe double ZetaFromDecay(double uFirst, double uLast, uint cycles)
    {
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_zeta_from_decay(uFirst, uLast, cycles, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns damping ratio from free decay peaks separated by cycles.</summary>
    public static unsafe float ZetaFromDecay(float uFirst, float uLast, uint cycles)
    {
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_zeta_from_decay_f32(uFirst, uLast, cycles, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns damping ratio from displacement half-power frequencies.</summary>
    public static unsafe double ZetaFromHalfPower(double f1, double f2)
    {
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_zeta_from_half_power(f1, f2, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns damping ratio from displacement half-power frequencies.</summary>
    public static unsafe float ZetaFromHalfPower(float f1, float f2)
    {
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_zeta_from_half_power_f32(f1, f2, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns the equal-damping CQC correlation coefficient.</summary>
    public static unsafe double CqcCorrelation(double beta, double zeta)
    {
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_cqc_correlation(beta, zeta, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns the equal-damping CQC correlation coefficient.</summary>
    public static unsafe float CqcCorrelation(float beta, float zeta)
    {
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_cqc_correlation_f32(beta, zeta, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns the natural period.</summary>
    public static unsafe double SdofPeriod(Sdof sys)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_sdof_period(q_sys, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns the natural period.</summary>
    public static unsafe float SdofPeriod(SdofF32 sys)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_sdof_period_f32(q_sys, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns damped angular frequency, or zero for critical or overdamping.</summary>
    public static unsafe double SdofDampedOmega(Sdof sys)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_sdof_damped_omega(q_sys, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns damped angular frequency, or zero for critical or overdamping.</summary>
    public static unsafe float SdofDampedOmega(SdofF32 sys)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_sdof_damped_omega_f32(q_sys, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return result[0];
        }
    }

    /// <summary>Returns free vibration [u, v, a] at time t.</summary>
    public static unsafe double[] FreeResponse(Sdof sys, double u0, double v0, double t)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(3);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_free_response(q_sys, u0, v0, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 3);
        }
    }

    /// <summary>Returns free vibration [u, v, a] at time t.</summary>
    public static unsafe float[] FreeResponse(SdofF32 sys, float u0, float v0, float t)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(3);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_free_response_f32(q_sys, u0, v0, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 3);
        }
    }

    /// <summary>Returns step response [u, v] per unit static deflection.</summary>
    public static unsafe double[] StepResponse(Sdof sys, double t)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_step_response(q_sys, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns step response [u, v] per unit static deflection.</summary>
    public static unsafe float[] StepResponse(SdofF32 sys, float t)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_step_response_f32(q_sys, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns rectangular pulse response [u, v] per unit static deflection.</summary>
    public static unsafe double[] RectangularPulseResponse(Sdof sys, double td, double t)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_rectangular_pulse_response(q_sys, td, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns rectangular pulse response [u, v] per unit static deflection.</summary>
    public static unsafe float[] RectangularPulseResponse(SdofF32 sys, float td, float t)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_rectangular_pulse_response_f32(q_sys, td, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns ramp step response [u, v] per unit static deflection.</summary>
    public static unsafe double[] RampStepResponse(Sdof sys, double tr, double t)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_ramp_step_response(q_sys, tr, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns ramp step response [u, v] per unit static deflection.</summary>
    public static unsafe float[] RampStepResponse(SdofF32 sys, float tr, float t)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_ramp_step_response_f32(q_sys, tr, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>m,k,c have n n values.</summary>
    public static unsafe double[] RayleighDampingMatrix(double a0, double a1, ReadOnlySpan<double> m, ReadOnlySpan<double> k, int n)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("k", k.Length, nn);
        double[] result = Buffer<double>(nn);
        ErrorDetail detail = default;
        fixed (double* q_m = Pin(m))
        {
            fixed (double* q_k = Pin(k))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_rayleigh_damping_matrix(a0, a1, q_m, q_k, (nuint)n, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, nn);
                }
            }
        }
    }

    /// <summary>m,k,c have n n values.</summary>
    public static unsafe float[] RayleighDampingMatrix(float a0, float a1, ReadOnlySpan<float> m, ReadOnlySpan<float> k, int n)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("k", k.Length, nn);
        float[] result = Buffer<float>(nn);
        ErrorDetail detail = default;
        fixed (float* q_m = Pin(m))
        {
            fixed (float* q_k = Pin(k))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_rayleigh_damping_matrix_f32(a0, a1, q_m, q_k, (nuint)n, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, nn);
                }
            }
        }
    }

    /// <summary>m,phi,work,c have n n values; omega2,zeta have n.</summary>
    public static unsafe double[] ModalDampingMatrix(ReadOnlySpan<double> m, ReadOnlySpan<double> phi, ReadOnlySpan<double> omega2, ReadOnlySpan<double> zeta, int n)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("phi", phi.Length, nn);
        Length("omega2", omega2.Length, n);
        Length("zeta", zeta.Length, n);
        double[] work = Buffer<double>(nn);
        double[] result = Buffer<double>(nn);
        ErrorDetail detail = default;
        fixed (double* q_m = Pin(m))
        {
            fixed (double* q_phi = Pin(phi))
            {
                fixed (double* q_omega2 = Pin(omega2))
                {
                    fixed (double* q_zeta = Pin(zeta))
                    {
                        fixed (double* q_work = work)
                        {
                            fixed (double* q_result = result)
                            {
                                int code = Native.rm_dynamics_modal_damping_matrix(q_m, q_phi, q_omega2, q_zeta, (nuint)n, q_work, q_result, &detail);
                                if (code != 0)
                                {
                                    throw DynamicsException.FromCode(code, in detail);
                                }
                                return Fit(result, nn);
                            }
                        }
                    }
                }
            }
        }
    }

    /// <summary>m,phi,work,c have n n values; omega2,zeta have n.</summary>
    public static unsafe float[] ModalDampingMatrix(ReadOnlySpan<float> m, ReadOnlySpan<float> phi, ReadOnlySpan<float> omega2, ReadOnlySpan<float> zeta, int n)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("phi", phi.Length, nn);
        Length("omega2", omega2.Length, n);
        Length("zeta", zeta.Length, n);
        float[] work = Buffer<float>(nn);
        float[] result = Buffer<float>(nn);
        ErrorDetail detail = default;
        fixed (float* q_m = Pin(m))
        {
            fixed (float* q_phi = Pin(phi))
            {
                fixed (float* q_omega2 = Pin(omega2))
                {
                    fixed (float* q_zeta = Pin(zeta))
                    {
                        fixed (float* q_work = work)
                        {
                            fixed (float* q_result = result)
                            {
                                int code = Native.rm_dynamics_modal_damping_matrix_f32(q_m, q_phi, q_omega2, q_zeta, (nuint)n, q_work, q_result, &detail);
                                if (code != 0)
                                {
                                    throw DynamicsException.FromCode(code, in detail);
                                }
                                return Fit(result, nn);
                            }
                        }
                    }
                }
            }
        }
    }

    /// <summary>c,phi have n n values; omega2,zeta have n.</summary>
    public static unsafe double[] ModalDampingRatios(ReadOnlySpan<double> c, ReadOnlySpan<double> phi, ReadOnlySpan<double> omega2, int n)
    {
        long nn = Square(n);
        Length("c", c.Length, nn);
        Length("phi", phi.Length, nn);
        Length("omega2", omega2.Length, n);
        double[] result = Buffer<double>(n);
        ErrorDetail detail = default;
        fixed (double* q_c = Pin(c))
        {
            fixed (double* q_phi = Pin(phi))
            {
                fixed (double* q_omega2 = Pin(omega2))
                {
                    fixed (double* q_result = result)
                    {
                        int code = Native.rm_dynamics_modal_damping_ratios(q_c, q_phi, q_omega2, (nuint)n, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, n);
                    }
                }
            }
        }
    }

    /// <summary>c,phi have n n values; omega2,zeta have n.</summary>
    public static unsafe float[] ModalDampingRatios(ReadOnlySpan<float> c, ReadOnlySpan<float> phi, ReadOnlySpan<float> omega2, int n)
    {
        long nn = Square(n);
        Length("c", c.Length, nn);
        Length("phi", phi.Length, nn);
        Length("omega2", omega2.Length, n);
        float[] result = Buffer<float>(n);
        ErrorDetail detail = default;
        fixed (float* q_c = Pin(c))
        {
            fixed (float* q_phi = Pin(phi))
            {
                fixed (float* q_omega2 = Pin(omega2))
                {
                    fixed (float* q_result = result)
                    {
                        int code = Native.rm_dynamics_modal_damping_ratios_f32(q_c, q_phi, q_omega2, (nuint)n, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, n);
                    }
                }
            }
        }
    }

    /// <summary>p has samples values; out has samples rows `[u,v,a,plastic displacement]`.</summary>
    public static unsafe double[] NewmarkBilinear(Sdof sys, double yieldForce, double hardening, double dt, ReadOnlySpan<double> p)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(4L * p.Length);
        ErrorDetail detail = default;
        fixed (double* q_p = Pin(p))
        {
            fixed (double* q_result = result)
            {
                int code = Native.rm_dynamics_newmark_bilinear(q_sys, yieldForce, hardening, dt, q_p, (nuint)p.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return Fit(result, 4L * p.Length);
            }
        }
    }

    /// <summary>p has samples values; out has samples rows `[u,v,a,plastic displacement]`.</summary>
    public static unsafe float[] NewmarkBilinear(SdofF32 sys, float yieldForce, float hardening, float dt, ReadOnlySpan<float> p)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(4L * p.Length);
        ErrorDetail detail = default;
        fixed (float* q_p = Pin(p))
        {
            fixed (float* q_result = result)
            {
                int code = Native.rm_dynamics_newmark_bilinear_f32(q_sys, yieldForce, hardening, dt, q_p, (nuint)p.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return Fit(result, 4L * p.Length);
            }
        }
    }

    /// <summary>m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error.</summary>
    public static unsafe double[] NewmarkMdof(ReadOnlySpan<double> m, ReadOnlySpan<double> c, ReadOnlySpan<double> k, int n, double dt, ReadOnlySpan<double> p, ReadOnlySpan<double> u0, ReadOnlySpan<double> v0)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("c", c.Length, nn);
        Length("k", k.Length, nn);
        Length("u0", u0.Length, n);
        Length("v0", v0.Length, n);
        double[] work = Buffer<double>(WorkMdof(n));
        double[] result = Buffer<double>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (double* q_m = Pin(m))
        {
            fixed (double* q_c = Pin(c))
            {
                fixed (double* q_k = Pin(k))
                {
                    fixed (double* q_p = Pin(p))
                    {
                        fixed (double* q_u0 = Pin(u0))
                        {
                            fixed (double* q_v0 = Pin(v0))
                            {
                                fixed (double* q_work = work)
                                {
                                    fixed (double* q_result = result)
                                    {
                                        int code = Native.rm_dynamics_newmark_mdof(q_m, q_c, q_k, (nuint)n, dt, q_p, (nuint)p.Length, q_u0, q_v0, q_work, q_result, &detail);
                                        if (code != 0)
                                        {
                                            throw DynamicsException.FromCode(code, in detail);
                                        }
                                        return Fit(result, 3L * p.Length);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// <summary>m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error.</summary>
    public static unsafe float[] NewmarkMdof(ReadOnlySpan<float> m, ReadOnlySpan<float> c, ReadOnlySpan<float> k, int n, float dt, ReadOnlySpan<float> p, ReadOnlySpan<float> u0, ReadOnlySpan<float> v0)
    {
        long nn = Square(n);
        Length("m", m.Length, nn);
        Length("c", c.Length, nn);
        Length("k", k.Length, nn);
        Length("u0", u0.Length, n);
        Length("v0", v0.Length, n);
        float[] work = Buffer<float>(WorkMdof(n));
        float[] result = Buffer<float>(3L * p.Length);
        ErrorDetail detail = default;
        fixed (float* q_m = Pin(m))
        {
            fixed (float* q_c = Pin(c))
            {
                fixed (float* q_k = Pin(k))
                {
                    fixed (float* q_p = Pin(p))
                    {
                        fixed (float* q_u0 = Pin(u0))
                        {
                            fixed (float* q_v0 = Pin(v0))
                            {
                                fixed (float* q_work = work)
                                {
                                    fixed (float* q_result = result)
                                    {
                                        int code = Native.rm_dynamics_newmark_mdof_f32(q_m, q_c, q_k, (nuint)n, dt, q_p, (nuint)p.Length, q_u0, q_v0, q_work, q_result, &detail);
                                        if (code != 0)
                                        {
                                            throw DynamicsException.FromCode(code, in detail);
                                        }
                                        return Fit(result, 3L * p.Length);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// <summary>ag has samples values; out has samples rows `[kinetic,strain,damping,input]`.</summary>
    public static unsafe double[] EnergyHistory(Sdof sys, double dt, ReadOnlySpan<double> ag)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(4L * ag.Length);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_result = result)
            {
                int code = Native.rm_dynamics_energy_history(q_sys, dt, q_ag, (nuint)ag.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return Fit(result, 4L * ag.Length);
            }
        }
    }

    /// <summary>ag has samples values; out has samples rows `[kinetic,strain,damping,input]`.</summary>
    public static unsafe float[] EnergyHistory(SdofF32 sys, float dt, ReadOnlySpan<float> ag)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(4L * ag.Length);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_result = result)
            {
                int code = Native.rm_dynamics_energy_history_f32(q_sys, dt, q_ag, (nuint)ag.Length, q_result, &detail);
                if (code != 0)
                {
                    throw DynamicsException.FromCode(code, in detail);
                }
                return Fit(result, 4L * ag.Length);
            }
        }
    }

    /// <summary>ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error.</summary>
    public static unsafe double[] InputEnergySpectrum(ReadOnlySpan<double> ag, double dt, double zeta, ReadOnlySpan<double> periods)
    {
        double[] result = Buffer<double>(2L * periods.Length);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_periods = Pin(periods))
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_input_energy_spectrum(q_ag, (nuint)ag.Length, dt, zeta, q_periods, (nuint)periods.Length, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 2L * periods.Length);
                }
            }
        }
    }

    /// <summary>ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error.</summary>
    public static unsafe float[] InputEnergySpectrum(ReadOnlySpan<float> ag, float dt, float zeta, ReadOnlySpan<float> periods)
    {
        float[] result = Buffer<float>(2L * periods.Length);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_periods = Pin(periods))
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_input_energy_spectrum_f32(q_ag, (nuint)ag.Length, dt, zeta, q_periods, (nuint)periods.Length, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return Fit(result, 2L * periods.Length);
                }
            }
        }
    }

    /// <summary>omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.</summary>
    public static unsafe double[] ModalTimeHistory(ReadOnlySpan<double> omega2, ReadOnlySpan<double> phi, int n, ReadOnlySpan<double> gamma, double zeta, ReadOnlySpan<double> ag, double dt, int dof)
    {
        long nn = Square(n);
        Length("omega2", omega2.Length, n);
        Length("phi", phi.Length, nn);
        Length("gamma", gamma.Length, n);
        Square(dof);
        double[] work = Buffer<double>(3L * ag.Length);
        double[] result = Buffer<double>(ag.Length);
        ErrorDetail detail = default;
        fixed (double* q_omega2 = Pin(omega2))
        {
            fixed (double* q_phi = Pin(phi))
            {
                fixed (double* q_gamma = Pin(gamma))
                {
                    fixed (double* q_ag = Pin(ag))
                    {
                        fixed (double* q_work = work)
                        {
                            fixed (double* q_result = result)
                            {
                                int code = Native.rm_dynamics_modal_time_history(q_omega2, q_phi, (nuint)n, q_gamma, zeta, q_ag, (nuint)ag.Length, dt, (nuint)dof, q_work, q_result, &detail);
                                if (code != 0)
                                {
                                    throw DynamicsException.FromCode(code, in detail);
                                }
                                return Fit(result, ag.Length);
                            }
                        }
                    }
                }
            }
        }
    }

    /// <summary>omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.</summary>
    public static unsafe float[] ModalTimeHistory(ReadOnlySpan<float> omega2, ReadOnlySpan<float> phi, int n, ReadOnlySpan<float> gamma, float zeta, ReadOnlySpan<float> ag, float dt, int dof)
    {
        long nn = Square(n);
        Length("omega2", omega2.Length, n);
        Length("phi", phi.Length, nn);
        Length("gamma", gamma.Length, n);
        Square(dof);
        float[] work = Buffer<float>(3L * ag.Length);
        float[] result = Buffer<float>(ag.Length);
        ErrorDetail detail = default;
        fixed (float* q_omega2 = Pin(omega2))
        {
            fixed (float* q_phi = Pin(phi))
            {
                fixed (float* q_gamma = Pin(gamma))
                {
                    fixed (float* q_ag = Pin(ag))
                    {
                        fixed (float* q_work = work)
                        {
                            fixed (float* q_result = result)
                            {
                                int code = Native.rm_dynamics_modal_time_history_f32(q_omega2, q_phi, (nuint)n, q_gamma, zeta, q_ag, (nuint)ag.Length, dt, (nuint)dof, q_work, q_result, &detail);
                                if (code != 0)
                                {
                                    throw DynamicsException.FromCode(code, in detail);
                                }
                                return Fit(result, ag.Length);
                            }
                        }
                    }
                }
            }
        }
    }

    /// <summary>omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs.</summary>
    public static unsafe double[] ModalForceFrf(ReadOnlySpan<double> omega2, ReadOnlySpan<double> phi, int n, double zeta, ReadOnlySpan<double> force, double w)
    {
        long nn = Square(n);
        Length("omega2", omega2.Length, n);
        Length("phi", phi.Length, nn);
        Length("force", force.Length, n);
        double[] result = Buffer<double>(2L * n);
        ErrorDetail detail = default;
        fixed (double* q_omega2 = Pin(omega2))
        {
            fixed (double* q_phi = Pin(phi))
            {
                fixed (double* q_force = Pin(force))
                {
                    fixed (double* q_result = result)
                    {
                        int code = Native.rm_dynamics_modal_force_frf(q_omega2, q_phi, (nuint)n, zeta, q_force, w, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2L * n);
                    }
                }
            }
        }
    }

    /// <summary>omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs.</summary>
    public static unsafe float[] ModalForceFrf(ReadOnlySpan<float> omega2, ReadOnlySpan<float> phi, int n, float zeta, ReadOnlySpan<float> force, float w)
    {
        long nn = Square(n);
        Length("omega2", omega2.Length, n);
        Length("phi", phi.Length, nn);
        Length("force", force.Length, n);
        float[] result = Buffer<float>(2L * n);
        ErrorDetail detail = default;
        fixed (float* q_omega2 = Pin(omega2))
        {
            fixed (float* q_phi = Pin(phi))
            {
                fixed (float* q_force = Pin(force))
                {
                    fixed (float* q_result = result)
                    {
                        int code = Native.rm_dynamics_modal_force_frf_f32(q_omega2, q_phi, (nuint)n, zeta, q_force, w, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2L * n);
                    }
                }
            }
        }
    }

    /// <summary>omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs.</summary>
    public static unsafe double[] ModalGroundFrf(ReadOnlySpan<double> omega2, ReadOnlySpan<double> phi, int n, ReadOnlySpan<double> gamma, double zeta, double w)
    {
        long nn = Square(n);
        Length("omega2", omega2.Length, n);
        Length("phi", phi.Length, nn);
        Length("gamma", gamma.Length, n);
        double[] result = Buffer<double>(2L * n);
        ErrorDetail detail = default;
        fixed (double* q_omega2 = Pin(omega2))
        {
            fixed (double* q_phi = Pin(phi))
            {
                fixed (double* q_gamma = Pin(gamma))
                {
                    fixed (double* q_result = result)
                    {
                        int code = Native.rm_dynamics_modal_ground_frf(q_omega2, q_phi, (nuint)n, q_gamma, zeta, w, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2L * n);
                    }
                }
            }
        }
    }

    /// <summary>omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs.</summary>
    public static unsafe float[] ModalGroundFrf(ReadOnlySpan<float> omega2, ReadOnlySpan<float> phi, int n, ReadOnlySpan<float> gamma, float zeta, float w)
    {
        long nn = Square(n);
        Length("omega2", omega2.Length, n);
        Length("phi", phi.Length, nn);
        Length("gamma", gamma.Length, n);
        float[] result = Buffer<float>(2L * n);
        ErrorDetail detail = default;
        fixed (float* q_omega2 = Pin(omega2))
        {
            fixed (float* q_phi = Pin(phi))
            {
                fixed (float* q_gamma = Pin(gamma))
                {
                    fixed (float* q_result = result)
                    {
                        int code = Native.rm_dynamics_modal_ground_frf_f32(q_omega2, q_phi, (nuint)n, q_gamma, zeta, w, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2L * n);
                    }
                }
            }
        }
    }

    /// <summary>ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.</summary>
    public static unsafe double[] ResponseSpectrumTotal(ReadOnlySpan<double> ag, double dt, double zeta, ReadOnlySpan<double> periods)
    {
        double[] work = Buffer<double>(3L * ag.Length);
        double[] result = Buffer<double>(2L * periods.Length);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_periods = Pin(periods))
            {
                fixed (double* q_work = work)
                {
                    fixed (double* q_result = result)
                    {
                        int code = Native.rm_dynamics_response_spectrum_total(q_ag, (nuint)ag.Length, dt, zeta, q_periods, (nuint)periods.Length, q_work, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2L * periods.Length);
                    }
                }
            }
        }
    }

    /// <summary>ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.</summary>
    public static unsafe float[] ResponseSpectrumTotal(ReadOnlySpan<float> ag, float dt, float zeta, ReadOnlySpan<float> periods)
    {
        float[] work = Buffer<float>(3L * ag.Length);
        float[] result = Buffer<float>(2L * periods.Length);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_periods = Pin(periods))
            {
                fixed (float* q_work = work)
                {
                    fixed (float* q_result = result)
                    {
                        int code = Native.rm_dynamics_response_spectrum_total_f32(q_ag, (nuint)ag.Length, dt, zeta, q_periods, (nuint)periods.Length, q_work, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 2L * periods.Length);
                    }
                }
            }
        }
    }

    /// <summary>ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.</summary>
    public static unsafe double DuctilityDemand(Sdof sys, double yieldForce, double hardening, double dt, ReadOnlySpan<double> ag)
    {
        Sdof* q_sys = &sys;
        double[] work = Buffer<double>(4L * ag.Length);
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_work = work)
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_ductility_demand(q_sys, yieldForce, hardening, dt, q_ag, (nuint)ag.Length, q_work, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return result[0];
                }
            }
        }
    }

    /// <summary>ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.</summary>
    public static unsafe float DuctilityDemand(SdofF32 sys, float yieldForce, float hardening, float dt, ReadOnlySpan<float> ag)
    {
        SdofF32* q_sys = &sys;
        float[] work = Buffer<float>(4L * ag.Length);
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_work = work)
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_ductility_demand_f32(q_sys, yieldForce, hardening, dt, q_ag, (nuint)ag.Length, q_work, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return result[0];
                }
            }
        }
    }

    /// <summary>ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.</summary>
    public static unsafe double YieldStrengthForDuctility(Sdof sys, double mu, double hardening, double dt, ReadOnlySpan<double> ag)
    {
        Sdof* q_sys = &sys;
        double[] work = Buffer<double>(4L * ag.Length);
        double[] result = Buffer<double>(1);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_work = work)
            {
                fixed (double* q_result = result)
                {
                    int code = Native.rm_dynamics_yield_strength_for_ductility(q_sys, mu, hardening, dt, q_ag, (nuint)ag.Length, q_work, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return result[0];
                }
            }
        }
    }

    /// <summary>ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.</summary>
    public static unsafe float YieldStrengthForDuctility(SdofF32 sys, float mu, float hardening, float dt, ReadOnlySpan<float> ag)
    {
        SdofF32* q_sys = &sys;
        float[] work = Buffer<float>(4L * ag.Length);
        float[] result = Buffer<float>(1);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_work = work)
            {
                fixed (float* q_result = result)
                {
                    int code = Native.rm_dynamics_yield_strength_for_ductility_f32(q_sys, mu, hardening, dt, q_ag, (nuint)ag.Length, q_work, q_result, &detail);
                    if (code != 0)
                    {
                        throw DynamicsException.FromCode(code, in detail);
                    }
                    return result[0];
                }
            }
        }
    }

    /// <summary>ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.</summary>
    public static unsafe double[] ConstantDuctilitySpectrum(ReadOnlySpan<double> ag, double dt, double zeta, double mu, double hardening, ReadOnlySpan<double> periods)
    {
        double[] work = Buffer<double>(4L * ag.Length);
        double[] result = Buffer<double>(3L * periods.Length);
        ErrorDetail detail = default;
        fixed (double* q_ag = Pin(ag))
        {
            fixed (double* q_periods = Pin(periods))
            {
                fixed (double* q_work = work)
                {
                    fixed (double* q_result = result)
                    {
                        int code = Native.rm_dynamics_constant_ductility_spectrum(q_ag, (nuint)ag.Length, dt, zeta, mu, hardening, q_periods, (nuint)periods.Length, q_work, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 3L * periods.Length);
                    }
                }
            }
        }
    }

    /// <summary>ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.</summary>
    public static unsafe float[] ConstantDuctilitySpectrum(ReadOnlySpan<float> ag, float dt, float zeta, float mu, float hardening, ReadOnlySpan<float> periods)
    {
        float[] work = Buffer<float>(4L * ag.Length);
        float[] result = Buffer<float>(3L * periods.Length);
        ErrorDetail detail = default;
        fixed (float* q_ag = Pin(ag))
        {
            fixed (float* q_periods = Pin(periods))
            {
                fixed (float* q_work = work)
                {
                    fixed (float* q_result = result)
                    {
                        int code = Native.rm_dynamics_constant_ductility_spectrum_f32(q_ag, (nuint)ag.Length, dt, zeta, mu, hardening, q_periods, (nuint)periods.Length, q_work, q_result, &detail);
                        if (code != 0)
                        {
                            throw DynamicsException.FromCode(code, in detail);
                        }
                        return Fit(result, 3L * periods.Length);
                    }
                }
            }
        }
    }

    /// <summary>Returns `half_sine_pulse_response` `[u,v]`.</summary>
    public static unsafe double[] HalfSinePulseResponse(Sdof sys, double td, double t)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_half_sine_pulse_response(q_sys, td, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns `half_sine_pulse_response` `[u,v]`.</summary>
    public static unsafe float[] HalfSinePulseResponse(SdofF32 sys, float td, float t)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_half_sine_pulse_response_f32(q_sys, td, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns `triangular_pulse_response` `[u,v]`.</summary>
    public static unsafe double[] TriangularPulseResponse(Sdof sys, double td, double t)
    {
        Sdof* q_sys = &sys;
        double[] result = Buffer<double>(2);
        ErrorDetail detail = default;
        fixed (double* q_result = result)
        {
            int code = Native.rm_dynamics_triangular_pulse_response(q_sys, td, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }

    /// <summary>Returns `triangular_pulse_response` `[u,v]`.</summary>
    public static unsafe float[] TriangularPulseResponse(SdofF32 sys, float td, float t)
    {
        SdofF32* q_sys = &sys;
        float[] result = Buffer<float>(2);
        ErrorDetail detail = default;
        fixed (float* q_result = result)
        {
            int code = Native.rm_dynamics_triangular_pulse_response_f32(q_sys, td, t, q_result, &detail);
            if (code != 0)
            {
                throw DynamicsException.FromCode(code, in detail);
            }
            return Fit(result, 2);
        }
    }
}
