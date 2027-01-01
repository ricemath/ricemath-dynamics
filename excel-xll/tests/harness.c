/* Given the XLL, when opened and called, then registration and C result bits agree. */
#include <stdio.h>
#include <math.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "ricemath_dynamics.h"
#include "harness.h"
static unsigned registrations[60];
static int failures;
static unsigned frees;
static unsigned unregisters;
static int coerce_fails;
static void check(int ok) { if (ok == 0) { ++failures; } }
static int text_is(const XLOPER12 *value, const char *text) {
    size_t n = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != n) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    static XCHAR filename[] = {3, 'x', 'l', 'l'};
    if (function == xlGetName) { result->xltype = xltypeStr; result->val.str = filename; return xlretSuccess; }
    if (function == xlFree) { ++frees; return xlretSuccess; }
    if (function == xlfUnregister) { ++unregisters; return xlretSuccess; }
    if (function == xlCoerce && coerce_fails != 0) { return 1; }
    if (function == xlCoerce && count == 2 && args[0]->xltype == xltypeMulti) { *result = *args[0]; return xlretSuccess; }
    if (function == xlfRegister && count == 10) {
        static const char *const names[] = {"FREE","CENTRAL","RAYLEIGH_COEFFICIENTS","RAYLEIGH_RATIO","ZETA_FROM_DECAY","ZETA_FROM_HALF_POWER","RAYLEIGH_DAMPING_MATRIX","MODAL_DAMPING_MATRIX","MODAL_DAMPING_RATIOS","HARMONIC_RESPONSE","RESONANCE_PEAK","MODES_WORK_LEN","MODES","NEWMARK","NEWMARK_BILINEAR","NEWMARK_MDOF_WORK_LEN","NEWMARK_MDOF","PIECEWISE_EXACT","PIECEWISE_PEAK","ENERGY_HISTORY","INPUT_ENERGY_SPECTRUM","PARTICIPATION","SRSS","CQC_CORRELATION","CQC","MODAL_TIME_HISTORY","MODAL_FORCE_FRF","MODAL_GROUND_FRF","STEP_RESPONSE","RECTANGULAR_PULSE_RESPONSE","RAMP_STEP_RESPONSE","HALF_SINE_PULSE_RESPONSE","TRIANGULAR_PULSE_RESPONSE","RESPONSE_SPECTRUM","RESPONSE_SPECTRUM_TOTAL","DUCTILITY_DEMAND","YIELD_STRENGTH_FOR_DUCTILITY","CONSTANT_DUCTILITY_SPECTRUM","FREE_U","RAYLEIGH_COEFFICIENTS_U","RAYLEIGH_RATIO_U","ZETA_FROM_DECAY_U","ZETA_FROM_HALF_POWER_U","HARMONIC_RESPONSE_U","RESONANCE_PEAK_U","CQC_CORRELATION_U","STEP_RESPONSE_U","RECTANGULAR_PULSE_RESPONSE_U","RAMP_STEP_RESPONSE_U","HALF_SINE_PULSE_RESPONSE_U","TRIANGULAR_PULSE_RESPONSE_U","SDOF_FROM_PERIOD","SDOF_FROM_MASS_STIFFNESS","SDOF_PERIOD","SDOF_DAMPED_OMEGA","SDOF_FROM_PERIOD_U","SDOF_FROM_MASS_STIFFNESS_U","SDOF_PERIOD_U","SDOF_DAMPED_OMEGA_U","VERSION"};
        static const char *const types[] = {"QBBBBB$","QBBBBBQ$","QBBBB$","QBBB$","QBBB$","QBB$","QBBBQQ$","QBQQQQ$","QBQQQ$","QBB$","QB$","QB$","QBQQ$","QBBBBBBBQ$","QBBBBBQ$","QB$","QBBQQQQQQ$","QBBBBBQ$","QBBBQ$","QBBBQ$","QBBBQQ$","QBQQQ$","QQ$","QBB$","QBBQQ$","QBBBBQQQQ$","QBBBQQQ$","QBBBQQQ$","QBBB$","QBBBB$","QBBBB$","QBBBB$","QBBBB$","QBBBQQ$","QBBBQQ$","QBBBBBQ$","QBBBBBQ$","QBBBBBQQ$","QBBBBBBBBBB$","QBBBBBBBB$","QBBBBBB$","QBBBBB$","QBBBB$","QBBBB$","QBB$","QBBBB$","QBBBBBB$","QBBBBBBBB$","QBBBBBBBB$","QBBBBBBBB$","QBBBBBBBB$","QBB$","QBBB$","QBB$","QBB$","QBBBB$","QBBBBBB$","QBBBB$","QBBBB$","Q$"};
        char name[80];
        for (size_t i = 0; i < 60; ++i) {
            int written = snprintf(name, sizeof name, "DYNAMICS.%s", names[i]);
            if (written > 0 && (size_t)written < sizeof name && text_is(args[3], name)) {
                ++registrations[i]; check(text_is(args[2], types[i])); check(text_is(args[6], "ricemath dynamics"));
                result->xltype = xltypeNum; result->val.num = (double)(i + 1); return xlretSuccess;
            }
        }
    }
    ++failures; return 1;
}
int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0;
    memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y); return x == y;
}
static void equal(const XLOPER12 *result, const double *expected, size_t n, int rows, int columns) {
    check(result != NULL);
    if (result == NULL) { return; }
    check(result->xltype == (n == 1 ? xltypeNum : xltypeMulti));
    if (n == 1) { check(same_bits(result->val.num, expected[0])); return; }
    if (result->xltype != xltypeMulti) { return; }
    check(result->val.array.rows == rows && result->val.array.columns == columns);
    if (result->val.array.rows != rows || result->val.array.columns != columns || result->val.array.lparray == NULL) { return; }
    for (size_t i = 0; i < n; ++i) { check(result->val.array.lparray[i].xltype == xltypeNum); check(same_bits(result->val.array.lparray[i].val.num, expected[i])); }
}
static void invalid(const XLOPER12 *result) { check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum); }
/* Given integer B arguments, reject fractions, nonfinite values and values above 2^53. */
static void integer_checks(HMODULE module) {
    const double above[] = {9007199254740994.0}; const double edge[] = {9007199254740992.0}; double scratch = 0;
    check(oversized_integer(11,above,1)); check(oversized_integer(15,above,1));
    check(!oversized_integer(4,above,1)); check(!oversized_integer(11,edge,1)); check(!oversized_integer(11,above,0));
    const char none[] = "-"; const char malformed[] = "0123";
    check(decode(none,&scratch,1) == 0); check(decode(malformed,&scratch,1) == SIZE_MAX);
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double); } entry = {.address = GetProcAddress(module,"xll_modes_work_len")};
    check(entry.call != NULL);
    if (entry.call != NULL) { invalid(entry.call(above[0])); invalid(entry.call(-1)); invalid(entry.call(1.5)); invalid(entry.call(NAN)); invalid(entry.call(INFINITY)); }
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double,double,double); } decay = {.address = GetProcAddress(module,"xll_zeta_from_decay")};
    check(decay.call != NULL);
    if (decay.call != NULL) { invalid(decay.call(2,1,4294967296.0)); invalid(decay.call(2,1,1.5)); }
}
/* Given a range, preserve row order and reject malformed or nonnumeric operands. */
static void range_checks(HMODULE module) {
    union { FARPROC address; XLOPER12 *(WINAPI *call)(XLOPER12 *); } entry = {.address = GetProcAddress(module,"xll_srss")};
    check(entry.call != NULL); if (entry.call == NULL) { return; }
    XLOPER12 cells[4] = {0}; const double input[] = {1,2,3,4}; double expected = 0;
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = input[i]; }
    XLOPER12 range = {.val.array = {cells,2,2}, .xltype = xltypeMulti};
    check(rm_dynamics_srss(input,4,&expected,NULL) == 0); equal(entry.call(&range),&expected,1,1,1);
    range.val.array.lparray[1].xltype = xltypeStr; invalid(entry.call(&range));
    range.val.array.rows = INT32_MAX; range.val.array.columns = INT32_MAX; invalid(entry.call(&range));
    coerce_fails = 1; const XLOPER12 *refused = entry.call(&range);
    check(refused != NULL && refused->xltype == xltypeErr && refused->val.err == xlerrValue); coerce_fails = 0;
}
int main(int argc, char **argv) {
    WCHAR path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { (void)printf("LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *Lifecycle)(void);
    typedef XLOPER12 *(WINAPI *FreeUdf)(double, double, double, double, double);
    typedef XLOPER12 *(WINAPI *CentralUdf)(double, double, double, double, double, XLOPER12 *);
    typedef XLOPER12 *(WINAPI *CoefficientsUdf)(double, double, double, double);
    typedef XLOPER12 *(WINAPI *RatioUdf)(double, double, double);
    union { FARPROC address; Lifecycle call; } open_entry = {.address = GetProcAddress(module, "xlAutoOpen")};
    Lifecycle open = open_entry.call;
    union { FARPROC address; Lifecycle call; } close_entry = {.address = GetProcAddress(module, "xlAutoClose")};
    Lifecycle close = close_entry.call;
    union { FARPROC address; FreeUdf call; } free_udf_entry = {.address = GetProcAddress(module, "xll_free_response")};
    FreeUdf free_udf = free_udf_entry.call;
    union { FARPROC address; CentralUdf call; } central_udf_entry = {.address = GetProcAddress(module, "xll_central_difference")};
    CentralUdf central_udf = central_udf_entry.call;
    union { FARPROC address; CoefficientsUdf call; } coefficients_entry = {.address = GetProcAddress(module, "xll_rayleigh_coefficients")};
    CoefficientsUdf coefficients = coefficients_entry.call;
    union { FARPROC address; RatioUdf call; } ratio_entry = {.address = GetProcAddress(module, "xll_rayleigh_ratio")};
    RatioUdf ratio = ratio_entry.call;
    if (open == NULL || close == NULL || free_udf == NULL || central_udf == NULL || coefficients == NULL || ratio == NULL) { return 1; }
    check(open() == 1);
    /* Given the C version, when called as a cell, then text and repeated calls agree. */
    union { FARPROC address; XLOPER12 *(WINAPI *call)(void); } version_entry =
        {.address = GetProcAddress(module, "xll_version")};
    check(version_entry.call != NULL);
    if (version_entry.call != NULL) {
        check(text_is(version_entry.call(), rm_dynamics_version()));
        check(text_is(version_entry.call(), rm_dynamics_version()));
    }
    for (size_t i = 0; i < 60; ++i) { check(registrations[i] == 1); }
    rm_dynamics_sdof sys = {2, 0.05}; double expected[12] = {0};
    check(rm_dynamics_free_response(&sys, 1, 0.2, 0.3, expected, NULL) == 0);
    equal(free_udf(2, 0.05, 1, 0.2, 0.3), expected, 3, 1, 3); invalid(free_udf(0, 0, 1, 0, 1));
    check(rm_dynamics_rayleigh_coefficients(2, 5, 0.02, 0.05, expected, NULL) == 0);
    equal(coefficients(2, 5, 0.02, 0.05), expected, 2, 1, 2); invalid(coefficients(2, 2, 0.02, 0.05));
    check(rm_dynamics_rayleigh_ratio(0.1, 0.02, 3, expected, NULL) == 0);
    equal(ratio(0.1, 0.02, 3), expected, 1, 1, 1); invalid(ratio(0.1, 0.02, 0));
    const double p[] = {1, 2, 3, 4}; const double init[] = {1, 0.2}; XLOPER12 cells[4] = {0};
    for (size_t i = 0; i < 4; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = p[i]; }
    XLOPER12 range = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    check(rm_dynamics_central_difference(&sys, 0.1, p, 4, init, expected, NULL) == 0);
    equal(central_udf(2, 0.05, 0.1, 1, 0.2, &range), expected, 12, 12, 1);
    invalid(central_udf(0, 0, 0.1, 1, 0.2, &range));
    const XLOPER12 *unstable = central_udf(2, 0, 2, 1, 0, &range);
    check(unstable->xltype == xltypeErr && unstable->val.err == xlerrValue);
    range.val.array.lparray[1].xltype = xltypeStr; invalid(central_udf(2, 0, 0.1, 1, 0, &range));
    coerce_fails = 1; const XLOPER12 *bad_range = central_udf(2, 0, 0.1, 1, 0, &range);
    check(bad_range->xltype == xltypeErr && bad_range->val.err == xlerrValue); coerce_fails = 0;
    range.val.array.rows = INT32_MAX; range.val.array.columns = INT32_MAX; invalid(central_udf(2, 0, 0.1, 1, 0, &range));
    range.val.array.rows = 0; invalid(central_udf(2, 0, 0.1, 1, 0.2, &range));
    check(frees == 7); integer_checks(module); range_checks(module); check(argc >= 3 && replay(module, argv[2]) == 0); check(docs_check(module) == 0); check(uncertain_check(module) == 0); check(close() == 1); check(unregisters == 60); check(FreeLibrary(module) != 0);
    (void)printf("XLL harness: 60 registrations, native C bit comparisons; %d failures\n", failures);
    return failures != 0;
}
