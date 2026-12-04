# Perl binding

## Status

`Math::RiceMath::Dynamics` version 0.1.0 lives in `perl/`. It is not on CPAN.
The dist binds the local shared C library; its tarball does not bundle that library.

## Why this route

FFI::Platypus calls the stateless [C library](c-api.md), which calls the Rust core.
There is no second implementation of the numerical methods in Perl and no XS build.
FFI::Platypus 2.00 or newer is the only runtime dependency outside the Perl standard
library. Tests use Test2::V0. The binding supplies Perl hashes for fixed results and
copies caller-sized Perl arrays to and from native buffers.

## Setup

Use Perl 5.20 or newer, Cargo and a C-compatible shared-library platform. Install
FFI::Platypus and Test2::V0 in your Perl environment before running the tests.
From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-dynamics-capi
export PERL5LIB="$PWD/perl/lib${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so"
perl perl/examples/example.pl
```

On macOS use `libricemath_dynamics_capi.dylib`. The loader uses
`RICEMATH_DYNAMICS_LIB` when set, otherwise the repository's `target/release/`
library (`.so`, or `.dylib` on macOS). For an installed dist, set the override to
an absolute path to the matching C library. Missing libraries throw
`Math::RiceMath::Dynamics::Error::LibraryNotFound` with both lookup paths.

To install the Perl modules locally, run `perl Makefile.PL`, `make`, `make test`
and `make install` inside `perl/`, using your usual Perl installation prefix.
The full repository tests also need the repository fixtures and generated native
results; use the gate below to prepare and run them in the checkout.

## API

Import selected functions with `use Math::RiceMath::Dynamics qw(free_response);`.
Nothing is exported by default. Arguments are positional. The table names every
export: the unsuffixed name computes in f64; `_f32` rounds inputs and computes in
f32. Both work-length twins return the same precision-independent element count.
Perl numbers hold returned values in either case.

Use one consistent unit system. `omega` and `w` are circular frequencies in radians
per unit time; `zeta` is a damping ratio. A system is `{ omega => ..., zeta => ... }`.
There are no Perl system constructors: each native system call validates this hash.
`p` is force per unit mass and `ag` is ground acceleration (equivalent load `-ag`).
A pulse returns displacement and velocity per unit static deflection.

Arrays below mean array references, with scalar counts rather than byte counts.
Allocate arrays to the stated lengths before calling; buffer calls return `undef`
and modify the named arrays. Buffers must not alias. Output tails are preserved.
Short arrays throw `InvalidInput` with `expected` and `found` counts. Counts and
products must fit the native address space.

Let `N` be the number of samples, `P` the number of periods, and `n` the matrix order.
Matrices are flat row-major arrays of `n*n` elements; mode shapes use
`phi[j*n+i]` for component `i` of mode `j`. Modes are mass-normalized and sorted
by ascending squared frequency. A modal basis is `{ omega2, phi, n, gamma }` with
arrays of lengths `n`, `n*n`, and `n` respectively. SDOF `init` is `[u0,v0]`.
MDOF `matrices` is `{ m => \@m, c => \@c, k => \@k }` and its `init` is
`[\@u0,\@v0]`, each initial array of length `n`; its flat `p` has `N*n` values.

| Functions (f64 / f32) | Arguments in order | Result or modified buffers |
|---|---|---|
| `free_response` / `free_response_f32` | `sys, u0, v0, t` | Hash `{u,v,a}`. |
| `central_difference` / `central_difference_f32` | `sys, dt, p, init, out` | `out`: `3*N`, `[u,v,a]` per sample; requires `dt < 2/omega`. |
| `rayleigh_coefficients` / `rayleigh_coefficients_f32` | `omega_i, omega_j, zeta_i, zeta_j` | Hash `{a0,a1}`. |
| `rayleigh_ratio` / `rayleigh_ratio_f32` | `a0, a1, omega` | Scalar damping ratio. |
| `zeta_from_decay` / `zeta_from_decay_f32` | `u_first, u_last, cycles` | Scalar damping ratio; positive peaks and integer cycles. |
| `zeta_from_half_power` / `zeta_from_half_power_f32` | `f1, f2` | Scalar damping ratio; `0 < f1 < f2`. |
| `rayleigh_damping_matrix` / `rayleigh_damping_matrix_f32` | `a0, a1, m, k, n, c` | `c`: `n*n` damping matrix. |
| `modal_damping_matrix` / `modal_damping_matrix_f32` | `m, phi, omega2, zeta, n, work, c` | `c`: `n*n`; `work`: `n*n`; `zeta`: `n` ratios. |
| `modal_damping_ratios` / `modal_damping_ratios_f32` | `c, phi, omega2, n, zeta` | `zeta`: `n` ratios. |
| `harmonic_response` / `harmonic_response_f32` | `zeta, r` | Hash `{rd,phase,rv,ra,tr}`; `r` is forcing/natural frequency ratio. |
| `resonance_peak` / `resonance_peak_f32` | `zeta` | Hash `{r_peak,rd_peak}`. |
| `modes_work_len` / `modes_work_len_f32` | `n` | Scalar work length, `3*n*n`. |
| `modes` / `modes_f32` | `k, m, n, omega2, phi, work` | `omega2`: `n`; `phi`: `n*n`; `work`: `modes_work_len(n)`. |
| `newmark` / `newmark_f32` | `sys, gamma, beta, dt, p, init, out` | `out`: `3*N`, `[u,v,a]` per sample. |
| `newmark_bilinear` / `newmark_bilinear_f32` | `sys, yield_force, hardening, dt, p, out` | `out`: `4*N`, `[u,v,a,plastic displacement]` per sample; starts from rest. |
| `newmark_mdof_work_len` / `newmark_mdof_work_len_f32` | `n` | Scalar work length, `2*n*n+2*n`. |
| `newmark_mdof` / `newmark_mdof_f32` | `matrices, n, dt, p, init, work, out` | `out`: `3*N*n`, rows of `n` displacements, velocities, accelerations; `work`: `newmark_mdof_work_len(n)`. |
| `piecewise_exact` / `piecewise_exact_f32` | `sys, dt, p, init, out` | `out`: `3*N`, `[u,v,a]` per sample. |
| `piecewise_peak` / `piecewise_peak_f32` | `sys, dt, p` | Scalar maximum sampled absolute displacement from rest. |
| `energy_history` / `energy_history_f32` | `sys, dt, ag, out` | `out`: `4*N`, `[kinetic,strain,damping,input]` per sample. |
| `input_energy_spectrum` / `input_energy_spectrum_f32` | `ag, dt, zeta, periods, out` | `out`: `2*P`, `[input energy,equivalent velocity]` per period. |
| `participation` / `participation_f32` | `m, n, phi, iota` | Hash `{gamma,effective_mass}` for one mode. |
| `srss` / `srss_f32` | `r` | Scalar combined modal peak. |
| `cqc_correlation` / `cqc_correlation_f32` | `beta, zeta` | Scalar correlation; `beta` is a frequency ratio. |
| `cqc` / `cqc_f32` | `r, omega, zeta` | Scalar combined peak; matching `r` and `omega` lengths. |
| `modal_time_history` / `modal_time_history_f32` | `basis, zeta, ag, dt, dof, work, out` | `out`: `N` displacements at zero-based `dof`; `work`: `3*N`. |
| `modal_force_frf` / `modal_force_frf_f32` | `omega2, phi, n, zeta, force, w, out` | `out`: `2*n`, `[real,imaginary]` per DOF. |
| `modal_ground_frf` / `modal_ground_frf_f32` | `basis, zeta, w, out` | `out`: `2*n`, `[real,imaginary]` per DOF. |
| `step_response` / `step_response_f32` | `sys, t` | Hash `{u,v}`; response from rest. |
| `rectangular_pulse_response` / `rectangular_pulse_response_f32` | `sys, td, t` | Hash `{u,v}`; response from rest. |
| `ramp_step_response` / `ramp_step_response_f32` | `sys, tr, t` | Hash `{u,v}`; response from rest. |
| `half_sine_pulse_response` / `half_sine_pulse_response_f32` | `sys, td, t` | Hash `{u,v}`; response from rest. |
| `triangular_pulse_response` / `triangular_pulse_response_f32` | `sys, td, t` | Hash `{u,v}`; response from rest. |
| `response_spectrum` / `response_spectrum_f32` | `ag, dt, zeta, periods, out` | `out`: `3*P`, `[SD,PSV,PSA]` per period. |
| `response_spectrum_total` / `response_spectrum_total_f32` | `ag, dt, zeta, periods, work, out` | `out`: `2*P`, `[SD,total acceleration]`; `work`: `3*N`. |
| `ductility_demand` / `ductility_demand_f32` | `sys, yield_force, hardening, dt, ag, work` | Scalar displacement ductility; `work`: `4*N`. |
| `yield_strength_for_ductility` / `yield_strength_for_ductility_f32` | `sys, mu, hardening, dt, ag, work` | Scalar yield force per unit mass; `work`: `4*N`. |
| `constant_ductility_spectrum` / `constant_ductility_spectrum_f32` | `ag, dt, zeta, mu, hardening, periods, work, out` | `out`: `3*P`, `[yield force,SD,ductility]`; `work`: `4*N`. |

Histories and spectra use sampled peaks; they do not search between samples.
Elastic PSA is pseudo-acceleration; the total spectrum returns total acceleration.
`response_spectrum`, `response_spectrum_total`, `input_energy_spectrum` and
`constant_ductility_spectrum` can modify earlier output rows before a later error.
Work buffers can change on error. Other output buffers are preserved on error.
See the [C API](c-api.md) and [specifications](../spec/) for numerical domains.

## Errors

Calls throw objects derived from `Math::RiceMath::Dynamics::Error`; use `eval`,
save `$@` immediately and check `->isa` as the example does. Classes are
`InvalidInput`, `Unstable`, `NotPositiveDefinite`, `NotConverged`, `NullPointer`,
`Panic` and `UnknownError` under that namespace, plus `LibraryNotFound` for loading.
`undef` for a required native pointer produces `NullPointer`.

Native error accessors are `status` (full C code), `kind`, `kind_name`, `field`,
`reason` and `position` (zero-based C argument position, or `undef`). `field`
retains the core name, even when `position` identifies `sys` or `init`.
`expected`, `found`, `index`, `expected_value` and `found_value` are `undef`
unless present. For `Unstable`, `expected_value` is the exclusive time-step limit;
for `NotPositiveDefinite`, `index` is the zero-based column; for `NotConverged`,
`found` is the sweep count. Errors stringify to a message and keep their own
copied details across later calls. See [C error codes](c-api.md#codes-and-error-details).

## Lint and tests

Run `bash tools/gate.sh` from the repository root. A successful run ends with
`GATE GREEN`. The Perl steps check:

- `perl -c` for modules, tests and examples, and `podchecker` for module POD.
- `perlcritic --profile perl/.perlcriticrc` at severity 3 and the named-exception syntax.
- `perltidy --profile=perl/.perltidyrc -st` with no formatting difference.
- A release build of the C library and generation of direct Rust results with
  `cargo run --offline --locked -j 2 --quiet -p ricemath-dynamics-wasm --example fixture_results`.
- `prove -I perl/lib -r perl/t` with `RICEMATH_DYNAMICS_LIB` and
  `RICEMATH_DYNAMICS_RESULTS` set to the gate's native library and generated results.

The gate reports missing optional Perl tooling or test dependencies as skipped.
Lint exceptions use `## no critic (Policy::Name) -- reason` on the smallest scope.
`20-docs.t` compares this document's Perl block, all export names and each output
line with the example. `21-dist.t` copies the distribution to a temporary directory
outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`,
checks that a tarball exists and leaves the source tree untouched. It skips with
a reason if `make` is missing; it neither installs nor uploads the distribution.
The tarball contains Perl modules and tests, not the repository fixtures or docs.

## Example

[`perl/examples/example.pl`](../perl/examples/example.pl) makes calls in five
modules and catches one invalid system. Its fixed output uses six decimal places.

```perl
package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);

use Math::RiceMath::Dynamics qw(
    free_response harmonic_response newmark response_spectrum srss
);

my $sys  = { omega => 2, zeta => 0.05 };
my $free = free_response( $sys, 1, 0, 0.1 );
printf "free: u=%.6f v=%.6f a=%.6f\n", @{$free}{qw(u v a)};
my $harmonic = harmonic_response( 0.05, 1 );
printf "harmonic: rd=%.6f phase=%.6f\n", @{$harmonic}{qw(rd phase)};
my @load    = ( 0, 1, 0 );
my @history = (0) x ( 3 * @load );
newmark( $sys, 0.5, 0.25, 0.1, \@load, [ 0, 0 ], \@history );
printf "newmark: final u=%.6f v=%.6f a=%.6f\n", @history[ 6 .. 8 ];
my @spectrum = (0) x 3;
response_spectrum( \@load, 0.1, 0.05, [1], \@spectrum );
printf "spectrum: SD=%.6f PSV=%.6f PSA=%.6f\n", @spectrum;
printf "srss: %.6f\n",                          srss( [ 3, 4 ] );

my $ok = eval { free_response( { omega => 0, zeta => 0.05 }, 1, 0, 0.1 ); 1; };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Dynamics::Error::InvalidInput');
    printf "error: %s field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
free: u=0.980199 v=-0.393392 a=-3.842117
harmonic: rd=10.000000 phase=1.570796
newmark: final u=0.009660 v=0.095156 a=-0.057670
spectrum: SD=0.008734 PSV=0.054878 PSA=0.344809
srss: 5.000000
error: invalid_input field=omega position=0
```
