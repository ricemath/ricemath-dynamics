# C library

The [C guide](../docs/c-api.md) describes installation, all calls and errors.

## Number types

Names without a suffix use `double`. Names ending in `_f32` take and give `float`,
including their system structs and buffers. The calculation runs in that precision.
Work counts, errors and version helpers have no number suffix.

The batch names ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }`
for each real input. The denominator must be nonzero. These are rounded forms:
they round a fraction once to `double` and give `double` outputs. An integer value,
also a fraction that reduces to an integer, must fit in `double` exactly.
A value such as 9007199254740993 is an error and leaves the outputs unchanged.
The shared [number forms index](../docs/number-forms.tsv) enables no exact-result C form
at present; no calculation returns an `rm_ratio` in this version.

Use `_i64` for integer inputs to those batch calls. It gives the same result type
as `_ratio` and checks each integer before conversion. This form is needed because
C converts an `int64_t` to `double` without a message, also above 2^53.
An `int32_t` fits in `_i64` with no loss. Non-integer fractions cannot be passed to
`_i64`; use `_ratio` for them.

These examples each print `1`:

```c
float beta_f[] = {1}, zeta_f[] = {1}, out_f[1];
rm_dynamics_cqc_correlation_batch_f32(beta_f, zeta_f, 1, out_f, NULL);
printf("%.9g\n", (double)out_f[0]);
```
Prints:
```text
1
```

```c
rm_ratio beta_r[] = {{1, 1}}, zeta_r[] = {{1, 20}};
double out_r[1];
rm_dynamics_cqc_correlation_batch_ratio(beta_r, zeta_r, 1, out_r, NULL);
printf("%.9g\n", out_r[0]);
```
Prints:
```text
1
```

```c
int64_t beta_i[] = {1}, zeta_i[] = {1};
double out_i[1];
rm_dynamics_cqc_correlation_batch_i64(beta_i, zeta_i, 1, out_i, NULL);
printf("%.9g\n", out_i[0]);
```
Prints:
```text
1
```

Only `rayleigh_ratio_batch` and `cqc_correlation_batch` have ratio and integer forms:
the shared index marks those forms `-` for every other function. Each existing real
C call has its indexed `float` form. The batch calls take one common length for all
arrays, require caller-owned input and output buffers, and allocate no memory.
They validate every lane before writing outputs; unlike the Rust batch calls,
they preserve all outputs if any lane fails. Error details identify the array.
No measured batch form exists: the index excludes measured batch slices.

