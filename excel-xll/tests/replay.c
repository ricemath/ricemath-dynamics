/* Given native f64 rows, when each registered UDF runs, then all result bits agree. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const required[] = {     "free_response",     "central_difference",     "rayleigh_coefficients",     "rayleigh_ratio",     "zeta_from_decay",     "zeta_from_half_power",     "rayleigh_damping_matrix",     "modal_damping_matrix",     "modal_damping_ratios",     "harmonic_response",     "resonance_peak",     "modes_work_len",     "modes",     "newmark",     "newmark_bilinear",     "newmark_mdof_work_len",     "newmark_mdof",     "piecewise_exact",     "piecewise_peak",     "energy_history",     "input_energy_spectrum",     "participation",     "srss",     "cqc_correlation",     "cqc",     "modal_time_history",     "modal_force_frf",     "modal_ground_frf",     "step_response",     "rectangular_pulse_response",     "ramp_step_response",     "half_sine_pulse_response",     "triangular_pulse_response",     "response_spectrum",     "response_spectrum_total",     "ductility_demand",     "yield_strength_for_ductility",     "constant_ductility_spectrum", }; 
static const char *const registered_names[] = {
#define X(name, id, shape, args, help) #name,
#include "udf_list.h"
#undef X
};
static XLOPER12 slice(XLOPER12 *cells, size_t offset, size_t n) {
    XLOPER12 q = {.val.array = {cells+offset, (int32_t)n, 1}, .xltype = xltypeMulti}; return q;
}
#define CALL(signature, arguments) \
    union { FARPROC address; XLOPER12 *(WINAPI *call) signature; } entry = {.address = address}; \
    return entry.call arguments
static XLOPER12 *invoke(HMODULE module, unsigned f, const double *a, size_t na, XLOPER12 *cells) {
    char procedure[96];
    int written = snprintf(procedure,sizeof procedure,"xll_%s",required[f]);
    if (written < 0 || (size_t)written >= sizeof procedure) { return NULL; }
    FARPROC address = GetProcAddress(module,procedure);
    if (address == NULL) { return NULL; }
    switch (f) {
    case 0: { CALL((double,double,double,double,double),(a[0],a[1],a[2],a[3],a[4])); }
    case 1: { XLOPER12 q = slice(cells,5,na-5); CALL((double,double,double,double,double,XLOPER12 *),(a[0],a[1],a[2],a[3],a[4],&q)); }
    case 2: { CALL((double,double,double,double),(a[0],a[1],a[2],a[3])); }
    case 3: { CALL((double,double,double),(a[0],a[1],a[2])); }
    default: return NULL;
    }
}
static XLOPER12 *invoke_0(FARPROC address, unsigned f, const double *a, size_t na, XLOPER12 *cells) {
    (void)na; (void)cells;
    switch (f) {
case 4: { CALL((double, double, double), (a[0], a[1], a[2])); }
case 5: { CALL((double, double), (a[0], a[1])); }
case 6: { size_t offset = 3; size_t n = (size_t)a[2]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,nn); offset += nn; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; CALL((double, double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], &q0, &q1)); }
case 7: { size_t offset = 1; size_t n = (size_t)a[0]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,nn); offset += nn; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; XLOPER12 q2 = slice(cells,offset,n); offset += n; XLOPER12 q3 = slice(cells,offset,n); offset += n; CALL((double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], &q0, &q1, &q2, &q3)); }
case 8: { size_t offset = 1; size_t n = (size_t)a[0]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,nn); offset += nn; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; XLOPER12 q2 = slice(cells,offset,n); offset += n; CALL((double, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], &q0, &q1, &q2)); }
case 9: { CALL((double, double), (a[0], a[1])); }
case 10: { CALL((double), (a[0])); }
case 11: { CALL((double), (a[0])); }
case 12: { size_t offset = 1; size_t n = (size_t)a[0]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,nn); offset += nn; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; CALL((double, XLOPER12 *, XLOPER12 *), (a[0], &q0, &q1)); }
    default: return NULL;
    }
}
static XLOPER12 *invoke_1(FARPROC address, unsigned f, const double *a, size_t na, XLOPER12 *cells) {
    (void)na; (void)cells;
    switch (f) {
case 13: { size_t offset = 7; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, double, double, double, XLOPER12 *), (a[0], a[1], a[2], a[3], a[4], a[5], a[6], &q0)); }
case 14: { size_t offset = 5; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, double, XLOPER12 *), (a[0], a[1], a[2], a[3], a[4], &q0)); }
case 15: { CALL((double), (a[0])); }
case 16: { size_t offset = 2; size_t n = (size_t)a[0]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,nn); offset += nn; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; XLOPER12 q2 = slice(cells,offset,nn); offset += nn; XLOPER12 q3 = slice(cells,offset,n); offset += n; XLOPER12 q4 = slice(cells,offset,n); offset += n; XLOPER12 q5 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], a[1], &q0, &q1, &q2, &q3, &q4, &q5)); }
case 17: { size_t offset = 5; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, double, XLOPER12 *), (a[0], a[1], a[2], a[3], a[4], &q0)); }
case 18: { size_t offset = 3; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, XLOPER12 *), (a[0], a[1], a[2], &q0)); }
case 19: { size_t offset = 3; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, XLOPER12 *), (a[0], a[1], a[2], &q0)); }
case 20: { size_t offset = 3; size_t n = (size_t)a[2]; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], &q0, &q1)); }
case 21: { size_t offset = 1; size_t n = (size_t)a[0]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,nn); offset += nn; XLOPER12 q1 = slice(cells,offset,n); offset += n; XLOPER12 q2 = slice(cells,offset,n); offset += n; CALL((double, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], &q0, &q1, &q2)); }
    default: return NULL;
    }
}
static XLOPER12 *invoke_2(FARPROC address, unsigned f, const double *a, size_t na, XLOPER12 *cells) {
    (void)na; (void)cells;
    switch (f) {
case 22: { size_t offset = 0; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((XLOPER12 *), (&q0)); }
case 23: { CALL((double, double), (a[0], a[1])); }
case 24: { size_t offset = 2; size_t n = (size_t)a[1]; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,n); offset += n; CALL((double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], &q0, &q1)); }
case 25: { size_t offset = 4; size_t n = (size_t)a[2]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; XLOPER12 q2 = slice(cells,offset,n); offset += n; XLOPER12 q3 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], a[3], &q0, &q1, &q2, &q3)); }
case 26: { size_t offset = 3; size_t n = (size_t)a[2]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; XLOPER12 q2 = slice(cells,offset,n); offset += n; CALL((double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], &q0, &q1, &q2)); }
case 27: { size_t offset = 3; size_t n = (size_t)a[2]; size_t nn = n*n; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,nn); offset += nn; XLOPER12 q2 = slice(cells,offset,n); offset += n; CALL((double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], &q0, &q1, &q2)); }
case 28: { CALL((double, double, double), (a[0], a[1], a[2])); }
case 29: { CALL((double, double, double, double), (a[0], a[1], a[2], a[3])); }
case 30: { CALL((double, double, double, double), (a[0], a[1], a[2], a[3])); }
    default: return NULL;
    }
}
static XLOPER12 *invoke_3(FARPROC address, unsigned f, const double *a, size_t na, XLOPER12 *cells) {
    (void)na; (void)cells;
    switch (f) {
case 31: { CALL((double, double, double, double), (a[0], a[1], a[2], a[3])); }
case 32: { CALL((double, double, double, double), (a[0], a[1], a[2], a[3])); }
case 33: { size_t offset = 3; size_t n = (size_t)a[2]; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], &q0, &q1)); }
case 34: { size_t offset = 3; size_t n = (size_t)a[2]; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], &q0, &q1)); }
case 35: { size_t offset = 5; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, double, XLOPER12 *), (a[0], a[1], a[2], a[3], a[4], &q0)); }
case 36: { size_t offset = 5; XLOPER12 q0 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, double, XLOPER12 *), (a[0], a[1], a[2], a[3], a[4], &q0)); }
case 37: { size_t offset = 5; size_t n = (size_t)a[4]; XLOPER12 q0 = slice(cells,offset,n); offset += n; XLOPER12 q1 = slice(cells,offset,na-offset); offset += na-offset; CALL((double, double, double, double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], a[2], a[3], a[4], &q0, &q1)); }
    default: return NULL;
    }
}
static XLOPER12 *dispatch_replay(HMODULE module, unsigned f, const double *a, size_t na, XLOPER12 *cells) {
    if (f < 4) { return invoke(module,f,a,na,cells); }
    char procedure[96]; int written = snprintf(procedure,sizeof procedure,"xll_%s",required[f]);
    if (written < 0 || (size_t)written >= sizeof procedure) { return NULL; }
    FARPROC address = GetProcAddress(module,procedure);
    if (address == NULL) { return NULL; }
    if (f < 13) { return invoke_0(address,f,a,na,cells); }
    if (f < 22) { return invoke_1(address,f,a,na,cells); }
    if (f < 31) { return invoke_2(address,f,a,na,cells); }
    return invoke_3(address,f,a,na,cells);
}
#undef CALL
static size_t decode(char *text, double *out, size_t capacity) {
    if (strcmp(text,"-") == 0) { return 0; }
    size_t n = 0;
    while (*text != '\0') {
        char *end = NULL; uint64_t bits = strtoull(text,&end,16);
        if (end-text != 16 || n == capacity || (*end != ',' && *end != '\0')) { return SIZE_MAX; }
        memcpy(out+n,&bits,sizeof bits); ++n;
        text = *end == ',' ? end+1 : end;
    }
    return n;
}
struct Replay { size_t rows, compared, single_precision, oversized, absent, differences, successful[38]; };
static int matches(const XLOPER12 *value, const double *expected, size_t n, int code) {
    if (value == NULL) { return 0; }
    if (code != 0) { int kind = rm_dynamics_error_kind(code); return value->xltype == xltypeErr && value->val.err == (kind == 1 || kind == 4 ? xlerrNum : xlerrValue); }
    if (n == 1) { return value->xltype == xltypeNum && same_bits(value->val.num,expected[0]); }
    if (value->xltype != xltypeMulti || (size_t)value->val.array.rows*(size_t)value->val.array.columns != n || value->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < n; ++i) { if (value->val.array.lparray[i].xltype != xltypeNum || !same_bits(value->val.array.lparray[i].val.num,expected[i])) { return 0; } } return 1;
}
static int registered(unsigned f) {
    for (size_t i = 0; i < sizeof registered_names/sizeof registered_names[0]; ++i) { if (strcmp(required[f],registered_names[i]) == 0) { return 1; } } return 0;
}
static int replay_line(HMODULE module, char *line, struct Replay *stats, double *a, double *expected, XLOPER12 *cells) {
    char *fields[8] = {0}; char *save = NULL;
    for (size_t i = 0; i < 8; ++i) { fields[i] = strtok_r(i == 0 ? line : NULL,"\t\r\n",&save); if (fields[i] == NULL) { return 0; } }
    if (strcmp(fields[0],"R") != 0) { return 0; }
    ++stats->rows;
    if (strcmp(fields[1],"f32") == 0) { ++stats->single_precision; return 1; }
    if (strcmp(fields[1],"f64") != 0) { return 0; }
    unsigned f = (unsigned)strtoul(fields[2],NULL,10);
    if (f >= 38) { return 0; }
    if (!registered(f)) { ++stats->absent; return 1; }
    size_t na = decode(fields[4],a,65536); size_t ne = decode(fields[5],expected,65536);
    if (na == SIZE_MAX || ne == SIZE_MAX) { return 0; }
    /* Exact exception: work-length rows whose integer input exceeds 2^53 cannot use Excel B. */
    if ((f == 11 || f == 15) && na == 1 && a[0] > 9007199254740992.0) { ++stats->oversized; return 1; }
    for (size_t i = 0; i < na; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = a[i]; }
    int code = (int)strtol(fields[6],NULL,10);
    const XLOPER12 *value = dispatch_replay(module,f,a,na,cells);
    ++stats->compared;
    if (!matches(value,expected,ne,code)) { ++stats->differences; if (stats->differences <= 10) { (void)printf("XLL difference: %s %s status %d\n",required[f],fields[3],code); } }
    else if (code == 0) { ++stats->successful[f]; }
    return 1;
}
static int replay(HMODULE module, const char *path) {
    FILE *input = fopen(path,"r");
    if (input == NULL) { (void)printf("XLL replay: missing results file\n"); return 1; }
    char *line = malloc(4194304); double *a = calloc(65536,sizeof *a); double *expected = calloc(65536,sizeof *expected); XLOPER12 *cells = calloc(65536,sizeof *cells);
    if (line == NULL || a == NULL || expected == NULL || cells == NULL) { free(line); free(a); free(expected); free(cells); (void)fclose(input); return 1; }
    struct Replay stats = {0}; size_t end = SIZE_MAX; int ok = 1;
    while (fgets(line,4194304,input) != NULL) {
        if (end != SIZE_MAX) { ok = 0; break; }
        if (strncmp(line,"END ",4) == 0) { end = (size_t)strtoull(line+4,NULL,10); }
        else if (!replay_line(module,line,&stats,a,expected,cells)) { ok = 0; break; }
    }
    if (ferror(input) || end != stats.rows || stats.differences != 0) { ok = 0; }
    for (unsigned f = 0; f < 38; ++f) { if (!registered(f) || stats.successful[f] == 0) { (void)printf("XLL missing export coverage: rm_dynamics_%s\n",required[f]); ok = 0; } }
    (void)printf("XLL replay: %llu f64 rows, %llu f32 rows, %llu integers above 2^53, %llu unregistered, %llu differences\n",(unsigned long long)stats.compared,(unsigned long long)stats.single_precision,(unsigned long long)stats.oversized,(unsigned long long)stats.absent,(unsigned long long)stats.differences);
    free(line); free(a); free(expected); free(cells); (void)fclose(input); return !ok;
}
