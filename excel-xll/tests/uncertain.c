/* Given tests/data/uncertain_reference.tsv, when the _U functions run, then value and std_dev agree with it. */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_dynamics.h"
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include "harness.h"
#define MAX_VALUES 8
#define UNCERTAIN_PATH "tests/data/uncertain_reference.tsv"
typedef XLOPER12 *(WINAPI *Call2)(double, double);
typedef XLOPER12 *(WINAPI *Call3)(double, double, double);
typedef XLOPER12 *(WINAPI *Call4)(double, double, double, double);
typedef XLOPER12 *(WINAPI *Call5)(double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call6)(double, double, double, double, double, double);
typedef XLOPER12 *(WINAPI *Call8)(double, double, double, double, double, double, double, double);
static int close_to(double a, double b, double tolerance) {
    double scale = fmax(1.0, fmax(fabs(a), fabs(b)));
    return fabs(a - b) <= tolerance * scale;
}
/* Parse a comma list of numbers; the count is returned. */
static size_t numbers(const char *text, double *out) {
    size_t n = 0;
    const char *at = text;
    while (n < MAX_VALUES && *at != 0 && *at != '\t') {
        char *end = NULL;
        out[n++] = strtod(at, &end);
        if (*end != ',') { break; }
        at = end + 1;
    }
    return n;
}
/* Call the UDF with the values (and the exact count), then the std_dev of each value. */
static XLOPER12 *run(HMODULE module, const char *symbol, const double *a, size_t arity) {
    union { FARPROC address; Call2 two; Call3 three; Call4 four; Call5 five; Call6 six; Call8 eight; } entry = {.address = GetProcAddress(module, symbol)};
    if (entry.address == NULL) { return NULL; }
    switch (arity) {
    case 2: return entry.two(a[0], a[1]);
    case 3: return entry.three(a[0], a[1], a[2]);
    case 4: return entry.four(a[0], a[1], a[2], a[3]);
    case 5: return entry.five(a[0], a[1], a[2], a[3], a[4]);
    case 6: return entry.six(a[0], a[1], a[2], a[3], a[4], a[5]);
    case 8: return entry.eight(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]);
    default: return NULL;
    }
}
struct expected { const char *name; const char *line; size_t output; double value; double std_dev; double second; };
static int judge_critical(const XLOPER12 *result, const char *line) {
    int refused = result != NULL && result->xltype == xltypeErr;
    if (refused == 0) { (void)printf("uncertain: no error: %s\n", line); }
    return refused == 0;
}
static int row_differs(const XLOPER12 *row, struct expected e) {
    if (row[0].xltype != xltypeNum || row[1].xltype != xltypeNum || row[2].xltype != xltypeStr) { return 1; }
    return !close_to(row[0].val.num, e.value, 1e-9) || !close_to(row[1].val.num, e.std_dev, 1e-8);
}
static int judge(const XLOPER12 *result, struct expected e) {
    if (strcmp(e.name, "sdof_damped_omega") == 0 && e.second == 1) { return judge_critical(result, e.line); } /* critical damping: no slope */
    if (result == NULL || result->xltype != xltypeMulti || result->val.array.columns != 3 || (size_t)result->val.array.rows <= e.output) {
        (void)printf("uncertain: no result rows: %s\n", e.line); return 1;
    }
    int bad = row_differs(result->val.array.lparray + 3 * e.output, e);
    if (bad != 0) { (void)printf("uncertain: differs: %s\n", e.line); }
    return bad;
}
static int check_row(HMODULE module, const char *line) {
    char name[64] = "";
    size_t n = strcspn(line, "\t");
    if (n == 0 || n >= sizeof name) { return 1; }
    memcpy(name, line, n); name[n] = 0;
    int decay = strcmp(name, "zeta_from_decay_3") == 0;
    if (strcmp(name, "sdof_new") == 0) { return 0; } /* no function: omega and zeta are the system */
    if (decay) { memcpy(name, "zeta_from_decay", sizeof "zeta_from_decay"); }
    char symbol[96];
    (void)snprintf(symbol, sizeof symbol, "xll_%s_u", name);
    const char *field = line + n + 1;
    size_t output = (size_t)strtol(field, NULL, 10);
    field = strchr(field, '\t'); if (field == NULL) { return 1; }
    double x[MAX_VALUES] = {0}; double grad[MAX_VALUES] = {0};
    size_t count = numbers(++field, x);
    field = strchr(field, '\t'); if (field == NULL) { return 1; }
    double value = strtod(++field, NULL);
    field = strchr(field, '\t'); if (field == NULL) { return 1; }
    if (numbers(++field, grad) != count) { return 1; }
    double args[MAX_VALUES] = {0}; double variance = 0; size_t k = 0;
    for (size_t i = 0; i < count; ++i) { args[k++] = x[i]; }
    if (decay) { args[k++] = 3; }
    for (size_t i = 0; i < count; ++i) {
        double deviation = 1e-7 * (fabs(x[i]) + 1);
        args[k++] = deviation; variance += (grad[i] * deviation) * (grad[i] * deviation);
    }
    return judge(run(module, symbol, args, k), (struct expected){name, line, output, value, sqrt(variance), x[1]});
}
static int is_error(const XLOPER12 *result, int32_t code) { return result != NULL && result->xltype == xltypeErr && result->val.err == code; }
/* Exact inputs give std_dev 0 and the plain bits; a bad std_dev is #NUM!; a near limit is a note. */
static int extra_checks(HMODULE module) {
    int bad = 0;
    const double exact[] = {0.5, 0.002, 10, 0, 0, 0};
    const XLOPER12 *r = run(module, "xll_rayleigh_ratio_u", exact, 6);
    double plain = 0;
    bad |= rm_dynamics_rayleigh_ratio(0.5, 0.002, 10, &plain, NULL) != 0;
    bad |= r == NULL || r->xltype != xltypeMulti || !same_bits(r->val.array.lparray[0].val.num, plain) || r->val.array.lparray[1].val.num != 0;
    bad |= r == NULL || r->xltype != xltypeMulti || r->val.array.lparray[2].xltype != xltypeStr || r->val.array.lparray[2].val.str[0] != 0;
    const double negative[] = {9, 11, -1, 0};
    bad |= !is_error(run(module, "xll_zeta_from_half_power_u", negative, 4), xlerrNum);
    const double infinite[] = {9, 11, 0, INFINITY};
    bad |= !is_error(run(module, "xll_zeta_from_half_power_u", infinite, 4), xlerrNum);
    const double refused[] = {11, 9, 0.1, 0.1};
    bad |= !is_error(run(module, "xll_zeta_from_half_power_u", refused, 4), xlerrNum);
    const double close_pair[] = {1, 0.01, 0, 0.006};
    r = run(module, "xll_cqc_correlation_u", close_pair, 4);
    bad |= r == NULL || r->xltype != xltypeMulti || r->val.array.lparray[2].val.str[0] == 0;
    /* The plain SDOF functions: the value of the C library, and #NUM! for an invalid input. */
    const double sys_pair[] = {2, 0.05}; const double period_in[] = {1, 0.05}; const double mks_in[] = {1.5, 6, 0.3};
    double period = 0; rm_dynamics_sdof sys = {2, 0.05};
    bad |= rm_dynamics_sdof_period(&sys, &period, NULL) != 0;
    r = run(module, "xll_sdof_period", sys_pair, 2);
    bad |= r == NULL || r->xltype != xltypeNum || !same_bits(r->val.num, period);
    double damped = 0; bad |= rm_dynamics_sdof_damped_omega(&sys, &damped, NULL) != 0;
    r = run(module, "xll_sdof_damped_omega", sys_pair, 2);
    bad |= r == NULL || r->xltype != xltypeNum || !same_bits(r->val.num, damped);
    rm_dynamics_sdof made = {0}; bad |= rm_dynamics_sdof_from_period(period_in[0], period_in[1], &made, NULL) != 0;
    r = run(module, "xll_sdof_from_period", period_in, 2);
    bad |= r == NULL || r->xltype != xltypeMulti || r->val.array.columns != 2 || !same_bits(r->val.array.lparray[0].val.num, made.omega) || !same_bits(r->val.array.lparray[1].val.num, made.zeta);
    bad |= rm_dynamics_sdof_from_mass_stiffness(mks_in[0], mks_in[1], mks_in[2], &made, NULL) != 0;
    r = run(module, "xll_sdof_from_mass_stiffness", mks_in, 3);
    bad |= r == NULL || r->xltype != xltypeMulti || r->val.array.columns != 2 || !same_bits(r->val.array.lparray[0].val.num, made.omega) || !same_bits(r->val.array.lparray[1].val.num, made.zeta);
    const double bad_omega[] = {-1, 0.05}; const double bad_period[] = {0, 0.05}; const double bad_k[] = {1, 0, 0};
    bad |= !is_error(run(module, "xll_sdof_period", bad_omega, 2), xlerrNum);
    bad |= !is_error(run(module, "xll_sdof_damped_omega", bad_omega, 2), xlerrNum);
    bad |= !is_error(run(module, "xll_sdof_from_period", bad_period, 2), xlerrNum);
    bad |= !is_error(run(module, "xll_sdof_from_mass_stiffness", bad_k, 3), xlerrNum);
    if (bad != 0) { (void)printf("uncertain: an extra check failed\n"); }
    return bad;
}
/* Return 0 when every reference row of an XLL function agrees. */
int uncertain_check(HMODULE module) {
    FILE *file = fopen(UNCERTAIN_PATH, "rb");
    if (file == NULL) { (void)printf("uncertain: cannot open %s\n", UNCERTAIN_PATH); return 1; }
    char line[1024]; int bad = 0; unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#' || line[0] == '\n') { continue; }
        bad |= check_row(module, line); ++rows;
    }
    (void)fclose(file);
    if (rows < 40) { (void)printf("uncertain: too few rows\n"); bad = 1; }
    return bad | extra_checks(module);
}
