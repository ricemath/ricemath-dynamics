# Math::RiceMath::Dynamics, for Perl (ricemath-dynamics)
**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb)
Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.
Example: a tank on a tower has a natural period of 0.5 seconds and 5 percent damping. You give it a record of an earthquake. The library gives you the largest sideways movement of the tank.
The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.
## Install
Install the C library from the [release page](https://github.com/ricemath/ricemath-dynamics/releases),
or install it on your system. Set `RICEMATH_DYNAMICS_LIB` to its path when it is not in a system
library directory.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Dynamics):

```sh
cpanm Math::RiceMath::Dynamics
```

- Perl 5.20 or newer.
- Linux or macOS (a platform with shared libraries). Cargo builds the C library.
- The module needs `FFI::Platypus` 2.00 or newer. The tests need `Test2::V0`.
From the repository root:
```sh
cargo build --release -p ricemath-dynamics-capi
export PERL5LIB="$PWD/perl/lib${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so"
perl perl/examples/example.pl
```
On macOS, use `libricemath_dynamics_capi.dylib`. If the library is not found, the module throws `Math::RiceMath::Dynamics::Error::LibraryNotFound`. The error names both places that it looked in.
To install the modules, run `perl Makefile.PL`, `make`, `make test` and `make install` in the `perl/` folder.
Import functions with `use Math::RiceMath::Dynamics qw(free_response);`. The module exports nothing by default.
## Quick start
Program 1 gets five results and then shows one error. A system is a hash: `{ omega => 2, zeta => 0.05 }`.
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
Program 2 shows how to catch an error and read its fields.
```perl
use Math::RiceMath::Dynamics qw(free_response);

my $ok = eval { free_response( { omega => 2, zeta => 0.05 }, 1, 0, -1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "invalid input: %s\n", $error->isa('Math::RiceMath::Dynamics::Error::InvalidInput') ? 'yes' : 'no';
    printf "kind=%s field=%s\n", $error->kind_name, $error->field;
}
```
Prints:
```text
invalid input: yes
kind=invalid_input field=t
```
## Functions
Each function has a twin with the suffix `_f32` for single precision. Arrays are array references. Buffer functions change the arrays that you give them and return `undef`.
Not a separate function: `Sdof::new` (`sdof_new`). A system is a hash `{ omega => ..., zeta => ... }`, and each call checks it. The functions `sdof_from_period`, `sdof_from_mass_stiffness`, `sdof_period` and `sdof_damped_omega` are in this language.
[`free_response`](#free_response) · [`step_response`](#step_response) · [`rectangular_pulse_response`](#rectangular_pulse_response) · [`ramp_step_response`](#ramp_step_response) · [`harmonic_response`](#harmonic_response) · [`resonance_peak`](#resonance_peak) · [`piecewise_exact`](#piecewise_exact) · [`piecewise_peak`](#piecewise_peak) · [`newmark`](#newmark) · [`central_difference`](#central_difference) · [`response_spectrum`](#response_spectrum) · [`rayleigh_coefficients`](#rayleigh_coefficients) · [`rayleigh_ratio`](#rayleigh_ratio) · [`zeta_from_decay`](#zeta_from_decay) · [`zeta_from_half_power`](#zeta_from_half_power) · [`modes_work_len`](#modes_work_len) · [`modes`](#modes) · [`participation`](#participation) · [`srss`](#srss) · [`cqc_correlation`](#cqc_correlation) · [`cqc`](#cqc)
### `free_response`
- **In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.
- **Call:** `free_response(sys, u0, v0, t)`. Single precision: `free_response_f32(sys, u0, v0, t)`. Import it with `use Math::RiceMath::Dynamics qw(free_response);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `u0` (number; length units): start displacement. It must be finite; `v0` (number; length per time): start speed. It must be finite; `t` (number; time units): time after the start. It must be finite and 0 or more.
- **Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`. `free_response_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(free_response);

my $sys = { omega => 2, zeta => 0.05 };
my $r = free_response( $sys, 1, 0, 0.1 );
printf "u=%.6f v=%.6f a=%.6f\n", @{$r}{qw(u v a)};
```
Prints:
```text
u=0.980199 v=-0.393392 a=-3.842117
```
- **Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.
### `step_response`
- **In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.
- **Call:** `step_response(sys, t)`. Single precision: `step_response_f32(sys, t)`. Import it with `use Math::RiceMath::Dynamics qw(step_response);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `t` (number; time units): time after the load starts. It must be finite and 0 or more.
- **Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values. `step_response_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(step_response);

my $sys = { omega => 2, zeta => 0.05 };
my $r = step_response( $sys, 1 );
printf "u=%.6f v=%.6f\n", @{$r}{qw(u v)};
```
Prints:
```text
u=1.333249 v=1.649475
```
- **Method:** It adds 1 to the free response that starts at minus 1.
### `rectangular_pulse_response`
- **In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.
- **Call:** `rectangular_pulse_response(sys, td, t)`. Single precision: `rectangular_pulse_response_f32(sys, td, t)`. Import it with `use Math::RiceMath::Dynamics qw(rectangular_pulse_response);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `td` (number; time units): how long the load acts. It must be finite and greater than 0; `t` (number; time units): time after the load starts. It must be finite and 0 or more.
- **Result:** `[u, v]`: displacement and speed per unit of static deflection. `rectangular_pulse_response_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(rectangular_pulse_response);

my $sys = { omega => 2, zeta => 0.05 };
my $r = rectangular_pulse_response( $sys, 1, 2 );
printf "u=%.6f v=%.6f\n", @{$r}{qw(u v)};
```
Prints:
```text
u=0.235888 v=-2.884884
```
- **Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.
### `ramp_step_response`
- **In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.
- **Call:** `ramp_step_response(sys, tr, t)`. Single precision: `ramp_step_response_f32(sys, tr, t)`. Import it with `use Math::RiceMath::Dynamics qw(ramp_step_response);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `tr` (number; time units): the rise time. It must be finite and greater than 0; `t` (number; time units): time after the load starts. It must be finite and 0 or more.
- **Result:** `[u, v]`: displacement and speed per unit of static deflection. `ramp_step_response_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(ramp_step_response);

my $sys = { omega => 2, zeta => 0.05 };
my $r = ramp_step_response( $sys, 1, 2 );
printf "u=%.6f v=%.6f\n", @{$r}{qw(u v)};
```
Prints:
```text
u=1.709427 v=0.235888
```
- **Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.
### `harmonic_response`
- **In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.
- **Call:** `harmonic_response(zeta, r)`. Single precision: `harmonic_response_f32(zeta, r)`. Import it with `use Math::RiceMath::Dynamics qw(harmonic_response);`.
- **Inputs:** `zeta` (number; none): damping ratio. It must be finite and 0 or more; `r` (array ref of numbers; none): the frequency of the push divided by the natural frequency. It must be finite and 0 or more.
- **Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility. `harmonic_response_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(harmonic_response);

my $r = harmonic_response( 0.05, 1 );
printf "rd=%.6f phase=%.6f rv=%.6f ra=%.6f tr=%.6f\n", @{$r}{qw(rd phase rv ra tr)};
```
Prints:
```text
rd=10.000000 phase=1.570796 rv=10.000000 ra=10.000000 tr=10.049876
```
- **Method:** It uses the closed-form steady-state formulas for a one-mass system.
### `resonance_peak`
- **In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.
- **Call:** `resonance_peak(zeta)`. Single precision: `resonance_peak_f32(zeta)`. Import it with `use Math::RiceMath::Dynamics qw(resonance_peak);`.
- **Inputs:** `zeta` (number; none): damping ratio. It must be finite and greater than 0.
- **Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1. `resonance_peak_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(resonance_peak);

my $r = resonance_peak(0.05);
printf "r_peak=%.6f rd_peak=%.6f\n", @{$r}{qw(r_peak rd_peak)};
```
Prints:
```text
r_peak=0.997497 rd_peak=10.012523
```
- **Method:** It uses the closed-form place of the maximum of the displacement factor.
### `piecewise_exact`
- **In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.
- **Call:** `piecewise_exact(sys, dt, p, init, out)`. Single precision: `piecewise_exact_f32(sys, dt, p, init, out)`. Import it with `use Math::RiceMath::Dynamics qw(piecewise_exact);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `dt` (number; time units): time step. It must be finite and greater than 0; `p` (array ref of numbers; length per time squared): the load per unit mass, one value for each step. It must not be empty. Every value must be finite; `init` (array ref of numbers; see meaning): `[u0, v0]`, the start displacement and speed. Both must be finite; `out` (array ref of numbers; see meaning): a list of rows to fill. It needs at least as many rows as `p`.
- **Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were. `piecewise_exact_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(piecewise_exact);

my $sys = { omega => 2, zeta => 0.05 };
my @p   = ( 0, 1, 0 );
my @out = (0) x ( 3 * @p );
piecewise_exact( $sys, 0.1, \@p, [ 0, 0 ], \@out );
printf "last: u=%.6f v=%.6f a=%.6f\n", @out[ 6 .. 8 ];
```
Prints:
```text
last: u=0.009786 v=0.095743 a=-0.058293
```
- **Method:** It solves each step exactly, for a load that is a straight line between two samples.
### `piecewise_peak`
- **In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.
- **Call:** `piecewise_peak(sys, dt, p)`. Single precision: `piecewise_peak_f32(sys, dt, p)`. Import it with `use Math::RiceMath::Dynamics qw(piecewise_peak);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `dt` (number; time units): time step. It must be finite and greater than 0; `p` (array ref of numbers; length per time squared): the load per unit mass. It must not be empty. Every value must be finite.
- **Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more. `piecewise_peak_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(piecewise_peak);

my $sys = { omega => 2, zeta => 0.05 };
printf "peak=%.6f\n", piecewise_peak( $sys, 0.1, [ 0, 1, 0 ] );
```
Prints:
```text
peak=0.009786
```
- **Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.
### `newmark`
- **In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.
- **Call:** `newmark(sys, gamma, beta, dt, p, init, out)`. Single precision: `newmark_f32(sys, gamma, beta, dt, p, init, out)`. Import it with `use Math::RiceMath::Dynamics qw(newmark);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `dt` (number; time units): time step. It must be finite and greater than 0; `p` (array ref of numbers; length per time squared): the load per unit mass. It must not be empty. Every value must be finite; `init` (array ref of numbers; see meaning): `[u0, v0]`, the start displacement and speed. Both must be finite; `out` (array ref of numbers; see meaning): a list of rows to fill. It needs at least as many rows as `p`.
- **Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. `newmark_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(newmark);

my $sys = { omega => 2, zeta => 0.05 };
my @p   = ( 0, 1, 0 );
my @out = (0) x ( 3 * @p );
newmark( $sys, 0.5, 0.25, 0.1, \@p, [ 0, 0 ], \@out );
printf "last: u=%.6f v=%.6f a=%.6f\n", @out[ 6 .. 8 ];
```
Prints:
```text
last: u=0.009660 v=0.095156 a=-0.057670
```
- **Method:** It uses the Newmark-beta update with the balance of forces at each sample.
### `central_difference`
- **In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.
- **Call:** `central_difference(sys, dt, p, init, out)`. Single precision: `central_difference_f32(sys, dt, p, init, out)`. Import it with `use Math::RiceMath::Dynamics qw(central_difference);`.
- **Inputs:** `sys` (hash ref; see meaning): the system; `dt` (number; time units): time step. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2; `p` (array ref of numbers; length per time squared): the load per unit mass. It must not be empty. Every value must be finite; `init` (array ref of numbers; see meaning): `[u0, v0]`, the start displacement and speed. Both must be finite; `out` (array ref of numbers; see meaning): a list of rows to fill. It needs at least as many rows as `p`.
- **Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. `central_difference_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. A step that is too large throws `Error::Unstable`. Its `expected_value` is the step limit. Cause: `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable"). Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(central_difference);

my $sys = { omega => 2, zeta => 0.05 };
my @p   = ( 0, 1, 0 );
my @out = (0) x ( 3 * @p );
central_difference( $sys, 0.1, \@p, [ 0, 0 ], \@out );
printf "last: u=%.6f v=%.6f a=%.6f\n", @out[ 6 .. 8 ];
```
Prints:
```text
last: u=0.009901 v=0.096069 a=-0.058818
```
- **Method:** It uses the explicit central difference formulas.
### `response_spectrum`
- **In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.
- **Call:** `response_spectrum(ag, dt, zeta, periods, out)`. Single precision: `response_spectrum_f32(ag, dt, zeta, periods, out)`. Import it with `use Math::RiceMath::Dynamics qw(response_spectrum);`.
- **Inputs:** `ag` (array ref of numbers; see meaning): the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite; `dt` (number; time units): time step of the record. It must be finite and greater than 0; `zeta` (number; none): damping ratio. It must be finite and 0 or more; `periods` (array ref of numbers; the time unit of `dt`): the natural periods to check. The list must not be empty. Each period must be finite and greater than 0; `out` (array ref of numbers; see meaning): a list of rows to fill. It needs at least one row for each period.
- **Result:** In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s². `response_spectrum_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(response_spectrum);

my @out = (0) x 3;
response_spectrum( [ 0, 1, 0 ], 0.1, 0.05, [1], \@out );
printf "SD=%.6f PSV=%.6f PSA=%.6f\n", @out;
```
Prints:
```text
SD=0.008734 PSV=0.054878 PSA=0.344809
```
- **Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.
### `rayleigh_coefficients`
- **In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.
- **Call:** `rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j)`. Single precision: `rayleigh_coefficients_f32(omega_i, omega_j, zeta_i, zeta_j)`. Import it with `use Math::RiceMath::Dynamics qw(rayleigh_coefficients);`.
- **Inputs:** (name, type, unit): meaning. Limits.
- **Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative. `rayleigh_coefficients_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(rayleigh_coefficients);

my $c = rayleigh_coefficients( 10, 30, 0.05, 0.05 );
printf "a0=%.6f a1=%.6f\n", @{$c}{qw(a0 a1)};
```
Prints:
```text
a0=0.750000 a1=0.002500
```
- **Method:** It solves two equations of the Rayleigh damping formula for the two numbers.
### `rayleigh_ratio`
- **In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.
- **Call:** `rayleigh_ratio(a0, a1, omega)`. Single precision: `rayleigh_ratio_f32(a0, a1, omega)`. Import it with `use Math::RiceMath::Dynamics qw(rayleigh_ratio);`.
- **Inputs:** `a0` (number; 1/time): the part of the mass. It must be finite; `a1` (number; time): the part of the stiffness. It must be finite; `omega` (number; radians per unit time): the frequency. It must be finite and greater than 0.
- **Result:** The damping ratio, no unit. `rayleigh_ratio_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(rayleigh_ratio);

printf "zeta=%.6f\n", rayleigh_ratio( 0.5, 0.001, 10 );
```
Prints:
```text
zeta=0.030000
```
- **Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.
### `zeta_from_decay`
- **In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.
- **Call:** `zeta_from_decay(u_first, u_last, cycles)`. Single precision: `zeta_from_decay_f32(u_first, u_last, cycles)`. Import it with `use Math::RiceMath::Dynamics qw(zeta_from_decay);`.
- **Inputs:** `u_first` (number; any unit): a peak at the start. It must be finite and greater than 0; `u_last` (number; the same unit): a later peak. It must be greater than 0 and not larger than `u_first`; `cycles` (integer; see meaning): the number of full cycles between the two peaks, as a whole number of 1 or more.
- **Result:** The damping ratio, no unit. `zeta_from_decay_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(zeta_from_decay);

printf "zeta=%.6f\n", zeta_from_decay( 1, 0.5, 1 );
```
Prints:
```text
zeta=0.109653
```
- **Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.
### `zeta_from_half_power`
- **In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.
- **Call:** `zeta_from_half_power(f1, f2)`. Single precision: `zeta_from_half_power_f32(f1, f2)`. Import it with `use Math::RiceMath::Dynamics qw(zeta_from_half_power);`.
- **Inputs:** `f1` (number; see meaning): the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0; `f2` (number; the same unit as `f1` (hertz or radians per second)): the upper frequency. It must be finite and greater than `f1`.
- **Result:** The damping ratio, no unit. `zeta_from_half_power_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(zeta_from_half_power);

printf "zeta=%.6f\n", zeta_from_half_power( 9.5, 10.5 );
```
Prints:
```text
zeta=0.049690
```
- **Method:** It uses the exact relation between the half-power frequencies and the damping ratio.
### `modes_work_len`
- **In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.
- **Call:** `modes_work_len(n)`. Single precision: `modes_work_len_f32(n)`. Import it with `use Math::RiceMath::Dynamics qw(modes_work_len);`.
- **Inputs:** `n` (integer; see meaning): the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.
- **Result:** The needed length of the work list: 3 times `n` times `n`. `modes_work_len_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: it never fails. For a very large `n` the answer is not valid, and `modes` rejects it. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(modes_work_len);

print modes_work_len(2), "\n";
```
Prints:
```text
12
```
- **Method:** It multiplies 3 by `n` by `n`.
### `modes`
- **In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.
- **Call:** `modes(k, m, n, omega2, phi, work)`. Single precision: `modes_f32(k, m, n, omega2, phi, work)`. Import it with `use Math::RiceMath::Dynamics qw(modes);`.
- **Inputs:** `k` (array ref of numbers; see meaning): the stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite; `m` (array ref of numbers; mass units): the mass matrix, `n` by `n`, row by row. It must be symmetric, finite and positive definite (a real physical mass matrix is); `n` (integer; see meaning): the number of masses. It must be 1 or more; `omega2` (array ref of numbers; (radians per unit time) squared): a list of `n` places for the squares of the natural frequencies; `phi` (array ref of numbers; see meaning): a list of `n` times `n` places for the mode shapes. Entry `j` times `n` plus `i` is the part `i` of mode `j`; `work` (array ref of numbers; see meaning): a list with at least `modes_work_len(n)` places.
- **Result:** The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`. `modes_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. `Error::NotPositiveDefinite` gives the zero-based column in `index`. `Error::NotConverged` gives the sweep count in `found`. Cause: `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(modes modes_work_len);

my @k = ( 2, -1, -1, 2 );
my @m = ( 1, 0, 0, 1 );
my @omega2 = (0) x 2;
my @phi    = (0) x 4;
my @work   = (0) x modes_work_len(2);
modes( \@k, \@m, 2, \@omega2, \@phi, \@work );
printf "omega2=%.6f %.6f\n", @omega2;
```
Prints:
```text
omega2=1.000000 3.000000
```
- **Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.
### `participation`
- **In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.
- **Call:** `participation(m, n, phi, iota)`. Single precision: `participation_f32(m, n, phi, iota)`. Import it with `use Math::RiceMath::Dynamics qw(participation);`.
- **Inputs:** `m` (array ref of numbers; mass units): the mass matrix, `n` by `n`. All entries must be finite; `n` (integer; see meaning): the number of masses. It must be 1 or more; `phi` (array ref of numbers; see meaning): one mode shape of `n` finite values; `iota` (array ref of numbers; see meaning): the influence vector of `n` finite values (1 for each mass that moves with the ground).
- **Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass. `participation_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(participation);

my $r = participation( [ 1, 0, 0, 1 ], 2, [ 1, 0 ], [ 1, 1 ] );
printf "gamma=%.6f effective mass=%.6f\n", @{$r}{qw(gamma effective_mass)};
```
Prints:
```text
gamma=1.000000 effective mass=1.000000
```
- **Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.
### `srss`
- **In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.
- **Call:** `srss(r)`. Single precision: `srss_f32(r)`. Import it with `use Math::RiceMath::Dynamics qw(srss);`.
- **Inputs:** `r` (array ref of numbers; see meaning): the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.
- **Result:** The combined value, in the unit of `r`. It is 0 or more. `srss_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `r` is empty or has a value that is not finite. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(srss);

printf "srss=%.6f\n", srss( [ 3, 4 ] );
```
Prints:
```text
srss=5.000000
```
- **Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.
### `cqc_correlation`
- **In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.
- **Call:** `cqc_correlation(beta, zeta)`. Single precision: `cqc_correlation_f32(beta, zeta)`. Import it with `use Math::RiceMath::Dynamics qw(cqc_correlation);`.
- **Inputs:** `beta` (number; none): the frequency of one mode divided by the frequency of the other. It must be finite and greater than 0; `zeta` (number; none): the damping ratio of both modes. It must be finite and greater than 0.
- **Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1. `cqc_correlation_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `beta` or `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(cqc_correlation);

printf "correlation=%.6f\n", cqc_correlation( 0.9, 0.05 );
```
Prints:
```text
correlation=0.473028
```
- **Method:** It uses the closed-form CQC formula for equal damping.
### `cqc`
- **In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.
- **Call:** `cqc(r, omega, zeta)`. Single precision: `cqc_f32(r, omega, zeta)`. Import it with `use Math::RiceMath::Dynamics qw(cqc);`.
- **Inputs:** `r` (array ref of numbers; see meaning): the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite; `omega` (array ref of numbers; the same order as `r`): the natural frequency of each mode. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared; `zeta` (number; none): one damping ratio for all modes. It must be finite and greater than 0.
- **Result:** The combined value, in the unit of `r`. It is 0 or more. `cqc_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(cqc);

printf "cqc=%.6f\n", cqc( [ 3, 4 ], [ 10, 10.5 ], 0.05 );
```
Prints:
```text
cqc=6.661745
```
- **Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.
### More functions
These Perl functions have no section of their own yet. Their calls are in the module POD: `perldoc Math::RiceMath::Dynamics`.

| Function | What it does | Result |
|---|---|---|
| `newmark_bilinear` | Step-by-step response of a spring that yields (bilinear), from rest. Single precision: `newmark_bilinear_f32`. | `[u, v, a, fs]` per sample |
| `newmark_mdof` | Step-by-step response of a many-mass system. Single precision: `newmark_mdof_f32`. | displacement, speed and acceleration vectors per sample |
| `newmark_mdof_work_len` | Work list size for the many-mass step method: `2*n*n+2*n`. Same result in single precision: `newmark_mdof_work_len_f32`. | one integer |
| `energy_history` | Energy of a one-mass system under a ground record, per unit mass. Single precision: `energy_history_f32`. | `[EK, ED, ES, EI]` per sample |
| `input_energy_spectrum` | Largest input energy for each period. Single precision: `input_energy_spectrum_f32`. | `[max EI, sqrt(2*max EI)]` per period |
| `response_spectrum_total` | Response spectrum with total acceleration. Single precision: `response_spectrum_total_f32`. | peak velocity and total acceleration per period |
| `half_sine_pulse_response` | Response to a half-sine pulse, from rest. Single precision: `half_sine_pulse_response_f32`. | `[u, v]` |
| `triangular_pulse_response` | Response to a triangular pulse, from rest. Single precision: `triangular_pulse_response_f32`. | `[u, v]` |
| `ductility_demand` | Peak displacement divided by yield displacement. Single precision: `ductility_demand_f32`. | one number |
| `yield_strength_for_ductility` | Yield force per mass for a target ductility. Single precision: `yield_strength_for_ductility_f32`. | one number |
| `constant_ductility_spectrum` | Yield strength, yield displacement and reduction factor for each period. Single precision: `constant_ductility_spectrum_f32`. | three numbers per period |
| `rayleigh_damping_matrix` | Writes the damping matrix `C = a0*M + a1*K`. Single precision: `rayleigh_damping_matrix_f32`. | fills `c` |
| `modal_damping_matrix` | Writes a damping matrix from mode shapes and modal damping ratios. Single precision: `modal_damping_matrix_f32`. | fills `c` |
| `modal_damping_ratios` | Writes the modal damping ratios of a damping matrix. Single precision: `modal_damping_ratios_f32`. | fills `zeta` |
| `modal_time_history` | Displacement history at one degree of freedom, from modes. Single precision: `modal_time_history_f32`. | fills `out` |
| `modal_force_frf` | Displacement frequency response to a force vector. Single precision: `modal_force_frf_f32`. | `[real, imag]` per degree of freedom |
| `modal_ground_frf` | Relative displacement frequency response per ground acceleration. Single precision: `modal_ground_frf_f32`. | `[real, imag]` per degree of freedom |
### `sdof_from_period`
- **In plain words:** Gives the natural circular frequency of an oscillator from its period.
- **Call:** `sdof_from_period(period, zeta)`. Single precision: `sdof_from_period_f32`. Import it with `use Math::RiceMath::Dynamics qw(sdof_from_period);`.
- **Inputs:** `period` (number; time): the natural period. It must be finite and greater than 0; `zeta` (number; no unit): the damping ratio. It must be finite and not negative.
- **Result:** A hash reference with `omega` (radians per unit time) and `zeta`. `sdof_from_period_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `period` is not finite or not greater than 0, or `zeta` is not finite or is negative. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(sdof_from_period);

my $sys = sdof_from_period( 1, 0.05 );
printf "omega=%.6f zeta=%.6f\n", @{$sys}{qw(omega zeta)};
```
Prints:
```text
omega=6.283185 zeta=0.050000
```
- **Method:** It computes `omega` as 2 pi divided by `period`.
### `sdof_from_mass_stiffness`
- **In plain words:** Gives the natural circular frequency and the damping ratio from the mass, the stiffness and the viscous damping coefficient.
- **Call:** `sdof_from_mass_stiffness(m, k, c)`. Single precision: `sdof_from_mass_stiffness_f32`. Import it with `use Math::RiceMath::Dynamics qw(sdof_from_mass_stiffness);`.
- **Inputs:** `m` (number; mass): it must be finite and greater than 0; `k` (number; force per length): it must be finite and greater than 0; `c` (number; force time per length): it must be finite and not negative.
- **Result:** A hash reference with `omega` (radians per unit time) and `zeta`. `sdof_from_mass_stiffness_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `m` or `k` is not finite or not greater than 0, or `c` is not finite or is negative. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(sdof_from_mass_stiffness);

my $sys = sdof_from_mass_stiffness( 2.0, 800.0, 8.0 );
printf "omega=%.6f zeta=%.6f\n", @{$sys}{qw(omega zeta)};
```
Prints:
```text
omega=20.000000 zeta=0.100000
```
- **Method:** It computes `omega` as the square root of `k` over `m`, and `zeta` as `c` over 2 times the square root of `k` times `m`.
### `sdof_period`
- **In plain words:** Gives the natural period of an oscillator.
- **Call:** `sdof_period($sys)`. Single precision: `sdof_period_f32`. Import it with `use Math::RiceMath::Dynamics qw(sdof_period);`.
- **Inputs:** `$sys` (hash reference): `omega` (radians per unit time, finite and greater than 0) and `zeta` (finite and not negative).
- **Result:** The natural period, a number. `sdof_period_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `omega` is not finite or not greater than 0, or `zeta` is not finite or is negative. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(sdof_period);

printf "period=%.6f\n", sdof_period( { omega => 2, zeta => 0.05 } );
```
Prints:
```text
period=3.141593
```
- **Method:** It computes 2 pi divided by `omega`.
### `sdof_damped_omega`
- **In plain words:** Gives the damped circular frequency of an oscillator. The result is 0 for critical damping and for overdamping.
- **Call:** `sdof_damped_omega($sys)`. Single precision: `sdof_damped_omega_f32`. Import it with `use Math::RiceMath::Dynamics qw(sdof_damped_omega);`.
- **Inputs:** `$sys` (hash reference): `omega` (radians per unit time, finite and greater than 0) and `zeta` (finite and not negative).
- **Result:** The damped circular frequency, a number. `sdof_damped_omega_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers.
- **Errors:** The call throws an exception object. Catch it with `eval`. Test it with `$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`. Cause: `omega` is not finite or not greater than 0, or `zeta` is not finite or is negative. Correct the named input.
- **Example:**
```perl
use Math::RiceMath::Dynamics qw(sdof_damped_omega);

printf "omega_d=%.6f\n", sdof_damped_omega( { omega => 2, zeta => 0.4 } );
```
Prints:
```text
omega_d=1.833030
```
- **Method:** It computes `omega` times the square root of 1 minus `zeta` squared, or 0 when `zeta` is 1 or more.
## Numbers with an uncertainty
Plain calls do not change: same arguments, same results, same speed. A measured number is a record `{ value => ..., std_dev => ... }`. Give one record for each input, in the order of the plain function. A plain number and a record can be mixed; a plain number is an exact input.
```perl
my $plain = resonance_peak(0.05);
my $measured = resonance_peak( { value => 0.05, std_dev => 0.002 } );
```
The plain call returns `r_peak` and `rd_peak` as numbers. The measured call returns, for each output, a record with `value` (the same bits as the plain value), `std_dev` and `gradient` (the partial derivatives in the order of the inputs). The result also has `warnings` and `unavailable`.

The inputs count as independent. If they are not, use the gradient with your own correlation matrix: the variance is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`.

If the nominal value plus or minus 2 standard deviations leaves the range of an input, the call gives the full result, a `near_limit` entry in `warnings` that names the input, and a `carp` message. An output that the core cannot give is `undef`, and `unavailable` maps its name to the reason. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. An `Uncertain` object of the RiceMath uncertain library gives an error, because its correlations would be lost. Arrays of samples are not in scope.

The [guide page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, corners, unavailable outputs and correlated inputs.

## Errors
A call that fails throws an object. Its class is under `Math::RiceMath::Dynamics::Error`. Save `$@` at once, then test it with `->isa`. Quick start program 2 shows the code.
- Classes: `InvalidInput`, `Unstable`, `NotPositiveDefinite`, `NotConverged`, `NullPointer`, `Panic`, `UnknownError`, and `LibraryNotFound` (the C library is not found).
- Methods of the object: `status`, `kind`, `kind_name`, `field`, `reason` and `position` (the zero-based place of the argument, or `undef`).
- These methods give `undef` when the error has no such value: `expected`, `found`, `index`, `expected_value`, `found_value`.
- `Unstable`: `expected_value` is the step limit. The step must be less than it.
- `NotPositiveDefinite`: `index` is the zero-based column.
- `NotConverged`: `found` is the sweep count.
- The object gives a message when you print it.
## Number types
- A Perl number holds every result. The plain name computes in f64. The name with `_f32` rounds the inputs to f32 and computes in f32.
- Use one unit system. `omega` is in radians per unit time. `zeta` has no unit. A load `p` is a force per unit mass. For a ground record, use `-ag`.
- Matrices are flat arrays, row by row. Entry `phi[j*n+i]` is part `i` of mode `j`.
- Counts are numbers of items, not bytes. A short array throws `InvalidInput` with `expected` and `found`.
## Accuracy
The Rust code was compared with reference values. This module calls it through the C library.
The validation report holds 3,870 rows, in f64 and f32. 120 rows test error cases.
The reference values come from mpmath at 60 digits. Some rows also compare with scipy and numpy.
The largest error is in units of `eps * scale`. `eps` is the smallest step of the number type. `scale` is the size of the values in the row.
Each number in the table is the largest over all rows of that function.
Largest error for each function, f64 / f32, in units of `eps * scale`: `sdof` 1.25 / 0.599; `free_response` 0.985 / 0.564; `harmonic_response` 1.64 / 1.23; `resonance_peak` 1 / 0.432; `step_response` 0.352 / 0.345; `rectangular_pulse_response` 0.362 / 0.523; `ramp_step_response` 4 / 4; `newmark` 789 / 992; `central_difference` 126 / 186; `piecewise_exact` 597 / 324; `piecewise_peak` 340 / 103; `response_spectrum` 340 / 103; `rayleigh_coefficients` 0.534 / 0.535; `rayleigh_ratio` 0 / 0.188; `zeta_from_decay` 25.2 / 33.8; `zeta_from_half_power` 0.61 / 0.417; `modes` 2.44 / 2.46; `participation` 0.272 / 0.408; `srss` 0 / 0.211; `cqc_correlation` 2.26 / 1.35; `cqc` 0.246 / 0.0831.
These numbers do not guarantee the accuracy for every input.
See the [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json).
## Release notes
Newest first. Only changes that a Perl user can see are here.
- Version 0.1.2: the Perl module is on CPAN. Install it with `cpanm Math::RiceMath::Dynamics`. You can also build it from a checkout. It calls the C library, in f64 and f32.
The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md).
## Help
If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).
## Technical notes
FFI::Platypus calls the stateless [C library](c-api.md), which calls the Rust core. There is no second implementation in Perl and no XS build. FFI::Platypus 2.00 or newer is the only runtime dependency outside the Perl standard library. Tests use Test2::V0.
Run `bash tools/gate.sh` from the repository root. A successful run ends with `GATE GREEN`. The Perl steps run `perl -c`, `podchecker`, `perlcritic --profile perl/.perlcriticrc` at severity 3, `perltidy --profile=perl/.perltidyrc -st`, a release build of the C library, and `prove -I perl/lib -r perl/t` with `RICEMATH_DYNAMICS_LIB` and `RICEMATH_DYNAMICS_RESULTS` set. The gate reports missing optional Perl tooling as skipped. Lint exceptions use `## no critic (Policy::Name) -- reason` on the smallest scope.
`20-docs.t` compares the first Perl block of this document, all export names and each output line with the example. `21-dist.t` copies the distribution to a temporary directory, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks that a tarball exists. It skips with a reason if `make` is missing. It never installs or uploads. The tarball holds Perl modules and tests, not the repository fixtures or docs.
`22-page-examples.t` runs each example of this page and compares its output with the text under it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
