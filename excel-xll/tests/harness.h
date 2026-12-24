/* Prototypes shared by the XLL harness translation units. */
#ifndef RICEMATH_XLL_HARNESS_H
#define RICEMATH_XLL_HARNESS_H
#include <stddef.h>
#include "xll_abi.h"

int same_bits(double a, double b);
size_t decode(const char *text, double *out, size_t capacity);
int oversized_integer(unsigned f, const double *a, size_t n);
int replay(HMODULE module, const char *path);
int docs_check(HMODULE module);
int uncertain_check(HMODULE module);
#endif
