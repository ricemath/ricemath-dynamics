/*
 * Optional header: numbers with an uncertainty. A program without uncertainty
 * does not include it and never sees these names.
 *
 * For each plain function f there is rm_dynamics_f_u (and rm_dynamics_f_f32_u):
 * the same parameters in the same order, one rm_measured {value, std_dev} for
 * each real input, and one rm_measured_out (or a result struct of them) as
 * output. The value of the result has the same bits as the plain result.
 * The lower-level form rm_dynamics_f_propagate takes arrays of values and
 * standard deviations, an optional row-major correlation matrix (NULL for
 * independent inputs), and may write the full gradient (out_grad may be NULL).
 *
 * READ note OF EVERY OUTPUT. The status is 0 also when note is not 0.
 * note 0: nothing to report. Otherwise note = kind + 256 * (input position + 1):
 * kind 1 near_limit (the result is valid), kind 2 unavailable (value and
 * std_dev are NaN). rm_dynamics_note_text(note) gives a static text.
 *
 * New error kinds: 8 bad_std_dev, 9 bad_correlation, 10 unavailable (no output
 * left). An error writes nothing to the outputs.
 *
 * The layout of the measured types is frozen: value at offset 0, std_dev after
 * it, note after both (size 24 for double, 12 for float).
 */
#ifndef RICEMATH_DYNAMICS_UNCERTAIN_H
#define RICEMATH_DYNAMICS_UNCERTAIN_H
#include "ricemath_dynamics.h"
#ifdef __cplusplus
extern "C" {
#endif
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
typedef struct { rm_measured omega, zeta; } rm_dynamics_sdof_u;
typedef struct { rm_measured_f32 omega, zeta; } rm_dynamics_sdof_u_f32;
#define RM_DYNAMICS_BAD_STD_DEV 8
#define RM_DYNAMICS_BAD_CORRELATION 9
#define RM_DYNAMICS_UNAVAILABLE 10
const char *rm_dynamics_note_text(int32_t note);
typedef struct { rm_measured_out a0; rm_measured_out a1; } rm_dynamics_rayleigh_coefficients_u_out;
typedef struct { rm_measured_out_f32 a0; rm_measured_out_f32 a1; } rm_dynamics_rayleigh_coefficients_u_out_f32;
typedef struct { rm_measured_out rd; rm_measured_out phase; rm_measured_out rv; rm_measured_out ra; rm_measured_out tr; } rm_dynamics_harmonic_response_u_out;
typedef struct { rm_measured_out_f32 rd; rm_measured_out_f32 phase; rm_measured_out_f32 rv; rm_measured_out_f32 ra; rm_measured_out_f32 tr; } rm_dynamics_harmonic_response_u_out_f32;
typedef struct { rm_measured_out ratio; rm_measured_out amplification; } rm_dynamics_resonance_peak_u_out;
typedef struct { rm_measured_out_f32 ratio; rm_measured_out_f32 amplification; } rm_dynamics_resonance_peak_u_out_f32;
typedef struct { rm_measured_out u; rm_measured_out v; rm_measured_out a; } rm_dynamics_free_response_u_out;
typedef struct { rm_measured_out_f32 u; rm_measured_out_f32 v; rm_measured_out_f32 a; } rm_dynamics_free_response_u_out_f32;
typedef struct { rm_measured_out u; rm_measured_out v; } rm_dynamics_step_response_u_out;
typedef struct { rm_measured_out_f32 u; rm_measured_out_f32 v; } rm_dynamics_step_response_u_out_f32;
typedef struct { rm_measured_out u; rm_measured_out v; } rm_dynamics_rectangular_pulse_response_u_out;
typedef struct { rm_measured_out_f32 u; rm_measured_out_f32 v; } rm_dynamics_rectangular_pulse_response_u_out_f32;
typedef struct { rm_measured_out u; rm_measured_out v; } rm_dynamics_ramp_step_response_u_out;
typedef struct { rm_measured_out_f32 u; rm_measured_out_f32 v; } rm_dynamics_ramp_step_response_u_out_f32;
typedef struct { rm_measured_out u; rm_measured_out v; } rm_dynamics_half_sine_pulse_response_u_out;
typedef struct { rm_measured_out_f32 u; rm_measured_out_f32 v; } rm_dynamics_half_sine_pulse_response_u_out_f32;
typedef struct { rm_measured_out u; rm_measured_out v; } rm_dynamics_triangular_pulse_response_u_out;
typedef struct { rm_measured_out_f32 u; rm_measured_out_f32 v; } rm_dynamics_triangular_pulse_response_u_out_f32;
/* Uncertain rayleigh_coefficients. */
int32_t rm_dynamics_rayleigh_coefficients_u(rm_measured omega_i, rm_measured omega_j, rm_measured zeta_i, rm_measured zeta_j, rm_dynamics_rayleigh_coefficients_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rayleigh_coefficients_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rayleigh_coefficients_f32_u(rm_measured_f32 omega_i, rm_measured_f32 omega_j, rm_measured_f32 zeta_i, rm_measured_f32 zeta_j, rm_dynamics_rayleigh_coefficients_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rayleigh_coefficients_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain rayleigh_ratio. */
int32_t rm_dynamics_rayleigh_ratio_u(rm_measured a0, rm_measured a1, rm_measured omega, rm_measured_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rayleigh_ratio_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rayleigh_ratio_f32_u(rm_measured_f32 a0, rm_measured_f32 a1, rm_measured_f32 omega, rm_measured_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rayleigh_ratio_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain zeta_from_decay. */
int32_t rm_dynamics_zeta_from_decay_u(rm_measured u_first, rm_measured u_last, uint32_t cycles, rm_measured_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_zeta_from_decay_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, uint32_t cycles, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_zeta_from_decay_f32_u(rm_measured_f32 u_first, rm_measured_f32 u_last, uint32_t cycles, rm_measured_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_zeta_from_decay_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, uint32_t cycles, rm_dynamics_error_detail *detail);
/* Uncertain zeta_from_half_power. */
int32_t rm_dynamics_zeta_from_half_power_u(rm_measured f1, rm_measured f2, rm_measured_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_zeta_from_half_power_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_zeta_from_half_power_f32_u(rm_measured_f32 f1, rm_measured_f32 f2, rm_measured_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_zeta_from_half_power_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain cqc_correlation. */
int32_t rm_dynamics_cqc_correlation_u(rm_measured beta, rm_measured zeta, rm_measured_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_cqc_correlation_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_cqc_correlation_f32_u(rm_measured_f32 beta, rm_measured_f32 zeta, rm_measured_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_cqc_correlation_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain harmonic_response. */
int32_t rm_dynamics_harmonic_response_u(rm_measured zeta, rm_measured r, rm_dynamics_harmonic_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_harmonic_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_harmonic_response_f32_u(rm_measured_f32 zeta, rm_measured_f32 r, rm_dynamics_harmonic_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_harmonic_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain resonance_peak. */
int32_t rm_dynamics_resonance_peak_u(rm_measured zeta, rm_dynamics_resonance_peak_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_resonance_peak_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_resonance_peak_f32_u(rm_measured_f32 zeta, rm_dynamics_resonance_peak_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_resonance_peak_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain free_response. */
int32_t rm_dynamics_free_response_u(const rm_dynamics_sdof_u *sys, rm_measured u0, rm_measured v0, rm_measured t, rm_dynamics_free_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_free_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_free_response_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_f32 u0, rm_measured_f32 v0, rm_measured_f32 t, rm_dynamics_free_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_free_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain step_response. */
int32_t rm_dynamics_step_response_u(const rm_dynamics_sdof_u *sys, rm_measured t, rm_dynamics_step_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_step_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_step_response_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_f32 t, rm_dynamics_step_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_step_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain rectangular_pulse_response. */
int32_t rm_dynamics_rectangular_pulse_response_u(const rm_dynamics_sdof_u *sys, rm_measured td, rm_measured t, rm_dynamics_rectangular_pulse_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rectangular_pulse_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rectangular_pulse_response_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_f32 td, rm_measured_f32 t, rm_dynamics_rectangular_pulse_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_rectangular_pulse_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain ramp_step_response. */
int32_t rm_dynamics_ramp_step_response_u(const rm_dynamics_sdof_u *sys, rm_measured tr, rm_measured t, rm_dynamics_ramp_step_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_ramp_step_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_ramp_step_response_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_f32 tr, rm_measured_f32 t, rm_dynamics_ramp_step_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_ramp_step_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain half_sine_pulse_response. */
int32_t rm_dynamics_half_sine_pulse_response_u(const rm_dynamics_sdof_u *sys, rm_measured td, rm_measured t, rm_dynamics_half_sine_pulse_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_half_sine_pulse_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_half_sine_pulse_response_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_f32 td, rm_measured_f32 t, rm_dynamics_half_sine_pulse_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_half_sine_pulse_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain triangular_pulse_response. */
int32_t rm_dynamics_triangular_pulse_response_u(const rm_dynamics_sdof_u *sys, rm_measured td, rm_measured t, rm_dynamics_triangular_pulse_response_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_triangular_pulse_response_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_triangular_pulse_response_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_f32 td, rm_measured_f32 t, rm_dynamics_triangular_pulse_response_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_triangular_pulse_response_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain Sdof constructors: the result system is one struct with an omega and a zeta. */
typedef struct { rm_measured_out omega; rm_measured_out zeta; } rm_dynamics_sdof_u_out;
typedef struct { rm_measured_out_f32 omega; rm_measured_out_f32 zeta; } rm_dynamics_sdof_u_out_f32;
/* Uncertain Sdof::new. */
int32_t rm_dynamics_sdof_new_u(rm_measured omega, rm_measured zeta, rm_dynamics_sdof_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_new_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_new_f32_u(rm_measured_f32 omega, rm_measured_f32 zeta, rm_dynamics_sdof_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_new_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain Sdof::from_period. */
int32_t rm_dynamics_sdof_from_period_u(rm_measured period, rm_measured zeta, rm_dynamics_sdof_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_from_period_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_from_period_f32_u(rm_measured_f32 period, rm_measured_f32 zeta, rm_dynamics_sdof_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_from_period_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain Sdof::from_mass_stiffness. */
int32_t rm_dynamics_sdof_from_mass_stiffness_u(rm_measured m, rm_measured k, rm_measured c, rm_dynamics_sdof_u_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_from_mass_stiffness_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_from_mass_stiffness_f32_u(rm_measured_f32 m, rm_measured_f32 k, rm_measured_f32 c, rm_dynamics_sdof_u_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_from_mass_stiffness_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain Sdof::period. */
int32_t rm_dynamics_sdof_period_u(const rm_dynamics_sdof_u *sys, rm_measured_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_period_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_period_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_period_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
/* Uncertain Sdof::damped_omega. */
int32_t rm_dynamics_sdof_damped_omega_u(const rm_dynamics_sdof_u *sys, rm_measured_out *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_damped_omega_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_damped_omega_f32_u(const rm_dynamics_sdof_u_f32 *sys, rm_measured_out_f32 *out, rm_dynamics_error_detail *detail);
int32_t rm_dynamics_sdof_damped_omega_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_dynamics_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
