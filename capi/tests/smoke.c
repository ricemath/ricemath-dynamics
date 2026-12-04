/* C99 checks of the generated interface, both precisions and all exports. */
#include "ricemath_dynamics.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>

static int failed = 0;
static unsigned int checks = 0;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) {
        printf("FAIL: %s\n", name);
        failed = 1;
    }
}
#define CHECK(x) check((x), #x)
#define F_(name, suffix) rm_dynamics_##name##suffix
#define F(name, suffix) F_(name, suffix)
#define BOTH(T, S, suffix, name, eps) \
static void name##_finite(const T *a, size_t n) \
{ \
    size_t j; \
    for (j = 0; j < n; ++j) { check(isfinite(a[j]), #name " finite output"); } \
} \
static void name##_scalar(void) \
{ \
    S sys = {2, (T)0.05}; \
    T out[5] = {0}; \
    CHECK(F(sdof_new, suffix)(2, (T)0.05, &sys, NULL) == 0); \
    CHECK(isfinite(sys.omega) && isfinite(sys.zeta)); \
    CHECK(F(sdof_from_period, suffix)(1, (T)0.05, &sys, NULL) == 0); \
    CHECK(isfinite(sys.omega) && isfinite(sys.zeta)); \
    CHECK(F(sdof_from_mass_stiffness, suffix)(2, 800, 4, &sys, NULL) == 0); \
    CHECK(sys.omega == 20); \
    CHECK(F(sdof_period, suffix)(&sys, out, NULL) == 0); name##_finite(out, 1); \
    CHECK(F(sdof_damped_omega, suffix)(&sys, out, NULL) == 0); name##_finite(out, 1); \
    CHECK(F(free_response, suffix)(&sys, 1, 0, (T)0.1, out, NULL) == 0); name##_finite(out, 3); \
    CHECK(F(harmonic_response, suffix)((T)0.05, 0, out, NULL) == 0); \
    CHECK(out[0] == 1); name##_finite(out, 5); \
    CHECK(F(resonance_peak, suffix)((T)0.05, out, NULL) == 0); name##_finite(out, 2); \
    CHECK(F(step_response, suffix)(&sys, 0, out, NULL) == 0); \
    CHECK(out[0] == 0 && out[1] == 0); \
    CHECK(F(rectangular_pulse_response, suffix)(&sys, (T)0.2, (T)0.1, out, NULL) == 0); name##_finite(out, 2); \
    CHECK(F(ramp_step_response, suffix)(&sys, (T)0.2, (T)0.1, out, NULL) == 0); name##_finite(out, 2); \
    CHECK(F(rayleigh_coefficients, suffix)(1, 2, (T)0.05, (T)0.05, out, NULL) == 0); name##_finite(out, 2); \
    CHECK(F(rayleigh_ratio, suffix)((T)0.1, (T)0.02, 2, out, NULL) == 0); name##_finite(out, 1); \
    CHECK(F(zeta_from_decay, suffix)(1, (T)0.5, 2, out, NULL) == 0); name##_finite(out, 1); \
    CHECK(F(zeta_from_half_power, suffix)(1, 2, out, NULL) == 0); name##_finite(out, 1); \
    CHECK(F(cqc_correlation, suffix)(1, (T)0.05, out, NULL) == 0); CHECK(out[0] == 1); \
} \
static void name##_slices(void) \
{ \
    S sys = {2, (T)0.05}; \
    const T p[3] = {0, 0, 0}; T init[2] = {1, 0}; T out[9] = {0}; \
    const T r[2] = {3, 4}; const T omega[2] = {1, 2}; const T one[1] = {1}; const T m[1] = {2}; const T k[1] = {8}; \
    T values[1] = {0}; T phi[1] = {0}; T work[3] = {0}; const T periods[1] = {1}; \
    CHECK(F(newmark, suffix)(&sys, (T)0.5, (T)0.25, (T)0.01, p, 3, init, out, NULL) == 0); \
    CHECK(out[0] == 1 && out[1] == 0 && out[2] == -4); name##_finite(out, 9); \
    sys.omega = 1; sys.zeta = 0; \
    CHECK(F(central_difference, suffix)(&sys, (T)0.5, p, 2, init, out, NULL) == 0); \
    CHECK(out[3] == (T)0.875); name##_finite(out, 6); \
    CHECK(F(piecewise_exact, suffix)(&sys, (T)0.01, p, 3, init, out, NULL) == 0); name##_finite(out, 9); \
    CHECK(F(piecewise_peak, suffix)(&sys, (T)0.01, p, 3, out, NULL) == 0); name##_finite(out, 1); \
    CHECK(F(response_spectrum, suffix)(p, 3, (T)0.01, (T)0.05, periods, 1, out, NULL) == 0); name##_finite(out, 3); \
    CHECK(F(modes, suffix)(k, m, 1, values, phi, work, NULL) == 0); \
    CHECK(fabs((double)values[0] - 4.0) <= (eps)); name##_finite(phi, 1); \
    CHECK(F(participation, suffix)(m, 1, one, one, out, NULL) == 0); CHECK(out[0] == 1 && out[1] == 2); \
    CHECK(F(srss, suffix)(r, 2, out, NULL) == 0); CHECK(out[0] == 5); \
    CHECK(F(cqc, suffix)(r, 2, omega, 2, (T)0.05, out, NULL) == 0); name##_finite(out, 1); \
} \
static void name##_extended(void) \
{ \
    S sys = {2, (T)0.05}; \
    const T one[1] = {1}; const T w2[1] = {4}; const T damping[1] = {(T)0.2}; \
    const T ag[3] = {0, 1, 0}; const T init[1] = {0}; \
    T out[12] = {0}; T work[12] = {0}; rm_dynamics_error_detail detail; \
    CHECK(F(half_sine_pulse_response, suffix)(&sys, 1, 0, out, &detail) == 0); CHECK(out[0] == 0); \
    CHECK(F(triangular_pulse_response, suffix)(&sys, 1, 0, out, &detail) == 0); CHECK(out[0] == 0); \
    CHECK(F(rayleigh_damping_matrix, suffix)(1, 1, one, w2, 1, out, &detail) == 0); CHECK(out[0] == 5); \
    CHECK(F(modal_damping_matrix, suffix)(one, one, w2, damping, 1, work, out, &detail) == 0); \
    CHECK(fabs((double)out[0] - 0.8) <= (eps)); \
    CHECK(F(modal_damping_ratios, suffix)(damping, one, w2, 1, out, &detail) == 0); \
    CHECK(fabs((double)out[0] - 0.05) <= (eps)); \
    CHECK(F(newmark_bilinear, suffix)(&sys, 2, (T)0.1, (T)0.1, ag, 3, out, &detail) == 0); name##_finite(out, 12); \
    CHECK(F(newmark_mdof, suffix)(one, damping, w2, 1, (T)0.1, ag, 3, init, init, work, out, &detail) == 0); name##_finite(out, 9); \
    CHECK(F(energy_history, suffix)(&sys, (T)0.1, ag, 3, out, &detail) == 0); name##_finite(out, 12); \
    CHECK(F(input_energy_spectrum, suffix)(ag, 3, (T)0.1, (T)0.05, one, 1, out, &detail) == 0); name##_finite(out, 2); \
    CHECK(F(modal_time_history, suffix)(w2, one, 1, one, (T)0.05, ag, 3, (T)0.1, 0, work, out, &detail) == 0); name##_finite(out, 3); \
    CHECK(F(modal_force_frf, suffix)(w2, one, 1, (T)0.05, one, 0, out, &detail) == 0); CHECK(out[0] == (T)0.25 && out[1] == 0); \
    CHECK(F(modal_ground_frf, suffix)(w2, one, 1, one, (T)0.05, 0, out, &detail) == 0); CHECK(out[0] == (T)-0.25 && out[1] == 0); \
    CHECK(F(response_spectrum_total, suffix)(ag, 3, (T)0.1, (T)0.05, one, 1, work, out, &detail) == 0); name##_finite(out, 2); \
    CHECK(F(ductility_demand, suffix)(&sys, 2, (T)0.1, (T)0.1, ag, 3, work, out, &detail) == 0); name##_finite(out, 1); \
    CHECK(F(yield_strength_for_ductility, suffix)(&sys, 1, (T)0.1, (T)0.1, ag, 3, work, out, &detail) == 0); name##_finite(out, 1); \
    CHECK(F(constant_ductility_spectrum, suffix)(ag, 3, (T)0.1, (T)0.05, 1, (T)0.1, one, 1, work, out, &detail) == 0); name##_finite(out, 3); \
    out[0] = 99; \
    CHECK(F(ductility_demand, suffix)(&sys, -1, (T)0.1, (T)0.1, ag, 3, work, out, &detail) == 513); \
    CHECK(detail.code == 513 && strcmp(detail.field, "yield_force") == 0 && out[0] == 99); \
    CHECK(F(energy_history, suffix)(NULL, (T)0.1, NULL, SIZE_MAX, NULL, &detail) == 261); \
    CHECK(strcmp(detail.field, "sys") == 0 && out[0] == 99); \
    CHECK(F(modal_damping_matrix, suffix)(one, one, w2, damping, SIZE_MAX, work, out, &detail) != 0); \
    CHECK(out[0] == 99); \
} \
static void name##_errors(void) \
{ \
    S sys = {1, (T)0.05}; S saved; \
    T out[9]; const T p[3] = {0, 0, 0}; T init[2] = {1, 0}; \
    const T k[4] = {2, -1, -1, 1}; const T m[4] = {1, 2, 2, 1}; T work[12] = {0}; \
    T values[2] = {99, 99}; T phi[4] = {99, 99, 99, 99}; \
    size_t j; \
    saved = sys; \
    CHECK(F(sdof_new, suffix)(-1, (T)0.05, &sys, NULL) == 257); \
    CHECK(sys.omega == saved.omega && sys.zeta == saved.zeta); \
    for (j = 0; j < 9; ++j) { out[j] = 99; } \
    sys.omega = 0; \
    CHECK(F(free_response, suffix)(&sys, 1, 0, 0, out, NULL) == 257); \
    for (j = 0; j < 9; ++j) { CHECK(out[j] == 99); } \
    sys.omega = 1; sys.zeta = 0; \
    CHECK(F(free_response, suffix)(&sys, 1, 0, -1, out, NULL) == 1025); \
    for (j = 0; j < 9; ++j) { CHECK(out[j] == 99); } \
    CHECK(F(central_difference, suffix)(&sys, 2, p, 3, init, out, NULL) == 2); \
    for (j = 0; j < 9; ++j) { CHECK(out[j] == 99); } \
    CHECK(F(modes, suffix)(k, m, 2, values, phi, work, NULL) == 3); \
    for (j = 0; j < 2; ++j) { CHECK(values[j] == 99); } \
    for (j = 0; j < 4; ++j) { CHECK(phi[j] == 99); } \
    init[0] = (T)NAN; \
    CHECK(F(newmark, suffix)(&sys, (T)0.5, (T)0.25, (T)0.01, p, 3, init, out, NULL) == 1793); \
    for (j = 0; j < 9; ++j) { CHECK(out[j] == 99); } \
    CHECK(F(newmark, suffix)(&sys, (T)0.5, (T)0.25, (T)0.01, NULL, 0, init, out, NULL) == 1285); \
    for (j = 0; j < 9; ++j) { CHECK(out[j] == 99); } \
    CHECK(F(free_response, suffix)(NULL, 1, 0, 0, out, NULL) == 261); \
    for (j = 0; j < 9; ++j) { CHECK(out[j] == 99); } \
    CHECK(F(sdof_new, suffix)(1, (T)0.05, NULL, NULL) == 773); \
}
BOTH(double, rm_dynamics_sdof, , double_checks, 1e-14)
BOTH(float, rm_dynamics_sdof_f32, _f32, float_checks, 1e-6)

static void error_details(void)
{
    rm_dynamics_error_detail detail;
    rm_dynamics_sdof sys = {0, 0.05};
    const double p[2] = {0, 0};
    const double init[2] = {1, 0};
    double out[6] = {0};
    const double k[4] = {2, -1, -1, 1};
    const double m[4] = {1, 2, 2, 1};
    double omega2[2] = {0};
    double phi[4] = {0};
    double work[12] = {0};
    const unsigned char *bytes = (const unsigned char *)&detail;
    size_t j;
    CHECK(sizeof(rm_dynamics_error_detail) == 208);
    CHECK(offsetof(rm_dynamics_error_detail, code) == 0);
    CHECK(offsetof(rm_dynamics_error_detail, set) == 4);
    CHECK(offsetof(rm_dynamics_error_detail, expected) == 8);
    CHECK(offsetof(rm_dynamics_error_detail, found) == 16);
    CHECK(offsetof(rm_dynamics_error_detail, index) == 24);
    CHECK(offsetof(rm_dynamics_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_dynamics_error_detail, found_value) == 40);
    CHECK(offsetof(rm_dynamics_error_detail, field) == 48);
    CHECK(offsetof(rm_dynamics_error_detail, reason) == 80);
    CHECK(rm_dynamics_free_response(&sys, 1, 0, 0, out, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0);
    CHECK(strcmp(detail.field, "omega") == 0 && detail.reason[0] != '\0');
    sys.omega = 1;
    CHECK(rm_dynamics_central_difference(&sys, 2, p, 2, init, out, &detail) == 2);
    CHECK(detail.code == 2 && detail.set == 8 && detail.expected_value == 2);
    CHECK(rm_dynamics_modes(k, m, 2, omega2, phi, work, &detail) == 3);
    CHECK(detail.code == 3 && detail.index == 1 && detail.set == 4);
    CHECK(rm_dynamics_free_response(&sys, 1, 0, 0, out, &detail) == 0);
    for (j = 0; j < sizeof(detail); ++j) { CHECK(bytes[j] == 0); }
}

int main(void)
{
    const char *names[8] = {"ok", "invalid_input", "unstable", "not_positive_definite",
                            "not_converged", "null_pointer", "panic", "unknown_error"};
    int32_t i;
    error_details();
    CHECK(sizeof(rm_dynamics_sdof) == 16);
    CHECK(offsetof(rm_dynamics_sdof, zeta) == 8);
    CHECK(sizeof(rm_dynamics_sdof_f32) == 8);
    CHECK(offsetof(rm_dynamics_sdof_f32, zeta) == 4);
    double_checks_scalar(); float_checks_scalar();
    double_checks_slices(); float_checks_slices();
    double_checks_errors(); float_checks_errors();
    double_checks_extended(); float_checks_extended();
    CHECK(rm_dynamics_newmark_mdof_work_len(2) == 12);
    CHECK(rm_dynamics_newmark_mdof_work_len(SIZE_MAX) == SIZE_MAX);
    CHECK(rm_dynamics_modes_work_len(3) == 27);
    CHECK(rm_dynamics_error_kind(1793) == 1);
    for (i = 0; i < 8; ++i) { CHECK(strcmp(rm_dynamics_error_kind_name(i), names[i]) == 0); }
    CHECK(strcmp(rm_dynamics_error_kind_name(1285), "null_pointer") == 0);
    CHECK(strcmp(rm_dynamics_error_kind_name(99), "unknown") == 0);
    CHECK(strlen(rm_dynamics_version()) > 0);
    printf("%u checks\n", checks);
    return failed;
}
