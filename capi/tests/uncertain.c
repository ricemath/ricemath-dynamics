/* C99 checks of ricemath_dynamics_uncertain.h. Usage: uncertain <path of uncertain_reference.tsv> */
#include "ricemath_dynamics_uncertain.h"
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failed = 0;
static unsigned int checks = 0;
static void check(int ok, const char *name, int line)
{
    ++checks;
    if (!ok) {
        printf("FAIL line %d: %s\n", line, name);
        failed = 1;
    }
}
#define CHECK(x) check((x), #x, __LINE__)

static int same_bits(double a, double b)
{
    uint64_t ia = 0;
    uint64_t ib = 0;
    memcpy(&ia, &a, sizeof ia);
    memcpy(&ib, &b, sizeof ib);
    return ia == ib;
}
static int close_to(double a, double b)
{
    return fabs(a - b) <= 1e-9 * fabs(b) + 1e-12;
}

/* One call of the plain, the _u and the _propagate form with the same inputs. */
typedef struct {
    int n, k;
    double plain[5];
    rm_measured_out u[5];
    double pv[5], ps[5], grad[25];
    int32_t pn[5];
    int status[3];
} Result;

#define MEAS(i) ((rm_measured){x[i], s[i]})
static void run(const char *name, const double *x, const double *s, Result *r)
{
    const double no_corr_marker = 0;
    int32_t cycles = 3;
    (void)no_corr_marker;
    memset(r, 0, sizeof *r);
#define P(fn, N, K, plain_call, u_call, extra)                                                \
    if (strcmp(name, #fn) == 0) {                                                             \
        rm_dynamics_##fn##_u_out res_;                                                         \
        r->n = N; r->k = K;                                                                    \
        r->status[0] = plain_call;                                                             \
        memset(&res_, 0, sizeof res_);                                                         \
        r->status[1] = u_call;                                                                 \
        memcpy(r->u, &res_, sizeof res_);                                                      \
        r->status[2] = rm_dynamics_##fn##_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad extra, NULL); \
        return;                                                                                \
    }
#define PS(fn, N, plain_call, u_call, extra)                                                  \
    if (strcmp(name, #fn) == 0) {                                                             \
        r->n = N; r->k = 1;                                                                    \
        r->status[0] = plain_call;                                                             \
        r->status[1] = u_call;                                                                 \
        r->status[2] = rm_dynamics_##fn##_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad extra, NULL); \
        return;                                                                                \
    }
    PS(rayleigh_ratio, 3, rm_dynamics_rayleigh_ratio(x[0], x[1], x[2], r->plain, NULL),
       rm_dynamics_rayleigh_ratio_u(MEAS(0), MEAS(1), MEAS(2), r->u, NULL), )
    PS(zeta_from_half_power, 2, rm_dynamics_zeta_from_half_power(x[0], x[1], r->plain, NULL),
       rm_dynamics_zeta_from_half_power_u(MEAS(0), MEAS(1), r->u, NULL), )
    PS(cqc_correlation, 2, rm_dynamics_cqc_correlation(x[0], x[1], r->plain, NULL),
       rm_dynamics_cqc_correlation_u(MEAS(0), MEAS(1), r->u, NULL), )
    P(rayleigh_coefficients, 4, 2, rm_dynamics_rayleigh_coefficients(x[0], x[1], x[2], x[3], r->plain, NULL),
      rm_dynamics_rayleigh_coefficients_u(MEAS(0), MEAS(1), MEAS(2), MEAS(3), &res_, NULL), )
    P(harmonic_response, 2, 5, rm_dynamics_harmonic_response(x[0], x[1], r->plain, NULL),
      rm_dynamics_harmonic_response_u(MEAS(0), MEAS(1), &res_, NULL), )
    P(resonance_peak, 1, 2, rm_dynamics_resonance_peak(x[0], r->plain, NULL),
      rm_dynamics_resonance_peak_u(MEAS(0), &res_, NULL), )
    (void)cycles;
    r->n = -1;
#undef P
#undef PS
}
/* zeta_from_decay_3 is called with cycles 3: the propagate form takes it before detail. */
static int run_decay(const double *x, const double *s, Result *r)
{
    memset(r, 0, sizeof *r);
    r->n = 2; r->k = 1;
    r->status[0] = rm_dynamics_zeta_from_decay(x[0], x[1], 3, r->plain, NULL);
    r->status[1] = rm_dynamics_zeta_from_decay_u(MEAS(0), MEAS(1), 3, r->u, NULL);
    r->status[2] = rm_dynamics_zeta_from_decay_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad, 3, NULL);
    return 1;
}

/* The five Sdof functions: a system is [omega, zeta] in both the plain and the measured form. */
static int run_sdof(const char *name, const double *x, const double *s, Result *r)
{
    rm_dynamics_sdof sys;
    rm_dynamics_sdof plain_sys;
    rm_dynamics_sdof_u msys;
    rm_dynamics_sdof_u_out res;
    memset(r, 0, sizeof *r);
    memset(&res, 0, sizeof res);
    sys.omega = x[0]; sys.zeta = x[1];
    msys.omega = MEAS(0); msys.zeta = MEAS(1);
#define SYS_P(fn, N, plain_call, u_call, pn_call)                                              \
    if (strcmp(name, "sdof_" #fn) == 0) {                                                      \
        r->n = N; r->k = 2;                                                                    \
        r->status[0] = plain_call;                                                             \
        r->plain[0] = plain_sys.omega; r->plain[1] = plain_sys.zeta;                           \
        r->status[1] = u_call;                                                                 \
        memcpy(r->u, &res, sizeof res);                                                        \
        r->status[2] = pn_call;                                                                \
        return 1;                                                                              \
    }
    SYS_P(new, 2, rm_dynamics_sdof_new(x[0], x[1], &plain_sys, NULL),
          rm_dynamics_sdof_new_u(MEAS(0), MEAS(1), &res, NULL),
          rm_dynamics_sdof_new_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad, NULL))
    SYS_P(from_period, 2, rm_dynamics_sdof_from_period(x[0], x[1], &plain_sys, NULL),
          rm_dynamics_sdof_from_period_u(MEAS(0), MEAS(1), &res, NULL),
          rm_dynamics_sdof_from_period_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad, NULL))
    SYS_P(from_mass_stiffness, 3, rm_dynamics_sdof_from_mass_stiffness(x[0], x[1], x[2], &plain_sys, NULL),
          rm_dynamics_sdof_from_mass_stiffness_u(MEAS(0), MEAS(1), MEAS(2), &res, NULL),
          rm_dynamics_sdof_from_mass_stiffness_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad, NULL))
#undef SYS_P
    if (strcmp(name, "sdof_period") == 0) {
        r->n = 2; r->k = 1;
        r->status[0] = rm_dynamics_sdof_period(&sys, r->plain, NULL);
        r->status[1] = rm_dynamics_sdof_period_u(&msys, r->u, NULL);
        r->status[2] = rm_dynamics_sdof_period_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad, NULL);
        return 1;
    }
    if (strcmp(name, "sdof_damped_omega") == 0) {
        r->n = 2; r->k = 1;
        r->status[0] = rm_dynamics_sdof_damped_omega(&sys, r->plain, NULL);
        r->status[1] = rm_dynamics_sdof_damped_omega_u(&msys, r->u, NULL);
        r->status[2] = rm_dynamics_sdof_damped_omega_propagate(x, s, NULL, r->pv, r->ps, r->pn, r->grad, NULL);
        return 1;
    }
    return 0;
}

static int split(char *line, char **f, int max)
{
    int n = 0;
    char *p = line;
    while (n < max) {
        f[n++] = p;
        p = strchr(p, '\t');
        if (!p) { break; }
        *p++ = '\0';
    }
    return n;
}
static int numbers(const char *text, double *out, int max)
{
    int n = 0;
    char *end;
    while (n < max) {
        out[n++] = strtod(text, &end);
        if (*end != ',') { break; }
        text = end + 1;
    }
    return n;
}

/* Checks of one row of the table once its inputs are run: values, gradient, std_dev and note. */
static void check_row(const char *const *f, const double *x, const double *s, const double *g, int n, const Result *r)
{
    int idx = (int)strtol(f[1], NULL, 10);
    int i;
    double var = 0;
    double u;
    CHECK(r->n == n);
    if (strcmp(f[0], "sdof_damped_omega") == 0 && x[1] == 1.0) {
        /* zeta = 1 with std_dev > 0: the only output is unavailable, so both forms give status 10 */
        CHECK(r->status[0] == 0 && r->status[1] == RM_DYNAMICS_UNAVAILABLE && r->status[2] == RM_DYNAMICS_UNAVAILABLE);
        CHECK(close_to(r->plain[0], strtod(f[3], NULL)));
        return;
    }
    CHECK(r->status[0] == 0 && r->status[1] == 0 && r->status[2] == 0);
    CHECK(idx >= 0 && idx < r->k);
    if (idx < 0 || idx >= r->k) { return; }
    CHECK(same_bits(r->u[idx].value, r->plain[idx]));
    CHECK(same_bits(r->pv[idx], r->plain[idx]));
    CHECK(close_to(r->plain[idx], strtod(f[3], NULL)));
    for (i = 0; i < n; ++i) {
        CHECK(close_to(r->grad[(idx * n) + i], g[i]));
        var += g[i] * g[i] * s[i] * s[i];
    }
    u = sqrt(var);
    CHECK(close_to(r->u[idx].std_dev, u));
    CHECK(close_to(r->ps[idx], u));
    CHECK(r->u[idx].note == 0 && r->pn[idx] == 0);
}

static void replay(const char *path)
{
    char line[4096];
    char *f[6];
    FILE *fp = fopen(path, "r");
    unsigned int rows = 0;
    CHECK(fp != NULL);
    if (!fp) { return; }
    while (fgets(line, sizeof line, fp)) {
        double x[8] = {0};
        double s[8] = {0};
        double g[8] = {0};
        Result r;
        int n;
        int i;
        size_t len = strcspn(line, "\r\n");
        if (len >= sizeof line) { continue; }
        line[len] = '\0';
        if (line[0] == '#' || split(line, f, 6) < 5) { continue; }
        n = numbers(f[2], x, 8);
        (void)numbers(f[4], g, 8);
        for (i = 0; i < n; ++i) { s[i] = 1e-7 * (double)(i + 1); }
        if (strcmp(f[0], "zeta_from_decay_3") == 0) { (void)run_decay(x, s, &r); }
        else if (strncmp(f[0], "sdof_", 5) == 0) { CHECK(run_sdof(f[0], x, s, &r)); }
        else { run(f[0], x, s, &r); }
        check_row((const char *const *)f, x, s, g, n, &r);
        ++rows;
    }
    (void)fclose(fp);
    CHECK(rows > 30);
}

static void layout(void)
{
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured_f32) == 8 && offsetof(rm_measured_f32, std_dev) == 4);
    CHECK(sizeof(rm_measured_out_f32) == 12 && offsetof(rm_measured_out_f32, note) == 8);
    CHECK(sizeof(rm_dynamics_harmonic_response_u_out) == 5 * sizeof(rm_measured_out));
}

static void warnings_and_errors(void)
{
    rm_measured_out out = {7, 7, 7};
    rm_measured_out_f32 outf = {7, 7, 7};
    rm_dynamics_error_detail d;
    double plain = 0;
    int32_t st;
    /* near_limit: omega 0.001 +/- 2 std_dev leaves omega > 0; status 0, valid result */
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0}, (rm_measured){0.002, 0}, (rm_measured){0.001, 0.01}, &out, NULL);
    CHECK(st == 0);
    CHECK(out.note == 1 + 256 * 3);
    CHECK(rm_dynamics_rayleigh_ratio(0.5, 0.002, 0.001, &plain, NULL) == 0 && same_bits(out.value, plain));
    CHECK(strncmp(rm_dynamics_note_text(out.note), "near_limit", 10) == 0);
    CHECK(strncmp(rm_dynamics_note_text(0), "nothing", 7) == 0);
    /* exact inputs: std_dev 0 and no note */
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0}, (rm_measured){0.002, 0}, (rm_measured){10, 0}, &out, NULL);
    CHECK(st == 0 && out.std_dev == 0 && out.note == 0);
    /* float form */
    st = rm_dynamics_rayleigh_ratio_f32_u((rm_measured_f32){0.5f, 0.01f}, (rm_measured_f32){0.002f, 0}, (rm_measured_f32){10, 0}, &outf, NULL);
    CHECK(st == 0 && outf.std_dev > 0 && outf.note == 0);
    /* errors: status names the reason, output unchanged */
    out = (rm_measured_out){7, 7, 7};
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, -1}, (rm_measured){0.002, 0}, (rm_measured){10, 0}, &out, &d);
    CHECK(st == RM_DYNAMICS_BAD_STD_DEV + 256 * 1 && d.code == st && strcmp(d.field, "a0") == 0);
    CHECK(out.value == 7 && out.std_dev == 7 && out.note == 7);
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0}, (rm_measured){0.002, NAN}, (rm_measured){10, 0}, &out, NULL);
    CHECK(st == RM_DYNAMICS_BAD_STD_DEV + 256 * 2 && out.value == 7);
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0}, (rm_measured){0.002, 0}, (rm_measured){10, INFINITY}, &out, NULL);
    CHECK(st == RM_DYNAMICS_BAD_STD_DEV + 256 * 3 && out.value == 7);
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0}, (rm_measured){0.002, 0}, (rm_measured){-1, 0.1}, &out, NULL);
    CHECK(st == 1 + 256 * 3 && out.value == 7 && out.note == 7);
    st = rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0}, (rm_measured){0.002, 0}, (rm_measured){10, 0}, NULL, NULL);
    CHECK(st == 5 + 256 * 4);
    CHECK(strcmp(rm_dynamics_error_kind_name(RM_DYNAMICS_BAD_STD_DEV), "bad_std_dev") == 0);
}

static void propagate_forms(void)
{
    const double v[3] = {0.5, 0.002, 10};
    const double s[3] = {0.01, 0, 0};
    const double c3[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1};
    const double bad_c[9] = {1, 2, 0, 2, 1, 0, 0, 0, 1};
    double ov = 7;
    double os = 7;
    double grad[3] = {7, 7, 7};
    int32_t on = 7;
    int32_t st;
    st = rm_dynamics_rayleigh_ratio_propagate(v, s, c3, &ov, &os, &on, grad, NULL);
    CHECK(st == 0 && on == 0 && close_to(os, 0.01 / 20) && close_to(grad[0], 0.05));
    /* out_grad may be NULL; corr may be NULL */
    CHECK(rm_dynamics_rayleigh_ratio_propagate(v, s, NULL, &ov, &os, &on, NULL, NULL) == 0);
    /* NULL pointers: the status names the pointer, nothing is written */
    ov = os = 7; on = 7;
    CHECK(rm_dynamics_rayleigh_ratio_propagate(NULL, s, NULL, &ov, &os, &on, NULL, NULL) == 5 + 256 * 1);
    CHECK(rm_dynamics_rayleigh_ratio_propagate(v, NULL, NULL, &ov, &os, &on, NULL, NULL) == 5 + 256 * 2);
    CHECK(rm_dynamics_rayleigh_ratio_propagate(v, s, NULL, NULL, &os, &on, NULL, NULL) == 5 + 256 * 4);
    CHECK(rm_dynamics_rayleigh_ratio_propagate(v, s, NULL, &ov, &os, NULL, NULL, NULL) == 5 + 256 * 6);
    CHECK(ov == 7 && os == 7 && on == 7);
    st = rm_dynamics_rayleigh_ratio_propagate(v, s, bad_c, &ov, &os, &on, NULL, NULL);
    CHECK(st == RM_DYNAMICS_BAD_CORRELATION && ov == 7 && os == 7 && on == 7);
}

static void sdof_forms(void)
{
    rm_dynamics_sdof plain_sys;
    rm_dynamics_sdof_u_out so;
    rm_measured_out one;
    rm_measured_out sentinel = {7, 7, 7};
    const rm_dynamics_sdof_u sys = {{2, 0.01}, {0.05, 0}};
    const rm_dynamics_sdof_u bad = {{2, -1}, {0.05, 0}};
    const rm_dynamics_sdof_u seam = {{2, 0}, {0.99, 0.01}};
    const rm_dynamics_sdof_u on_seam = {{2, 0}, {1.0, 0.01}};
    rm_dynamics_sdof plain_in;
    double p;
    int32_t st;
    plain_in.omega = 2;
    plain_in.zeta = 0.05;
    CHECK(rm_dynamics_sdof_new(20, 0.05, &plain_sys, NULL) == 0);
    CHECK(rm_dynamics_sdof_new_u((rm_measured){20, 0.1}, (rm_measured){0.05, 0.01}, &so, NULL) == 0);
    CHECK(same_bits(so.omega.value, plain_sys.omega) && same_bits(so.zeta.value, plain_sys.zeta));
    CHECK(close_to(so.omega.std_dev, 0.1) && close_to(so.zeta.std_dev, 0.01));
    CHECK(rm_dynamics_sdof_from_mass_stiffness_u((rm_measured){1, 0.01}, (rm_measured){4, 0}, (rm_measured){0.2, 0}, &so, NULL) == 0);
    CHECK(close_to(so.omega.std_dev, 0.01) && so.omega.note == 0);
    CHECK(rm_dynamics_sdof_from_period_u((rm_measured){1, 0.01}, (rm_measured){0.05, 0}, &so, NULL) == 0);
    CHECK(close_to(so.omega.std_dev, 6.283185307179586 * 0.01) && close_to(so.zeta.std_dev, 0));
    /* the value has the bits of the plain call */
    CHECK(rm_dynamics_sdof_period(&plain_in, &p, NULL) == 0);
    CHECK(rm_dynamics_sdof_period_u(&sys, &one, NULL) == 0 && same_bits(one.value, p));
    CHECK(close_to(one.std_dev, 6.283185307179586 / 4 * 0.01) && one.note == 0);
    CHECK(rm_dynamics_sdof_damped_omega(&plain_in, &p, NULL) == 0);
    CHECK(rm_dynamics_sdof_damped_omega_u(&sys, &one, NULL) == 0 && same_bits(one.value, p));
    /* an error writes nothing */
    one = sentinel;
    st = rm_dynamics_sdof_period_u(&bad, &one, NULL);
    CHECK((st & 255) == RM_DYNAMICS_BAD_STD_DEV && one.value == 7 && one.std_dev == 7 && one.note == 7);
    CHECK((rm_dynamics_sdof_period_u(NULL, &one, NULL) & 255) == 5 && one.note == 7);
    /* the seam of damped_omega at zeta = 1: a corner with a warning, or no result */
    CHECK(rm_dynamics_sdof_damped_omega_u(&seam, &one, NULL) == 0);
    CHECK(one.note == 1 + 256 * 1 && isfinite(one.std_dev) && one.std_dev > 0);
    one = sentinel;
    st = rm_dynamics_sdof_damped_omega_u(&on_seam, &one, NULL);
    CHECK(st == RM_DYNAMICS_UNAVAILABLE && one.note == 7);
}

static void *worker(void *arg)
{
    int i;
    int *bad = (int *)arg;
    for (i = 0; i < 2000; ++i) {
        rm_measured_out o;
        double plain;
        (void)rm_dynamics_rayleigh_ratio(0.5, 0.002, 10, &plain, NULL);
        if (rm_dynamics_rayleigh_ratio_u((rm_measured){0.5, 0.01}, (rm_measured){0.002, 0}, (rm_measured){10, 0}, &o, NULL) != 0
            || !same_bits(o.value, plain) || !close_to(o.std_dev, 0.0005)) {
            *bad = 1;
        }
    }
    return NULL;
}
static void threads(void)
{
    pthread_t t[4];
    int bad[4] = {0, 0, 0, 0};
    int i;
    for (i = 0; i < 4; ++i) { CHECK(pthread_create(&t[i], NULL, worker, &bad[i]) == 0); }
    for (i = 0; i < 4; ++i) { (void)pthread_join(t[i], NULL); CHECK(bad[i] == 0); }
}

int main(int argc, char **argv)
{
    if (argc < 2) {
        printf("usage: uncertain <uncertain_reference.tsv>\n");
        return 2;
    }
    layout();
    replay(argv[1]);
    warnings_and_errors();
    propagate_forms();
    sdof_forms();
    threads();
    printf("uncertain.c: %u checks, %s\n", checks, failed ? "FAILED" : "ok");
    return failed;
}
