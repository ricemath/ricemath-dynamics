/* Given docs/excel-xll.md, when the harness runs, then the example block and the id list equal the XLL. */
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include "harness.h"
#define DOC_PATH "docs/excel-xll.md"
#define DOC_LINES 4
#define DOC_WIDTH 96
static const char *const doc_ids[] = {
#define X(name, id, shape, args, help) #id,
#include "udf_list.h"
#undef X
};
/* Print the first cell of an UDF result with 12 significant digits, or its error text. */
static void doc_cell(char *line, const XLOPER12 *value) {
    const XLOPER12 *cell = value;
    if (value != NULL && value->xltype == xltypeMulti && value->val.array.lparray != NULL) { cell = value->val.array.lparray; }
    if (cell == NULL) { (void)snprintf(line, 32, "no result"); return; }
    if (cell->xltype == xltypeNum) { (void)snprintf(line, 32, "%.12g", cell->val.num); return; }
    (void)snprintf(line, 32, "%s", cell->xltype == xltypeErr && cell->val.err == xlerrNum ? "#NUM!" : "#VALUE!");
}
static void doc_example(HMODULE module, char lines[DOC_LINES][DOC_WIDTH]) {
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double, double, double); } ratio = {.address = GetProcAddress(module, "xll_rayleigh_ratio")};
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double, double); } peak = {.address = GetProcAddress(module, "xll_harmonic_response")};
    union { FARPROC address; XLOPER12 *(WINAPI *call)(double, double, double); } step = {.address = GetProcAddress(module, "xll_step_response")};
    for (size_t i = 0; i < DOC_LINES; ++i) { lines[i][0] = 0; }
    if (ratio.call == NULL || peak.call == NULL || step.call == NULL) { return; }
    char value[32];
    doc_cell(value, ratio.call(0.1, 0.02, 3)); (void)snprintf(lines[0], DOC_WIDTH, "=DYNAMICS.RAYLEIGH_RATIO(0.1, 0.02, 3) -> %s", value);
    doc_cell(value, peak.call(0.05, 0.5)); (void)snprintf(lines[1], DOC_WIDTH, "=DYNAMICS.HARMONIC_RESPONSE(0.05, 0.5) -> %s", value);
    doc_cell(value, step.call(2, 0.05, 1)); (void)snprintf(lines[2], DOC_WIDTH, "=DYNAMICS.STEP_RESPONSE(2, 0.05, 1) -> %s", value);
    doc_cell(value, ratio.call(0.1, 0.02, 0)); (void)snprintf(lines[3], DOC_WIDTH, "=DYNAMICS.RAYLEIGH_RATIO(0.1, 0.02, 0) -> %s", value);
}
static int doc_has(const char *text, const char *needle) {
    size_t n = strlen(needle);
    for (const char *at = strstr(text, needle); at != NULL; at = strstr(at + 1, needle)) {
        char next = at[n];
        if (!((next >= 'A' && next <= 'Z') || next == '_' || (next >= '0' && next <= '9'))) { return 1; }
    }
    return 0;
}
/* Read the whole document before checking its contents. */
static const char *doc_read(char *text, size_t capacity) {
    FILE *file = fopen(DOC_PATH, "rb");
    if (file == NULL) { (void)printf("docs: cannot open %s\n", DOC_PATH); return NULL; }
    size_t size = fread(text, 1, capacity - 1, file);
    int read_failed = ferror(file) != 0 || size == capacity - 1;
    (void)fclose(file); text[size] = 0;
    if (read_failed != 0) { (void)printf("docs: cannot read complete document %s\n", DOC_PATH); return NULL; }
    return text;
}
static int doc_check_ids(const char *text) {
    int bad = 0;
    for (size_t i = 0; i < sizeof doc_ids / sizeof doc_ids[0]; ++i) {
        char name[96]; int w = snprintf(name, sizeof name, "DYNAMICS.%s", doc_ids[i]);
        if (w <= 0 || !doc_has(text, name)) { (void)printf("docs: id missing: DYNAMICS.%s\n", doc_ids[i]); bad = 1; }
    }
    return bad;
}
/* Print the first differing example line, preserving its document text. */
static int doc_check_example(HMODULE module, const char *text) {
    int bad = 0;
    char expected[DOC_LINES][DOC_WIDTH];
    doc_example(module, expected);
    for (size_t i = 0; i < DOC_LINES; ++i) { (void)puts(expected[i]); }
    const char *marker = strstr(text, "<!-- expected output of the XLL harness example -->");
    const char *fence = marker == NULL ? NULL : strstr(marker, "```text");
    if (fence == NULL) { (void)printf("docs: marker or text block missing\n"); return 1; }
    const char *cursor = fence + 7;
    if (*cursor == '\r') { ++cursor; }
    if (*cursor != '\n') { (void)printf("docs: text block opening line differs\n"); return 1; }
    ++cursor;
    for (size_t i = 0; i < DOC_LINES; ++i) {
        const char *end = strchr(cursor, '\n');
        size_t n = end == NULL ? strlen(cursor) : (size_t)(end - cursor);
        if (n > 0 && cursor[n - 1] == '\r') { --n; }
        if (expected[i][0] == 0 || strlen(expected[i]) != n || strncmp(expected[i], cursor, n) != 0) {
            (void)printf("docs: line %u differs\n  document: %.*s\n  xll:      %s\n", (unsigned)(i + 1), (int)n, cursor, expected[i]); bad = 1; break;
        }
        cursor = end == NULL ? cursor + n : end + 1;
    }
    if (bad == 0 && strncmp(cursor, "```", 3) != 0) { (void)printf("docs: example block has extra lines\n"); bad = 1; }
    return bad;
}
/* Return 0 when the document matches the registered ids and exported UDFs. */
int docs_check(HMODULE module) {
    static char text[1 << 18];
    if (doc_read(text, sizeof text) == NULL) { return 1; }
    int ids_bad = doc_check_ids(text);
    int example_bad = doc_check_example(module, text);
    return ids_bad != 0 || example_bad != 0;
}
