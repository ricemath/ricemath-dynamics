# Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

This library works out how a building, a bridge or a machine part shakes when something pushes it. The Fortran files call the C library `ricemath_dynamics_capi` through `iso_c_binding`. You get the same functions as the Rust library, with the C names that start with `rm_dynamics_`.

## Install

You need a Fortran compiler (gfortran 10 or later) and the C library. Build the C library once from the top folder of the repository:

```
cargo build --release -p ricemath-dynamics-capi
```

Then use the Fortran package of this folder with fpm. Set the library folder and run the tests:

```
cd fortran
export LIBRARY_PATH=../target/release LD_LIBRARY_PATH=../target/release
fpm test --profile release
```

The module `ricemath_dynamics` is in `fortran/src/ricemath_dynamics.f90`. The module `ricemath_dynamics_uncertain` is in the same folder; use it only when you want numbers with an uncertainty.

## One complete example

The file `fortran/example/first_call.f90` makes a system, reads its period, and then makes a call that fails.

```fortran
! One complete call: make a system, read its period, then trigger and read an error.
program first_call
  use, intrinsic :: iso_c_binding
  use ricemath_dynamics
  implicit none
  type(rm_dynamics_sdof) :: sys
  type(rm_dynamics_error_detail), target :: detail
  real(c_double) :: period(1)
  character(len=128) :: reason
  integer :: n
  integer(c_int32_t) :: st
  st = rm_dynamics_sdof_new(6.283185307179586_c_double, 0.05_c_double, sys, c_loc(detail))
  print "(A,I0)", "status: ", st
  st = rm_dynamics_sdof_period(sys, period, c_loc(detail))
  print "(A,I0,A,F8.4)", "status: ", st, "  period: ", period(1)
  st = rm_dynamics_sdof_new(-1.0_c_double, 0.05_c_double, sys, c_loc(detail))
  print "(A,I0,A,I0)", "status: ", st, "  kind: ", rm_dynamics_error_kind(st)
  reason = transfer(detail%reason, reason)
  n = index(reason, c_null_char) - 1
  print "(A,A)", "reason: ", reason(1:n)
end program first_call
```

Build it and run it:

```
gfortran -o first_call fortran/src/ricemath_dynamics.f90 fortran/example/first_call.f90 -Ltarget/release -lricemath_dynamics_capi -lm
LD_LIBRARY_PATH=target/release ./first_call
```

The output is:

```
status: 0
status: 0  period:   1.0000
status: 257  kind: 1
reason: must be finite and greater than 0
```

## How to read an error

Each function gives a status in `st`. A status of 0 is success. Any other status is an error.

- `rm_dynamics_error_kind(st)` gives the kind: 1 for a bad input, 2 for an unstable method, 3 for a matrix that is not positive definite, 4 for a method that did not converge.
- `rm_dynamics_error_position(st)` gives the position of the bad input, counted from 0, or -1 when no position applies.
- Pass `c_loc(detail)` with a `type(rm_dynamics_error_detail)` to get the name of the input in `detail%field` and the reason in `detail%reason`. Both end with a null character. Pass `c_null_ptr` when you do not need them.

An error in a call never stops your program.

## Functions

Every function of the library is below, in the order of [the function list](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/functions.md). Numbers are `real(c_double)`. A list is an array that you give; the function writes its result into it. A result with several values is an array: its order is the order in the text of **Result**.

### Sdof::new

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**Call:**

```fortran
st = rm_dynamics_sdof_new(omega, zeta, out, detail)
```

Types: `omega`: real(double) (by value); `zeta`: real(double) (by value); `out`: type(rm_dynamics_sdof); `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `omega`: natural frequency, in radians per unit time. It must be finite, normal and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system.

**It fails when:** `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`).

### Sdof::from_period

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**Call:**

```fortran
st = rm_dynamics_sdof_from_period(period, zeta, out, detail)
```

Types: `period`: real(double) (by value); `zeta`: real(double) (by value); `out`: type(rm_dynamics_sdof); `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `period`: natural period, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system with `omega` equal to 2 pi divided by `period`.

**It fails when:** `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`).

### Sdof::from_mass_stiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**Call:**

```fortran
st = rm_dynamics_sdof_from_mass_stiffness(m, k, c, out, detail)
```

Types: `m`: real(double) (by value); `k`: real(double) (by value); `c`: real(double) (by value); `out`: type(rm_dynamics_sdof); `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `m`: mass, for example in kg. It must be finite and greater than 0.
- `k`: stiffness, force per length, for example in N/m. It must be finite and greater than 0.
- `c`: damping coefficient, force per speed, for example in N s/m. It must be finite and 0 or more.
- All three must use one unit system.

**Result:** An `Sdof` system.

**It fails when:** `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite.

### Sdof::period

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**Call:**

```fortran
st = rm_dynamics_sdof_period(sys, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** the system only.

**Result:** The natural period, in the time unit of `omega`. It is greater than 0.

**It fails when:** it never fails.

### Sdof::damped_omega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**Call:**

```fortran
st = rm_dynamics_sdof_damped_omega(sys, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** the system only.

**Result:** The damped frequency, in radians per unit time. It is between 0 and `omega`.

**It fails when:** it never fails.

### free_response

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Call:**

```fortran
st = rm_dynamics_free_response(sys, u0, v0, t, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `u0`: real(double) (by value); `v0`: real(double) (by value); `t`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `u0`: start displacement, in length units. It must be finite.
- `v0`: start speed, in length per time. It must be finite.
- `t`: time after the start, in time units. It must be finite and 0 or more.

**Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`.

**It fails when:** `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type.

### step_response

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Call:**

```fortran
st = rm_dynamics_step_response(sys, t, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `t`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values.

**It fails when:** `t` is not finite or is less than 0, or the answer is too large for the number type.

### rectangular_pulse_response

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Call:**

```fortran
st = rm_dynamics_rectangular_pulse_response(sys, td, t, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `td`: real(double) (by value); `t`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `td`: how long the load acts, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

### ramp_step_response

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Call:**

```fortran
st = rm_dynamics_ramp_step_response(sys, tr, t, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `tr`: real(double) (by value); `t`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `tr`: the rise time, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

### harmonic_response

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Call:**

```fortran
st = rm_dynamics_harmonic_response(zeta, r, out, detail)
```

Types: `zeta`: real(double) (by value); `r`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `r`: the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

**Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility.

**It fails when:** `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type.

### resonance_peak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Call:**

```fortran
st = rm_dynamics_resonance_peak(zeta, out, detail)
```

Types: `zeta`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and greater than 0.

**Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1.

**It fails when:** `zeta` is not finite or not greater than 0.

### piecewise_exact

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

**Call:**

```fortran
st = rm_dynamics_piecewise_exact(sys, dt, p, n, init, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `dt`: real(double) (by value); `p`: real(double) array; `n`: integer(size) (by value); `init`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

### piecewise_peak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Call:**

```fortran
st = rm_dynamics_piecewise_peak(sys, dt, p, n, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `dt`: real(double) (by value); `p`: real(double) array; `n`: integer(size) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

**Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more.

**It fails when:** `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite.

### newmark

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

**Call:**

```fortran
st = rm_dynamics_newmark(sys, gamma, beta, dt, p, n, init, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `gamma`: real(double) (by value); `beta`: real(double) (by value); `dt`: real(double) (by value); `p`: real(double) array; `n`: integer(size) (by value); `init`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `gamma`, `beta`: the two settings of the method, no unit. Both must be finite and greater than 0. The pair 1/2 and 1/4 is the average acceleration method. The pair 1/2 and 1/6 is the linear acceleration method.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

### central_difference

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

**Call:**

```fortran
st = rm_dynamics_central_difference(sys, dt, p, n, init, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `dt`: real(double) (by value); `p`: real(double) array; `n`: integer(size) (by value); `init`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable").

### response_spectrum

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

**Call:**

```fortran
st = rm_dynamics_response_spectrum(ag, ag_len, dt, zeta, periods, periods_len, out, detail)
```

Types: `ag`: real(double) array; `ag_len`: integer(size) (by value); `dt`: real(double) (by value); `zeta`: real(double) (by value); `periods`: real(double) array; `periods_len`: integer(size) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `ag`: the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite.
- `dt`: time step of the record, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `periods`: the natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0.
- `out`: a list of rows to fill. It needs at least one row for each period.

**Result:** In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s².

**It fails when:** `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type.

### rayleigh_coefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Call:**

```fortran
st = rm_dynamics_rayleigh_coefficients(omega_i, omega_j, zeta_i, zeta_j, out, detail)
```

Types: `omega_i`: real(double) (by value); `omega_j`: real(double) (by value); `zeta_i`: real(double) (by value); `zeta_j`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `omega_i`, `omega_j`: two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

**Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative.

**It fails when:** a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0.

### rayleigh_ratio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Call:**

```fortran
st = rm_dynamics_rayleigh_ratio(a0, a1, omega, out, detail)
```

Types: `a0`: real(double) (by value); `a1`: real(double) (by value); `omega`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `a0`: the part of the mass, in 1/time. It must be finite.
- `a1`: the part of the stiffness, in time. It must be finite.
- `omega`: the frequency, in radians per unit time. It must be finite and greater than 0.

**Result:** The damping ratio, no unit.

**It fails when:** `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0.

### zeta_from_decay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Call:**

```fortran
st = rm_dynamics_zeta_from_decay(u_first, u_last, cycles, out, detail)
```

Types: `u_first`: real(double) (by value); `u_last`: real(double) (by value); `cycles`: integer(int32) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `u_first`: a peak at the start, in any unit. It must be finite and greater than 0.
- `u_last`: a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more.

**Result:** The damping ratio, no unit.

**It fails when:** a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0.

### zeta_from_half_power

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Call:**

```fortran
st = rm_dynamics_zeta_from_half_power(f1, f2, out, detail)
```

Types: `f1`: real(double) (by value); `f2`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

**Result:** The damping ratio, no unit.

**It fails when:** a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`.

### modes_work_len

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**Call:**

```fortran
st = rm_dynamics_modes_work_len(n)
```

Types: `n`: integer(size) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `n`: the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

**Result:** The needed length of the work list: 3 times `n` times `n`.

**It fails when:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

### modes

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

**Call:**

```fortran
st = rm_dynamics_modes(k, m, n, omega2, phi, work, detail)
```

Types: `k`: real(double) array; `m`: real(double) array; `n`: integer(size) (by value); `omega2`: real(double) array; `phi`: real(double) array; `work`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `k`: the stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite.
- `m`: the mass matrix, `n` by `n`, row by row, in mass units. It must be symmetric, finite and positive definite (a real physical mass matrix is).
- `n`: the number of masses. It must be 1 or more.
- `omega2`: a list of `n` places for the squares of the natural frequencies, in (radians per unit time) squared.
- `phi`: a list of `n` times `n` places for the mode shapes. Entry `j` times `n` plus `i` is the part `i` of mode `j`.
- `work`: a list with at least `modes_work_len(n)` places.

**Result:** The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`.

**It fails when:** `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps.

### participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**Call:**

```fortran
st = rm_dynamics_participation(m, n, phi, iota, out, detail)
```

Types: `m`: real(double) array; `n`: integer(size) (by value); `phi`: real(double) array; `iota`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `m`: the mass matrix, `n` by `n`, in mass units. All entries must be finite.
- `n`: the number of masses. It must be 1 or more.
- `phi`: one mode shape of `n` finite values.
- `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground).

**Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass.

**It fails when:** `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0.

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Call:**

```fortran
st = rm_dynamics_srss(r, n, out, detail)
```

Types: `r`: real(double) array; `n`: integer(size) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite.

### cqc_correlation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Call:**

```fortran
st = rm_dynamics_cqc_correlation(beta, zeta, out, detail)
```

Types: `beta`: real(double) (by value); `zeta`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `beta`: the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta`: the damping ratio of both modes, no unit. It must be finite and greater than 0.

**Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1.

**It fails when:** `beta` or `zeta` is not finite or not greater than 0.

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Call:**

```fortran
st = rm_dynamics_cqc(r, r_len, omega, omega_len, zeta, out, detail)
```

Types: `r`: real(double) array; `r_len`: integer(size) (by value); `omega`: real(double) array; `omega_len`: integer(size) (by value); `zeta`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega`: the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta`: one damping ratio for all modes, no unit. It must be finite and greater than 0.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0.

### half_sine_pulse_response

**In plain words:** Response of a system to a load shaped like half a sine wave, then no load.

**Call:**

```fortran
st = rm_dynamics_half_sine_pulse_response(sys, td, t, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `td`: real(double) (by value); `t`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `sys`; `td`: duration of the half sine, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

### triangular_pulse_response

**In plain words:** Response of a system to a load shaped like a triangle (up to the middle of `td`, then down), then no load.

**Call:**

```fortran
st = rm_dynamics_triangular_pulse_response(sys, td, t, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `td`: real(double) (by value); `t`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `sys`; `td`: duration, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

### rayleigh_damping_matrix

**In plain words:** Damping matrix `C = a0 M + a1 K` of a many-mass system.

**Call:**

```fortran
st = rm_dynamics_rayleigh_damping_matrix(a0, a1, m, k, n, c, detail)
```

Types: `a0`: real(double) (by value); `a1`: real(double) (by value); `m`: real(double) array; `k`: real(double) array; `n`: integer(size) (by value); `c`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `a0` (1/time) and `a1` (time): finite coefficients, for example from `rayleigh_coefficients`; `m` and `k`: n by n mass and stiffness matrices; `n`: size, default `nrow(m)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, or a matrix does not have n by n values.

### modal_damping_matrix

**In plain words:** Damping matrix of a many-mass system from a damping ratio for each mode: `C = M Phi diag(2 zeta omega) Phi' M`.

**Call:**

```fortran
st = rm_dynamics_modal_damping_matrix(m, phi, omega2, zeta, n, work, c, detail)
```

Types: `m`: real(double) array; `phi`: real(double) array; `omega2`: real(double) array; `zeta`: real(double) array; `n`: integer(size) (by value); `work`: real(double) array; `c`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `m`: n by n mass matrix; `phi`: n by n mode shapes (from `modes`, same order); `omega2`: squared natural frequencies, n values, each greater than 0; `zeta`: damping ratio of each mode, n values, no unit, finite and 0 or more; `n`: size, default `length(omega2)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, `zeta` is negative, or a length does not match.

### modal_damping_ratios

**In plain words:** The damping ratio of each mode of a damping matrix (the diagonal of `Phi' C Phi` in modal terms).

**Call:**

```fortran
st = rm_dynamics_modal_damping_ratios(c, phi, omega2, n, zeta, detail)
```

Types: `c`: real(double) array; `phi`: real(double) array; `omega2`: real(double) array; `n`: integer(size) (by value); `zeta`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `c`: n by n damping matrix; `phi`: n by n mode shapes; `omega2`: squared natural frequencies, n values; `n`: size, default `length(omega2)`.

**Result:** vector of n damping ratios, no unit.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, or a length does not match.

### modal_force_frf

**In plain words:** Frequency response of each mode to a force pattern that goes up and down at the frequency `w`.

**Call:**

```fortran
st = rm_dynamics_modal_force_frf(omega2, phi, n, zeta, force, w, out, detail)
```

Types: `omega2`: real(double) array; `phi`: real(double) array; `n`: integer(size) (by value); `zeta`: real(double) (by value); `force`: real(double) array; `w`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `omega2`: squared natural frequencies, n values; `phi`: n by n mode shapes; `zeta`: one damping ratio for all modes, no unit, finite and 0 or more; `force`: force pattern, n values; `w`: frequency of the push, in rad per time unit, finite and 0 or more; `n`: default `length(omega2)`.

**Result:** complex vector of n values (displacement per unit of force).

**It fails when:** a value is not finite, `omega2` is not greater than 0, `zeta` or `w` is negative, a length does not match, or the response has no end (`zeta` is 0 and `w` is a natural frequency).

### modal_ground_frf

**In plain words:** Frequency response of each mode to a ground acceleration at the frequency `w`.

**Call:**

```fortran
st = rm_dynamics_modal_ground_frf(omega2, phi, n, gamma, zeta, w, out, detail)
```

Types: `omega2`: real(double) array; `phi`: real(double) array; `n`: integer(size) (by value); `gamma`: real(double) array; `zeta`: real(double) (by value); `w`: real(double) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `omega2`, `phi`, `zeta`, `w`, `n` as in `modal_force_frf`; `gamma`: participation factor of each mode, n values.

**Result:** complex vector of n values (relative displacement per unit of ground acceleration).

**It fails when:** the same cases as `modal_force_frf`, or a length of `gamma` that does not match.

### modal_time_history

**In plain words:** Displacement of one degree of freedom of a many-mass system under a ground acceleration record, by the sum of the modes.

**Call:**

```fortran
st = rm_dynamics_modal_time_history(omega2, phi, n, gamma, zeta, ag, samples, dt, dof, work, out, detail)
```

Types: `omega2`: real(double) array; `phi`: real(double) array; `n`: integer(size) (by value); `gamma`: real(double) array; `zeta`: real(double) (by value); `ag`: real(double) array; `samples`: integer(size) (by value); `dt`: real(double) (by value); `dof`: integer(size) (by value); `work`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `omega2`, `phi`, `gamma`: as above (n values, n by n, n values); `zeta`: one damping ratio, no unit; `ag`: ground acceleration at equal steps, not empty; `dt`: step, in time units, greater than 0; `dof`: the degree of freedom, counted from 0, less than n.

**Result:** vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared.

**It fails when:** a value or `ag` is not finite, `dt` is 0 or less, `omega2` is not greater than 0, `dof` is n or more, or a length does not match.

### newmark_mdof

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

**Call:**

```fortran
st = rm_dynamics_newmark_mdof(m, c, k, n, dt, p, p_len, u0, v0, work, out, detail)
```

Types: `m`: real(double) array; `c`: real(double) array; `k`: real(double) array; `n`: integer(size) (by value); `dt`: real(double) (by value); `p`: real(double) array; `p_len`: integer(size) (by value); `u0`: real(double) array; `v0`: real(double) array; `work`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `m`, `c`, `k`: n by n matrices; `dt`: step, greater than 0; `p`: load, sample by sample (n values for each sample); `u0`, `v0`: start state, n values each; `n`: default `length(u0)`.

**Result:** list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom.

**It fails when:** `n` is 0, `dt` is 0 or less, a value is not finite, `m` is not positive definite, or a length does not match.

### newmark_bilinear

**In plain words:** Newmark method for a system with a bilinear (elastic, then yielding) spring.

**Call:**

```fortran
st = rm_dynamics_newmark_bilinear(sys, yield_force, hardening, dt, p, samples, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `yield_force`: real(double) (by value); `hardening`: real(double) (by value); `dt`: real(double) (by value); `p`: real(double) array; `samples`: integer(size) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `sys`; `yield_force`: force at yield, in the unit of the load, greater than 0; `hardening`: slope after yield as a share of the elastic slope, in [0, 1]; `dt`: step, greater than 0; `p`: load for each sample.

**Result:** matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], or `dt` is 0 or less.

### energy_history

**In plain words:** The energies of a system under a ground acceleration record, at each sample.

**Call:**

```fortran
st = rm_dynamics_energy_history(sys, dt, ag, samples, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `dt`: real(double) (by value); `ag`: real(double) array; `samples`: integer(size) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `sys`; `dt`: step, greater than 0; `ag`: ground acceleration, not empty.

**Result:** matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`.

**It fails when:** `dt` is 0 or less, `ag` is empty or a value is not finite.

### input_energy_spectrum

**In plain words:** Largest input energy and its equivalent velocity for a list of periods.

**Call:**

```fortran
st = rm_dynamics_input_energy_spectrum(ag, samples, dt, zeta, periods, periods_len, out, detail)
```

Types: `ag`: real(double) array; `samples`: integer(size) (by value); `dt`: real(double) (by value); `zeta`: real(double) (by value); `periods`: real(double) array; `periods_len`: integer(size) (by value); `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `ag`; `dt`; `zeta`: damping ratio, no unit, finite and 0 or more; `periods`: in time units, each greater than 0.

**Result:** matrix with one row for each period and the columns `max_input`, `equivalent_velocity`.

**It fails when:** `ag` is empty, a value is not finite, `dt` is 0 or less, `zeta` is negative, or a period is 0 or less.

### response_spectrum_total

**In plain words:** Largest relative velocity and largest total acceleration for a list of periods.

**Call:**

```fortran
st = rm_dynamics_response_spectrum_total(ag, samples, dt, zeta, periods, periods_len, work, out, detail)
```

Types: `ag`: real(double) array; `samples`: integer(size) (by value); `dt`: real(double) (by value); `zeta`: real(double) (by value); `periods`: real(double) array; `periods_len`: integer(size) (by value); `work`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `ag`; `dt`; `zeta`; `periods`: as for `input_energy_spectrum`.

**Result:** matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`).

**It fails when:** the same cases as `input_energy_spectrum`.

### ductility_demand

**In plain words:** The largest displacement over the yield displacement for a system with a bilinear spring.

**Call:**

```fortran
st = rm_dynamics_ductility_demand(sys, yield_force, hardening, dt, ag, samples, work, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `yield_force`: real(double) (by value); `hardening`: real(double) (by value); `dt`: real(double) (by value); `ag`: real(double) array; `samples`: integer(size) (by value); `work`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `sys`; `yield_force`: greater than 0; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the ductility (no unit).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], `dt` is 0 or less, or `ag` is empty.

### yield_strength_for_ductility

**In plain words:** The yield force at which a system reaches a given ductility.

**Call:**

```fortran
st = rm_dynamics_yield_strength_for_ductility(sys, mu, hardening, dt, ag, samples, work, out, detail)
```

Types: `sys`: type(rm_dynamics_sdof); `mu`: real(double) (by value); `hardening`: real(double) (by value); `dt`: real(double) (by value); `ag`: real(double) array; `samples`: integer(size) (by value); `work`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `sys`; `mu`: wanted ductility, 1 or more; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the yield force, in the unit of the load.

**It fails when:** a value is not finite, `mu` is less than 1, `hardening` is outside [0, 1], or the search does not converge (`not_converged`).

### constant_ductility_spectrum

**In plain words:** The yield force and the displacement that give one ductility, for a list of periods.

**Call:**

```fortran
st = rm_dynamics_constant_ductility_spectrum(ag, samples, dt, zeta, mu, hardening, periods, periods_len, work, out, detail)
```

Types: `ag`: real(double) array; `samples`: integer(size) (by value); `dt`: real(double) (by value); `zeta`: real(double) (by value); `mu`: real(double) (by value); `hardening`: real(double) (by value); `periods`: real(double) array; `periods_len`: integer(size) (by value); `work`: real(double) array; `out`: real(double) array; `detail`: type(c_ptr) (by value). `st` is `integer(c_int32_t)`; the last argument is `c_null_ptr` or `c_loc(detail)`. The `_f32` form has the same arguments with `real(c_float)`.

**Inputs:** `ag`; `dt`; `zeta`; `mu`: wanted ductility; `hardening`; `periods`: each greater than 0.

**Result:** matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`.

**It fails when:** the cases of `yield_strength_for_ductility`, or a period that is 0 or less.

## Numbers with an uncertainty

The module `ricemath_dynamics_uncertain` has the same names as generic calls. Give a `measured` value (a number and its standard deviation) for each input and read a result with its standard deviation and a note. A note of 257 means that an input is within 2 standard deviations of a limit; the result is still valid. See [numbers with an uncertainty](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

- The Fortran folder now has a user page.

## Technical notes

- The tests of the user page and the Fortran folder run in the gate: a replay of the reference cases and a replay of the cases with an uncertainty.

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
