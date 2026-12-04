/* C99 example; expected output is checked against docs/c-api.md. */
#include "ricemath_dynamics.h"
#include <inttypes.h>
#include <stdio.h>
static void error_line(int32_t code)
{
    printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=",
           code, rm_dynamics_error_kind(code), rm_dynamics_error_kind_name(code));
    if (code / 256 != 0) { printf("%" PRId32 "\n", code / 256 - 1); }
    else { puts("none"); }
}

int main(void)
{
    rm_dynamics_sdof sys;
    rm_dynamics_sdof_f32 sys32;
    rm_dynamics_error_detail detail;
    double out[6];
    double omega2[2];
    double phi[4];
    double work[12];
    float out32[3];
    const double ag[8] = {0, 1, 0, -1, 0, 1, 0, -1};
    const double periods[2] = {0.1, 0.5};
    const double k[4] = {2, -1, -1, 1};
    const double m[4] = {1, 0, 0, 1};
    const double r[2] = {3, 4};
    const double init[2] = {0.01, 0};
    int32_t code;
    size_t j;
    if (rm_dynamics_sdof_from_mass_stiffness(2, 800, 4, &sys, NULL) != 0) { return 1; }
    printf("sdof: omega=%.15g zeta=%.15g\n", sys.omega, sys.zeta);
    if (rm_dynamics_free_response(&sys, 0.01, 0, 0.1, out, NULL) != 0) { return 1; }
    printf("free: u=%.15g v=%.15g a=%.15g\n", out[0], out[1], out[2]);
    if (rm_dynamics_harmonic_response(0.05, 1, out, NULL) != 0) { return 1; }
    printf("harmonic: rd=%.15g phase=%.15g\n", out[0], out[1]);
    if (rm_dynamics_response_spectrum(ag, 8, 0.01, 0.05, periods, 2, out, NULL) != 0) { return 1; }
    for (j = 0; j < 2; ++j) {
        printf("spectrum: T=%.15g SD=%.15g PSV=%.15g PSA=%.15g\n",
               periods[j], out[3*j], out[3*j+1], out[3*j+2]);
    }
    if (rm_dynamics_modes_work_len(2) != 12) { return 1; }
    if (rm_dynamics_modes(k, m, 2, omega2, phi, work, NULL) != 0) { return 1; }
    printf("modes: omega2=%.15g %.15g\n", omega2[0], omega2[1]);
    if (rm_dynamics_srss(r, 2, out, NULL) != 0) { return 1; }
    printf("srss: %.15g\n", out[0]);
    if (rm_dynamics_sdof_from_mass_stiffness_f32(2, 800, 4, &sys32, NULL) != 0) { return 1; }
    if (rm_dynamics_free_response_f32(&sys32, 0.01f, 0, 0.1f, out32, NULL) != 0) { return 1; }
    printf("free_f32: u=%.6g v=%.6g a=%.6g\n", (double)out32[0], (double)out32[1], (double)out32[2]);
    sys.omega = 400; sys.zeta = 0.05;
    code = rm_dynamics_central_difference(&sys, 0.01, ag, 2, init, out, &detail);
    if (code != 2) { return 1; }
    error_line(code);
    printf("stable limit: %.15g\n", detail.expected_value);
    sys.omega = 0;
    code = rm_dynamics_free_response(&sys, 0.01, 0, 0.1, out, NULL);
    if (code != 257) { return 1; }
    error_line(code);
    return 0;
}
