/* Native Excel entry points over the C library; no numerical formulas here. */
#include <stdlib.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"
#include "ricemath_dynamics.h"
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
    operands[4].xltype = xltypeNum; operands[4].val.num = 1;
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
