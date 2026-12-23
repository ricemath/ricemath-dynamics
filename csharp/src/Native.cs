namespace RiceMath.Dynamics;

using System.Runtime.InteropServices;

/// <summary>The C functions of the library, as the C header declares them.</summary>
internal static partial class Native
{
    internal const string Lib = "ricemath_dynamics_capi";

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_newmark(Sdof* sys, double gamma, double beta, double dt, double* p, nuint n, double* init, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_newmark_f32(SdofF32* sys, float gamma, float beta, float dt, float* p, nuint n, float* init, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_central_difference(Sdof* sys, double dt, double* p, nuint n, double* init, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_central_difference_f32(SdofF32* sys, float dt, float* p, nuint n, float* init, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_piecewise_exact(Sdof* sys, double dt, double* p, nuint n, double* init, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_piecewise_exact_f32(SdofF32* sys, float dt, float* p, nuint n, float* init, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_piecewise_peak(Sdof* sys, double dt, double* p, nuint n, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_piecewise_peak_f32(SdofF32* sys, float dt, float* p, nuint n, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_response_spectrum(double* ag, nuint ag_len, double dt, double zeta, double* periods, nuint periods_len, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_response_spectrum_f32(float* ag, nuint ag_len, float dt, float zeta, float* periods, nuint periods_len, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modes(double* k, double* m, nuint n, double* omega2, double* phi, double* work, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modes_f32(float* k, float* m, nuint n, float* omega2, float* phi, float* work, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_participation(double* m, nuint n, double* phi, double* iota, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_participation_f32(float* m, nuint n, float* phi, float* iota, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_srss(double* r, nuint n, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_srss_f32(float* r, nuint n, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_cqc(double* r, nuint r_len, double* omega, nuint omega_len, double zeta, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_cqc_f32(float* r, nuint r_len, float* omega, nuint omega_len, float zeta, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_new(double omega, double zeta, Sdof* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_new_f32(float omega, float zeta, SdofF32* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_from_period(double period, double zeta, Sdof* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_from_period_f32(float period, float zeta, SdofF32* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_from_mass_stiffness(double m, double k, double c, Sdof* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_from_mass_stiffness_f32(float m, float k, float c, SdofF32* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_harmonic_response(double zeta, double r, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_harmonic_response_f32(float zeta, float r, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_resonance_peak(double zeta, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_resonance_peak_f32(float zeta, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rayleigh_coefficients(double omega_i, double omega_j, double zeta_i, double zeta_j, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rayleigh_coefficients_f32(float omega_i, float omega_j, float zeta_i, float zeta_j, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rayleigh_ratio(double a0, double a1, double omega, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rayleigh_ratio_f32(float a0, float a1, float omega, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_zeta_from_decay(double u_first, double u_last, uint cycles, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_zeta_from_decay_f32(float u_first, float u_last, uint cycles, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_zeta_from_half_power(double f1, double f2, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_zeta_from_half_power_f32(float f1, float f2, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_cqc_correlation(double beta, double zeta, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_cqc_correlation_f32(float beta, float zeta, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_period(Sdof* sys, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_period_f32(SdofF32* sys, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_damped_omega(Sdof* sys, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_sdof_damped_omega_f32(SdofF32* sys, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_free_response(Sdof* sys, double u0, double v0, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_free_response_f32(SdofF32* sys, float u0, float v0, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_step_response(Sdof* sys, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_step_response_f32(SdofF32* sys, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rectangular_pulse_response(Sdof* sys, double td, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rectangular_pulse_response_f32(SdofF32* sys, float td, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_ramp_step_response(Sdof* sys, double tr, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_ramp_step_response_f32(SdofF32* sys, float tr, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rayleigh_damping_matrix(double a0, double a1, double* m, double* k, nuint n, double* c, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_rayleigh_damping_matrix_f32(float a0, float a1, float* m, float* k, nuint n, float* c, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_damping_matrix(double* m, double* phi, double* omega2, double* zeta, nuint n, double* work, double* c, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_damping_matrix_f32(float* m, float* phi, float* omega2, float* zeta, nuint n, float* work, float* c, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_damping_ratios(double* c, double* phi, double* omega2, nuint n, double* zeta, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_damping_ratios_f32(float* c, float* phi, float* omega2, nuint n, float* zeta, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_newmark_bilinear(Sdof* sys, double yield_force, double hardening, double dt, double* p, nuint samples, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_newmark_bilinear_f32(SdofF32* sys, float yield_force, float hardening, float dt, float* p, nuint samples, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_newmark_mdof(double* m, double* c, double* k, nuint n, double dt, double* p, nuint p_len, double* u0, double* v0, double* work, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_newmark_mdof_f32(float* m, float* c, float* k, nuint n, float dt, float* p, nuint p_len, float* u0, float* v0, float* work, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_energy_history(Sdof* sys, double dt, double* ag, nuint samples, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_energy_history_f32(SdofF32* sys, float dt, float* ag, nuint samples, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_input_energy_spectrum(double* ag, nuint samples, double dt, double zeta, double* periods, nuint periods_len, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_input_energy_spectrum_f32(float* ag, nuint samples, float dt, float zeta, float* periods, nuint periods_len, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_time_history(double* omega2, double* phi, nuint n, double* gamma, double zeta, double* ag, nuint samples, double dt, nuint dof, double* work, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_time_history_f32(float* omega2, float* phi, nuint n, float* gamma, float zeta, float* ag, nuint samples, float dt, nuint dof, float* work, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_force_frf(double* omega2, double* phi, nuint n, double zeta, double* force, double w, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_force_frf_f32(float* omega2, float* phi, nuint n, float zeta, float* force, float w, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_ground_frf(double* omega2, double* phi, nuint n, double* gamma, double zeta, double w, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_modal_ground_frf_f32(float* omega2, float* phi, nuint n, float* gamma, float zeta, float w, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_response_spectrum_total(double* ag, nuint samples, double dt, double zeta, double* periods, nuint periods_len, double* work, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_response_spectrum_total_f32(float* ag, nuint samples, float dt, float zeta, float* periods, nuint periods_len, float* work, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_ductility_demand(Sdof* sys, double yield_force, double hardening, double dt, double* ag, nuint samples, double* work, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_ductility_demand_f32(SdofF32* sys, float yield_force, float hardening, float dt, float* ag, nuint samples, float* work, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_yield_strength_for_ductility(Sdof* sys, double mu, double hardening, double dt, double* ag, nuint samples, double* work, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_yield_strength_for_ductility_f32(SdofF32* sys, float mu, float hardening, float dt, float* ag, nuint samples, float* work, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_constant_ductility_spectrum(double* ag, nuint samples, double dt, double zeta, double mu, double hardening, double* periods, nuint periods_len, double* work, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_constant_ductility_spectrum_f32(float* ag, nuint samples, float dt, float zeta, float mu, float hardening, float* periods, nuint periods_len, float* work, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_half_sine_pulse_response(Sdof* sys, double td, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_half_sine_pulse_response_f32(SdofF32* sys, float td, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_triangular_pulse_response(Sdof* sys, double td, double t, double* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial int rm_dynamics_triangular_pulse_response_f32(SdofF32* sys, float td, float t, float* result, ErrorDetail* detail);

    [LibraryImport(Lib)]
    internal static unsafe partial nuint rm_dynamics_modes_work_len(nuint n);

    [LibraryImport(Lib)]
    internal static unsafe partial nuint rm_dynamics_newmark_mdof_work_len(nuint n);

    [LibraryImport(Lib)]
    internal static unsafe partial byte* rm_dynamics_version();
}
