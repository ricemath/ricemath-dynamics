/* Native Excel entry points over the C library; no numerical formulas here. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "ricemath_dynamics.h"
#include "ricemath_dynamics_uncertain.h"
static ExcelCallback callback;
static _Thread_local XLOPER12 result;
static _Thread_local XLOPER12 *cells;
static _Thread_local size_t capacity;
static int excel(int function, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback == NULL ? 1 : callback(function, count, args, out);
}
static XLOPER12 *error(int code) {
    int kind = rm_dynamics_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_DYNAMICS_INVALID_INPUT || kind == RM_DYNAMICS_NOT_CONVERGED ? xlerrNum : xlerrValue;
    return &result;
}
static XLOPER12 *values(int32_t code, const double *data, size_t n, int32_t rows, int32_t columns) {
    if (code != 0) { return error(code); }
    if (n == 1) { result.xltype = xltypeNum; result.val.num = data[0]; return &result; }
    if (n > SIZE_MAX / sizeof *cells) { return error(RM_DYNAMICS_INVALID_INPUT); }
    if (n > capacity) {
        XLOPER12 *next = realloc(cells, n * sizeof *cells);
        if (next == NULL) { return error(RM_DYNAMICS_UNKNOWN_ERROR); }
        cells = next; capacity = n;
    }
    for (size_t i = 0; i < n; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = data[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = rows; result.val.array.columns = columns; return &result;
}
static XLOPER12 *central_range(const rm_dynamics_sdof *sys, double dt, const double init[2], const XLOPER12 *range) {
    if ((range->xltype & 0x0FFFU) != xltypeMulti || range->val.array.rows <= 0 || range->val.array.columns <= 0 || range->val.array.lparray == NULL) { return error(RM_DYNAMICS_INVALID_INPUT); }
    size_t rows = (size_t)range->val.array.rows;
    size_t columns = (size_t)range->val.array.columns;
    if (rows > (size_t)INT32_MAX / 3 / columns) { return error(RM_DYNAMICS_INVALID_INPUT); }
    size_t n = rows * columns;
    double *buffer = calloc(n * 4, sizeof(double));
    if (buffer == NULL) { return error(RM_DYNAMICS_UNKNOWN_ERROR); }
    int32_t code = 0;
    for (size_t i = 0; i < n; ++i) {
        if (range->val.array.lparray[i].xltype != xltypeNum) { code = RM_DYNAMICS_INVALID_INPUT; break; }
        buffer[i] = range->val.array.lparray[i].val.num;
    }
    if (code == 0) { code = rm_dynamics_central_difference(sys, dt, buffer, n, init, buffer + n, NULL); }
    XLOPER12 *answer = values(code, buffer + n, n * 3, (int32_t)(n * 3), 1);
    free(buffer); return answer;
}
static XLOPER12 *central(double omega, double zeta, double dt, double u0, double v0, XLOPER12 *input) {
    XLOPER12 range = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type};
    if (input == NULL || excel(xlCoerce, &range, 2, args) != xlretSuccess) { return error(RM_DYNAMICS_UNKNOWN_ERROR); }
    rm_dynamics_sdof sys = {omega, zeta}; const double init[] = {u0, v0};
    XLOPER12 *answer = central_range(&sys, dt, init, &range);
    XLOPER12 *release[] = {&range}; (void)excel(xlFree, NULL, 1, release); return answer;
}
#define FREE(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w, double z, double u, double v, double t); \
XLOPER12 *WINAPI xll_##name(double w, double z, double u, double v, double t) { \
    rm_dynamics_sdof sys = {w, z}; double out[3] = {0}; \
    int32_t code = rm_dynamics_##name(&sys, u, v, t, out, NULL); return values(code, out, 3, 1, 3); }
#define CENTRAL(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double w, double z, double dt, double u, double v, XLOPER12 *p); \
XLOPER12 *WINAPI xll_##name(double w, double z, double dt, double u, double v, XLOPER12 *p) { return central(w, z, dt, u, v, p); }
#define COEFFICIENTS(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double wi, double wj, double zi, double zj); \
XLOPER12 *WINAPI xll_##name(double wi, double wj, double zi, double zj) { \
    double out[2] = {0}; int32_t code = rm_dynamics_##name(wi, wj, zi, zj, out, NULL); return values(code, out, 2, 1, 2); }
#define RATIO(name) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name(double a0, double a1, double w); \
XLOPER12 *WINAPI xll_##name(double a0, double a1, double w) { \
    double out = 0; int32_t code = rm_dynamics_##name(a0, a1, w, &out, NULL); return values(code, &out, 1, 1, 1); }
/* Ranges are copied before xlFree; each call owns its work and input memory. */
struct Frame { double *owned[8]; size_t used; int32_t code; };
static double *allocate(struct Frame *f, size_t n) {
    if (f->code != 0) { return NULL; }
    if (n > 16777216 || f->used == 8) { f->code = RM_DYNAMICS_INVALID_INPUT; return NULL; }
    double *p = calloc(n == 0 ? 1 : n, sizeof *p);
    if (p == NULL) { f->code = RM_DYNAMICS_UNKNOWN_ERROR; return NULL; }
    f->owned[f->used++] = p; return p;
}
static size_t integer(double x, double maximum, struct Frame *f) {
    if (!(x >= 0 && x <= maximum)) { f->code = RM_DYNAMICS_INVALID_INPUT; return 0; }
    size_t n = (size_t)x;
    if ((double)n != x) { f->code = RM_DYNAMICS_INVALID_INPUT; return 0; } return n;
}
static double *copy_multi(struct Frame *f, const XLOPER12 *range, size_t expected, size_t *length) {
    if ((range->xltype & 0x0FFFU) != xltypeMulti || range->val.array.rows < 0 || range->val.array.columns <= 0 || range->val.array.lparray == NULL) { f->code = RM_DYNAMICS_INVALID_INPUT; return NULL; }
    size_t n = (size_t)range->val.array.rows * (size_t)range->val.array.columns;
    if (n > 16777216 || (expected != SIZE_MAX && n != expected)) { f->code = RM_DYNAMICS_INVALID_INPUT; return NULL; }
    double *data = allocate(f,n); *length = n;
    if (data == NULL) { return NULL; }
    for (size_t i = 0; i < n; ++i) {
        if (range->val.array.lparray[i].xltype != xltypeNum) { f->code = RM_DYNAMICS_INVALID_INPUT; break; }
        data[i] = range->val.array.lparray[i].val.num;
    } return data;
}
static double *range_copy(struct Frame *f, XLOPER12 *input, size_t expected, size_t *length) {
    XLOPER12 range = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt}; XLOPER12 *args[] = {input, &type};
    if (f->code != 0) { return NULL; }
    if (input == NULL || excel(xlCoerce, &range, 2, args) != xlretSuccess) { f->code = RM_DYNAMICS_UNKNOWN_ERROR; return NULL; }
    double *data = copy_multi(f,&range,expected,length);
    XLOPER12 *release[] = {&range}; (void)excel(xlFree, NULL, 1, release); return data;
}
static XLOPER12 *complete(struct Frame *f, int32_t code, const double *out, size_t n) {
    XLOPER12 *answer = values(f->code != 0 ? f->code : code, out, n, 1, (int32_t)n);
    for (size_t i = 0; i < f->used; ++i) { free(f->owned[i]); } return answer;
}
#define UDF(name, params, ...) \
__declspec(dllexport) XLOPER12 *WINAPI xll_##name params; \
XLOPER12 *WINAPI xll_##name params { struct Frame frame = {0}; __VA_ARGS__ }
#define SH_zeta_from_decay(name) UDF(name, (double a, double b, double cycles), \
    size_t nc = integer(cycles,UINT32_MAX,&frame); size_t count = 1; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_zeta_from_decay(a,b,(uint32_t)nc,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_zeta_from_decay "QBBB$"
#define SH_zeta_from_half_power(name) UDF(name, (double a, double b), size_t count = 1; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_zeta_from_half_power(a,b,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_zeta_from_half_power "QBB$"
#define SH_rayleigh_damping_matrix(name) UDF(name, (double a, double b, double dim, XLOPER12 *qm, XLOPER12 *qk), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *m = range_copy(&frame,qm,nn,&np); double *k = range_copy(&frame,qk,nn,&np); size_t count = nn; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_rayleigh_damping_matrix(a,b,m,k,n,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_rayleigh_damping_matrix "QBBBQQ$"
#define SH_modal_damping_matrix(name) UDF(name, (double dim, XLOPER12 *qm, XLOPER12 *qphi, XLOPER12 *qw2, XLOPER12 *qz), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *m = range_copy(&frame,qm,nn,&np); double *phi = range_copy(&frame,qphi,nn,&np); double *w2 = range_copy(&frame,qw2,n,&np); double *z = range_copy(&frame,qz,n,&np); size_t count = nn; double *out = allocate(&frame,count); double *work = allocate(&frame,nn); int32_t code = frame.code == 0 ? rm_dynamics_modal_damping_matrix(m,phi,w2,z,n,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modal_damping_matrix "QBQQQQ$"
#define SH_modal_damping_ratios(name) UDF(name, (double dim, XLOPER12 *qc, XLOPER12 *qphi, XLOPER12 *qw2), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *c = range_copy(&frame,qc,nn,&np); double *phi = range_copy(&frame,qphi,nn,&np); double *w2 = range_copy(&frame,qw2,n,&np); size_t count = n; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_modal_damping_ratios(c,phi,w2,n,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modal_damping_ratios "QBQQQ$"
#define SH_harmonic_response(name) UDF(name, (double z, double r), size_t count = 5; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_harmonic_response(z,r,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_harmonic_response "QBB$"
#define SH_resonance_peak(name) UDF(name, (double z), size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_resonance_peak(z,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_resonance_peak "QB$"
#define SH_modes_work_len(name) UDF(name, (double dim), \
    size_t n = integer(dim,9007199254740992.0,&frame); size_t count = 1; double *out = allocate(&frame,count); if (frame.code == 0) { out[0] = (double)rm_dynamics_modes_work_len(n); } int32_t code = frame.code == 0 ? 0 : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modes_work_len "QB$"
#define SH_modes(name) UDF(name, (double dim, XLOPER12 *qk, XLOPER12 *qm), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *k = range_copy(&frame,qk,nn,&np); double *m = range_copy(&frame,qm,nn,&np); size_t count = n+nn; double *out = allocate(&frame,count); double *work = allocate(&frame,3*nn); int32_t code = frame.code == 0 ? rm_dynamics_modes(k,m,n,out,out+n,work,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modes "QBQQ$"
#define SH_newmark(name) UDF(name, (double w, double z, double g, double b, double dt, double u, double v, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; const double init[] = {u,v}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 3*np; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_newmark(&sys,g,b,dt,p,np,init,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_newmark "QBBBBBBBQ$"
#define SH_newmark_bilinear(name) UDF(name, (double w, double z, double x, double h, double dt, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 4*np; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_newmark_bilinear(&sys,x,h,dt,p,np,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_newmark_bilinear "QBBBBBQ$"
#define SH_newmark_mdof_work_len(name) UDF(name, (double dim), \
    size_t n = integer(dim,9007199254740992.0,&frame); size_t count = 1; double *out = allocate(&frame,count); if (frame.code == 0) { out[0] = (double)rm_dynamics_newmark_mdof_work_len(n); } int32_t code = frame.code == 0 ? 0 : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_newmark_mdof_work_len "QB$"
#define SH_newmark_mdof(name) UDF(name, (double dim, double dt, XLOPER12 *qm, XLOPER12 *qc, XLOPER12 *qk, XLOPER12 *qu, XLOPER12 *qv, XLOPER12 *qp), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *m = range_copy(&frame,qm,nn,&np); double *c = range_copy(&frame,qc,nn,&np); double *k = range_copy(&frame,qk,nn,&np); double *u = range_copy(&frame,qu,n,&np); double *v = range_copy(&frame,qv,n,&np); double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 3*np; double *out = allocate(&frame,count); double *work = allocate(&frame,rm_dynamics_newmark_mdof_work_len(n)); int32_t code = frame.code == 0 ? rm_dynamics_newmark_mdof(m,c,k,n,dt,p,np,u,v,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_newmark_mdof "QBBQQQQQQ$"
#define SH_piecewise_exact(name) UDF(name, (double w, double z, double dt, double u, double v, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; const double init[] = {u,v}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 3*np; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_piecewise_exact(&sys,dt,p,np,init,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_piecewise_exact "QBBBBBQ$"
#define SH_piecewise_peak(name) UDF(name, (double w, double z, double dt, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 1; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_piecewise_peak(&sys,dt,p,np,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_piecewise_peak "QBBBQ$"
#define SH_energy_history(name) UDF(name, (double w, double z, double dt, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 4*np; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_energy_history(&sys,dt,p,np,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_energy_history "QBBBQ$"
#define SH_input_energy_spectrum(name) UDF(name, (double dt, double z, double dim, XLOPER12 *qperiods, XLOPER12 *qp), \
    size_t n = integer(dim,16777216,&frame); size_t np = 0; double *periods = range_copy(&frame,qperiods,n,&np); double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 2*n; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_input_energy_spectrum(p,np,dt,z,periods,n,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_input_energy_spectrum "QBBBQQ$"
#define SH_participation(name) UDF(name, (double dim, XLOPER12 *qm, XLOPER12 *qphi, XLOPER12 *qiota), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *m = range_copy(&frame,qm,nn,&np); double *phi = range_copy(&frame,qphi,n,&np); double *iota = range_copy(&frame,qiota,n,&np); size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_participation(m,n,phi,iota,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_participation "QBQQQ$"
#define SH_srss(name) UDF(name, (XLOPER12 *qp), \
    size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 1; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_srss(p,np,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_srss "QQ$"
#define SH_cqc_correlation(name) UDF(name, (double b, double z), size_t count = 1; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_cqc_correlation(b,z,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_cqc_correlation "QBB$"
#define SH_cqc(name) UDF(name, (double z, double dim, XLOPER12 *qr, XLOPER12 *qomega), \
    size_t n = integer(dim,16777216,&frame); size_t np = 0; double *r = range_copy(&frame,qr,n,&np); double *omega = range_copy(&frame,qomega,n,&np); size_t count = 1; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_cqc(r,n,omega,n,z,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_cqc "QBBQQ$"
#define SH_modal_time_history(name) UDF(name, (double z, double dt, double dim, double dof, XLOPER12 *qw2, XLOPER12 *qphi, XLOPER12 *qgamma, XLOPER12 *qp), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t nd = integer(dof,9007199254740992.0,&frame); size_t np = 0; double *w2 = range_copy(&frame,qw2,n,&np); double *phi = range_copy(&frame,qphi,nn,&np); double *gamma = range_copy(&frame,qgamma,n,&np); double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = np; double *out = allocate(&frame,count); double *work = allocate(&frame,4*np); int32_t code = frame.code == 0 ? rm_dynamics_modal_time_history(w2,phi,n,gamma,z,p,np,dt,nd,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modal_time_history "QBBBBQQQQ$"
#define SH_modal_force_frf(name) UDF(name, (double z, double w, double dim, XLOPER12 *qw2, XLOPER12 *qphi, XLOPER12 *qforce), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *w2 = range_copy(&frame,qw2,n,&np); double *phi = range_copy(&frame,qphi,nn,&np); double *force = range_copy(&frame,qforce,n,&np); size_t count = 2*n; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_modal_force_frf(w2,phi,n,z,force,w,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modal_force_frf "QBBBQQQ$"
#define SH_modal_ground_frf(name) UDF(name, (double z, double w, double dim, XLOPER12 *qw2, XLOPER12 *qphi, XLOPER12 *qgamma), \
    size_t n = integer(dim,16777216,&frame); size_t nn = n*n; size_t np = 0; double *w2 = range_copy(&frame,qw2,n,&np); double *phi = range_copy(&frame,qphi,nn,&np); double *gamma = range_copy(&frame,qgamma,n,&np); size_t count = 2*n; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_modal_ground_frf(w2,phi,n,gamma,z,w,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_modal_ground_frf "QBBBQQQ$"
#define SH_step_response(name) UDF(name, (double w, double z, double t), rm_dynamics_sdof sys = {w,z}; size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_step_response(&sys,t,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_step_response "QBBB$"
#define SH_rectangular_pulse_response(name) UDF(name, (double w, double z, double d, double t), \
    rm_dynamics_sdof sys = {w,z}; size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_rectangular_pulse_response(&sys,d,t,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_rectangular_pulse_response "QBBBB$"
#define SH_ramp_step_response(name) UDF(name, (double w, double z, double d, double t), \
    rm_dynamics_sdof sys = {w,z}; size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_ramp_step_response(&sys,d,t,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_ramp_step_response "QBBBB$"
#define SH_half_sine_pulse_response(name) UDF(name, (double w, double z, double d, double t), \
    rm_dynamics_sdof sys = {w,z}; size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_half_sine_pulse_response(&sys,d,t,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_half_sine_pulse_response "QBBBB$"
#define SH_triangular_pulse_response(name) UDF(name, (double w, double z, double d, double t), \
    rm_dynamics_sdof sys = {w,z}; size_t count = 2; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_triangular_pulse_response(&sys,d,t,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_triangular_pulse_response "QBBBB$"
#define SH_response_spectrum(name) UDF(name, (double dt, double z, double dim, XLOPER12 *qperiods, XLOPER12 *qp), \
    size_t n = integer(dim,16777216,&frame); size_t np = 0; double *periods = range_copy(&frame,qperiods,n,&np); double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 3*n; double *out = allocate(&frame,count); int32_t code = frame.code == 0 ? rm_dynamics_response_spectrum(p,np,dt,z,periods,n,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_response_spectrum "QBBBQQ$"
#define SH_response_spectrum_total(name) UDF(name, (double dt, double z, double dim, XLOPER12 *qperiods, XLOPER12 *qp), \
    size_t n = integer(dim,16777216,&frame); size_t np = 0; double *periods = range_copy(&frame,qperiods,n,&np); double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 2*n; double *out = allocate(&frame,count); double *work = allocate(&frame,4*np); int32_t code = frame.code == 0 ? rm_dynamics_response_spectrum_total(p,np,dt,z,periods,n,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_response_spectrum_total "QBBBQQ$"
#define SH_ductility_demand(name) UDF(name, (double w, double z, double x, double h, double dt, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 1; double *out = allocate(&frame,count); double *work = allocate(&frame,4*np); int32_t code = frame.code == 0 ? rm_dynamics_ductility_demand(&sys,x,h,dt,p,np,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_ductility_demand "QBBBBBQ$"
#define SH_yield_strength_for_ductility(name) UDF(name, (double w, double z, double x, double h, double dt, XLOPER12 *qp), \
    rm_dynamics_sdof sys = {w,z}; size_t np = 0; double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 1; double *out = allocate(&frame,count); double *work = allocate(&frame,4*np); int32_t code = frame.code == 0 ? rm_dynamics_yield_strength_for_ductility(&sys,x,h,dt,p,np,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_yield_strength_for_ductility "QBBBBBQ$"
#define SH_constant_ductility_spectrum(name) UDF(name, (double dt, double z, double mu, double h, double dim, XLOPER12 *qperiods, XLOPER12 *qp), \
    size_t n = integer(dim,16777216,&frame); size_t np = 0; double *periods = range_copy(&frame,qperiods,n,&np); double *p = range_copy(&frame,qp,SIZE_MAX,&np); size_t count = 3*n; double *out = allocate(&frame,count); double *work = allocate(&frame,4*np); int32_t code = frame.code == 0 ? rm_dynamics_constant_ductility_spectrum(p,np,dt,z,mu,h,periods,n,work,out,NULL) : frame.code; return complete(&frame,code,out,count);)
#define TYPE_SH_constant_ductility_spectrum "QBBBBBQQ$"
static int string(XLOPER12 *out, XCHAR *storage, const char *text);
/* Name number `at` of a comma list, or an empty text. */
static void list_name(char *buffer, size_t size, const char *list, int32_t at) {
    buffer[0] = 0;
    for (; at > 0 && *list != 0; --at) {
        const char *comma = strchr(list, ',');
        list = comma == NULL ? list + strlen(list) : comma + 1;
    }
    size_t n = strcspn(list, ",");
    if (n >= size) { n = size - 1; }
    memcpy(buffer, list, n); buffer[n] = 0;
}
/* A refused uncertain call: bad input, bad std_dev and bad correlation are #NUM!. */
static XLOPER12 *error_u(int32_t code) {
    int kind = rm_dynamics_error_kind(code);
    if (kind == RM_DYNAMICS_BAD_STD_DEV || kind == RM_DYNAMICS_BAD_CORRELATION) { return error(RM_DYNAMICS_INVALID_INPUT); }
    return error(code);
}
/* Make room for n cells; 0 when the buffer is ready. */
static int reserve_cells(size_t n) {
    if (n <= capacity) { return 0; }
    XLOPER12 *next = realloc(cells, n * sizeof *cells);
    if (next == NULL) { return -1; }
    cells = next; capacity = n;
    return 0;
}
/* The note text of one measured output. */
static void note_text(char *text, size_t size, int32_t note, const char *names) {
    text[0] = 0;
    if ((note & 255) == 1) {
        char input[64]; list_name(input, sizeof input, names, (note >> 8) - 1);
        (void)snprintf(text, size, "near_limit: %s is within 2 standard deviations of its limit", input[0] == 0 ? "an input" : input);
    } else if ((note & 255) == 2) {
        (void)snprintf(text, size, "%s", rm_dynamics_note_text(note));
    }
}
/* One row of value, std_dev and note. */
static void fill_row(XLOPER12 *row, const rm_measured_out *out, XCHAR *note_cell, const char *names) {
    char text[256];
    int unavailable = (out->note & 255) == 2;
    note_text(text, sizeof text, out->note, names);
    row[0].xltype = unavailable ? xltypeErr : xltypeNum;
    row[1].xltype = row[0].xltype;
    if (unavailable) { row[0].val.err = xlerrNA; row[1].val.err = xlerrNA; }
    else { row[0].val.num = out->value; row[1].val.num = out->std_dev; }
    if (string(&row[2], note_cell, text) == 0) { row[2].xltype = xltypeStr; note_cell[0] = 0; row[2].val.str = note_cell; }
}
/* Rows of value, std_dev, note; an unavailable output has #N/A in two cells and its reason in the note. */
static XLOPER12 *measured_rows(int32_t code, const rm_measured_out *rows, size_t count, const char *names) {
    static _Thread_local XCHAR notes[5][256];
    if (code != 0) { return error_u(code); }
    if (count > 5) { return error(RM_DYNAMICS_INVALID_INPUT); }
    if (reserve_cells(count * 3) != 0) { return error(RM_DYNAMICS_UNKNOWN_ERROR); }
    for (size_t i = 0; i < count; ++i) { fill_row(cells + 3 * i, &rows[i], notes[i], names); }
    result.xltype = xltypeMulti; result.val.array.lparray = cells;
    result.val.array.rows = (int32_t)count; result.val.array.columns = 3; return &result;
}
#define SU_free_response(name) UDF(name, (double p0, double p1, double p2, double p3, double p4, double q0, double q1, double q2, double q3, double q4), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_dynamics_free_response_u_out s; rm_measured_out o[3]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_free_response_u(&sys,(rm_measured){p2,q2},(rm_measured){p3,q3},(rm_measured){p4,q4},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 3, "omega,zeta,u0,v0,t");)
#define TYPE_SU_free_response "QBBBBBBBBBB$"
#define SU_rayleigh_coefficients(name) UDF(name, (double p0, double p1, double p2, double p3, double q0, double q1, double q2, double q3), union { rm_dynamics_rayleigh_coefficients_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_rayleigh_coefficients_u((rm_measured){p0,q0},(rm_measured){p1,q1},(rm_measured){p2,q2},(rm_measured){p3,q3},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "omegaI,omegaJ,zetaI,zetaJ");)
#define TYPE_SU_rayleigh_coefficients "QBBBBBBBB$"
#define SU_rayleigh_ratio(name) UDF(name, (double p0, double p1, double p2, double q0, double q1, double q2), union { rm_measured_out s; rm_measured_out o[1]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_rayleigh_ratio_u((rm_measured){p0,q0},(rm_measured){p1,q1},(rm_measured){p2,q2},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 1, "a0,a1,omega");)
#define TYPE_SU_rayleigh_ratio "QBBBBBB$"
#define SU_zeta_from_decay(name) UDF(name, (double p0, double p1, double p2, double q0, double q1), size_t nc = integer(p2,UINT32_MAX,&frame); union { rm_measured_out s; rm_measured_out o[1]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_zeta_from_decay_u((rm_measured){p0,q0},(rm_measured){p1,q1},(uint32_t)nc,&u.s,NULL) : frame.code; return measured_rows(code, u.o, 1, "u_first,u_last");)
#define TYPE_SU_zeta_from_decay "QBBBBB$"
#define SU_zeta_from_half_power(name) UDF(name, (double p0, double p1, double q0, double q1), union { rm_measured_out s; rm_measured_out o[1]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_zeta_from_half_power_u((rm_measured){p0,q0},(rm_measured){p1,q1},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 1, "f1,f2");)
#define TYPE_SU_zeta_from_half_power "QBBBB$"
#define SU_harmonic_response(name) UDF(name, (double p0, double p1, double q0, double q1), union { rm_dynamics_harmonic_response_u_out s; rm_measured_out o[5]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_harmonic_response_u((rm_measured){p0,q0},(rm_measured){p1,q1},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 5, "zeta,r");)
#define TYPE_SU_harmonic_response "QBBBB$"
#define SU_resonance_peak(name) UDF(name, (double p0, double q0), union { rm_dynamics_resonance_peak_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_resonance_peak_u((rm_measured){p0,q0},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "zeta");)
#define TYPE_SU_resonance_peak "QBB$"
#define SU_cqc_correlation(name) UDF(name, (double p0, double p1, double q0, double q1), union { rm_measured_out s; rm_measured_out o[1]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_cqc_correlation_u((rm_measured){p0,q0},(rm_measured){p1,q1},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 1, "beta,zeta");)
#define TYPE_SU_cqc_correlation "QBBBB$"
#define SU_step_response(name) UDF(name, (double p0, double p1, double p2, double q0, double q1, double q2), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_dynamics_step_response_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_step_response_u(&sys,(rm_measured){p2,q2},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "omega,zeta,t");)
#define TYPE_SU_step_response "QBBBBBB$"
#define SU_rectangular_pulse_response(name) UDF(name, (double p0, double p1, double p2, double p3, double q0, double q1, double q2, double q3), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_dynamics_rectangular_pulse_response_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_rectangular_pulse_response_u(&sys,(rm_measured){p2,q2},(rm_measured){p3,q3},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "omega,zeta,td,t");)
#define TYPE_SU_rectangular_pulse_response "QBBBBBBBB$"
#define SU_ramp_step_response(name) UDF(name, (double p0, double p1, double p2, double p3, double q0, double q1, double q2, double q3), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_dynamics_ramp_step_response_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_ramp_step_response_u(&sys,(rm_measured){p2,q2},(rm_measured){p3,q3},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "omega,zeta,tr,t");)
#define TYPE_SU_ramp_step_response "QBBBBBBBB$"
#define SU_half_sine_pulse_response(name) UDF(name, (double p0, double p1, double p2, double p3, double q0, double q1, double q2, double q3), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_dynamics_half_sine_pulse_response_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_half_sine_pulse_response_u(&sys,(rm_measured){p2,q2},(rm_measured){p3,q3},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "omega,zeta,td,t");)
#define TYPE_SU_half_sine_pulse_response "QBBBBBBBB$"
#define SU_triangular_pulse_response(name) UDF(name, (double p0, double p1, double p2, double p3, double q0, double q1, double q2, double q3), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_dynamics_triangular_pulse_response_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_triangular_pulse_response_u(&sys,(rm_measured){p2,q2},(rm_measured){p3,q3},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "omega,zeta,td,t");)
#define TYPE_SU_triangular_pulse_response "QBBBBBBBB$"
#define SH_sdof_from_period(name) UDF(name, (double period, double zeta), rm_dynamics_sdof sys = {0}; int32_t code = rm_dynamics_sdof_from_period(period,zeta,&sys,NULL); const double out[2] = {sys.omega, sys.zeta}; return complete(&frame,code,out,2);)
#define TYPE_SH_sdof_from_period "QBB$"
#define SH_sdof_from_mass_stiffness(name) UDF(name, (double m, double k, double c), rm_dynamics_sdof sys = {0}; int32_t code = rm_dynamics_sdof_from_mass_stiffness(m,k,c,&sys,NULL); const double out[2] = {sys.omega, sys.zeta}; return complete(&frame,code,out,2);)
#define TYPE_SH_sdof_from_mass_stiffness "QBBB$"
#define SH_sdof_period(name) UDF(name, (double w, double z), rm_dynamics_sdof sys = {w,z}; double out = 0; int32_t code = rm_dynamics_sdof_period(&sys,&out,NULL); return complete(&frame,code,&out,1);)
#define TYPE_SH_sdof_period "QBB$"
#define SH_sdof_damped_omega(name) UDF(name, (double w, double z), rm_dynamics_sdof sys = {w,z}; double out = 0; int32_t code = rm_dynamics_sdof_damped_omega(&sys,&out,NULL); return complete(&frame,code,&out,1);)
#define TYPE_SH_sdof_damped_omega "QBB$"
#define SU_sdof_from_period(name) UDF(name, (double p0, double p1, double q0, double q1), union { rm_dynamics_sdof_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_sdof_from_period_u((rm_measured){p0,q0},(rm_measured){p1,q1},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "period,zeta");)
#define TYPE_SU_sdof_from_period "QBBBB$"
#define SU_sdof_from_mass_stiffness(name) UDF(name, (double p0, double p1, double p2, double q0, double q1, double q2), union { rm_dynamics_sdof_u_out s; rm_measured_out o[2]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_sdof_from_mass_stiffness_u((rm_measured){p0,q0},(rm_measured){p1,q1},(rm_measured){p2,q2},&u.s,NULL) : frame.code; return measured_rows(code, u.o, 2, "m,k,c");)
#define TYPE_SU_sdof_from_mass_stiffness "QBBBBBB$"
#define SU_sdof_period(name) UDF(name, (double p0, double p1, double q0, double q1), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_measured_out s; rm_measured_out o[1]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_sdof_period_u(&sys,&u.s,NULL) : frame.code; return measured_rows(code, u.o, 1, "omega,zeta");)
#define TYPE_SU_sdof_period "QBBBB$"
#define SU_sdof_damped_omega(name) UDF(name, (double p0, double p1, double q0, double q1), rm_dynamics_sdof_u sys = {{p0,q0},{p1,q1}}; union { rm_measured_out s; rm_measured_out o[1]; } u = {0}; int32_t code = frame.code == 0 ? rm_dynamics_sdof_damped_omega_u(&sys,&u.s,NULL) : frame.code; return measured_rows(code, u.o, 1, "omega,zeta");)
#define TYPE_SU_sdof_damped_omega "QBBBB$"
#define SH_version(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(void); \
    XLOPER12 *WINAPI xll_##name(void) { \
        static _Thread_local XLOPER12 value; \
        static _Thread_local XCHAR text[256]; \
        if (string(&value, text, rm_dynamics_version()) == 0) { \
            value.xltype = xltypeErr; value.val.err = xlerrValue; \
        } \
        return &value; \
    }
#define TYPE_SH_version "Q$"
#define X(name, id, shape, args, help) shape(name)
#include "udf_list.h"
#undef X
#define TYPE_FREE "QBBBBB$"
#define TYPE_CENTRAL "QBBBBBQ$"
#define TYPE_COEFFICIENTS "QBBBB$"
#define TYPE_RATIO "QBBB$"
static struct Registration { const char *procedure, *type, *name, *args, *help; double id; } registrations[] = {
#define X(name, id, shape, args, help) {"xll_" #name, TYPE_##shape, "DYNAMICS." #id, args, help, 0},
#include "udf_list.h"
#undef X
};
static int string(XLOPER12 *out, XCHAR *storage, const char *text) {
    size_t n = strlen(text);
    if (n > 255) { return 0; }
    storage[0] = (XCHAR)n;
    for (size_t i = 0; i < n; ++i) { storage[i + 1] = (XCHAR)(unsigned char)text[i]; }
    out->xltype = xltypeStr; out->val.str = storage; return 1;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) {
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        if (registrations[i].id != 0) {
            XLOPER12 id = {.val.num = registrations[i].id, .xltype = xltypeNum}; XLOPER12 ignored = {0}; XLOPER12 *args[] = {&id};
            (void)excel(xlfUnregister, &ignored, 1, args); registrations[i].id = 0;
        }
    }
    return 1;
}
static int register_one(struct Registration *row, XLOPER12 *module) {
    const char *texts[] = {row->procedure, row->type, row->name, row->args, "", "ricemath dynamics", "", "", row->help};
    XCHAR storage[9][256]; XLOPER12 operands[9] = {0}; XLOPER12 registered = {0}; XLOPER12 *args[10] = {module};
    for (size_t i = 0; i < 9; ++i) {
        if (string(&operands[i], storage[i], texts[i]) == 0) { return 0; }
        args[i + 1] = &operands[i];
    }
    XLOPER12 macro_type = {.val.num = 1, .xltype = xltypeNum}; args[5] = &macro_type;
    if (excel(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype != xltypeNum) { return 0; }
    row->id = registered.val.num; return 1;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    union { FARPROC address; ExcelCallback call; } entry = {.address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12")};
    callback = entry.call;
    if (callback == NULL) { return 0; }
    (void)xlAutoClose();
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t i = 0; i < sizeof registrations / sizeof registrations[0]; ++i) {
        if (register_one(&registrations[i], &module) == 0) { ok = 0; break; }
    }
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, NULL, 1, release);
    if (ok == 0) { (void)xlAutoClose(); } return ok;
}
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR text[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(RM_DYNAMICS_UNKNOWN_ERROR); }
    (void)string(&result, text, "ricemath dynamics"); return &result;
}
