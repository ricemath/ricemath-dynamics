# COBOL
**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

The COBOL files call the C library `ricemath_dynamics_capi`. The copybooks are in `cobol/copy/`.

## A plain call

```cobol
       CALL "rm_dynamics_rayleigh_ratio" USING BY VALUE A0 A1 W
           BY REFERENCE PLAIN RM-DETAIL RETURNING ST
```

`COPY RMDETAIL.` gives the error detail record, `COPY RMSDOF.` the system record and `COPY RMSTATUS.`
the status codes. Plain calls do not change.

## Functions

Every function of the library is below, in the order of [the function list](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/functions.md). The C name is `rm_dynamics_` and the function name. The C library has no other function name in this language. Each call gives a status in `ST`: 0 is success. Numbers are `COMP-2` (64 bit float). Arrays are `COMP-2` tables that the caller gives. A count is `BINARY-DOUBLE UNSIGNED`. Each `Result` array is the `out` array of the call.

### free_response

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Call:**

```cobol
       CALL "rm_dynamics_free_response" USING BY REFERENCE RM-SDOF
           BY VALUE U0 V0 T
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `U0`: `COMP-2` (by value); `V0`: `COMP-2` (by value); `T`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `u0`: start displacement, in length units. It must be finite.
- `v0`: start speed, in length per time. It must be finite.
- `t`: time after the start, in time units. It must be finite and 0 or more.

**Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`.

**It fails when:** `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### step_response

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Call:**

```cobol
       CALL "rm_dynamics_step_response" USING BY REFERENCE RM-SDOF
           BY VALUE T
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `T`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values.

**It fails when:** `t` is not finite or is less than 0, or the answer is too large for the number type.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### rectangular_pulse_response

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Call:**

```cobol
       CALL "rm_dynamics_rectangular_pulse_response" USING BY REFERENCE RM-SDOF
           BY VALUE TD T
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `TD`: `COMP-2` (by value); `T`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `td`: how long the load acts, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### ramp_step_response

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Call:**

```cobol
       CALL "rm_dynamics_ramp_step_response" USING BY REFERENCE RM-SDOF
           BY VALUE TR T
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `TR`: `COMP-2` (by value); `T`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `tr`: the rise time, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### harmonic_response

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Call:**

```cobol
       CALL "rm_dynamics_harmonic_response" USING BY VALUE ZETA R
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `ZETA`: `COMP-2` (by value); `R`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `r`: the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

**Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility.

**It fails when:** `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### resonance_peak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Call:**

```cobol
       CALL "rm_dynamics_resonance_peak" USING BY VALUE ZETA
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `ZETA`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and greater than 0.

**Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1.

**It fails when:** `zeta` is not finite or not greater than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### piecewise_exact

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

**Call:**

```cobol
       CALL "rm_dynamics_piecewise_exact" USING BY REFERENCE RM-SDOF
           BY VALUE DT
           BY REFERENCE P
           BY VALUE N
           BY REFERENCE INIT OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `DT`: `COMP-2` (by value); `P`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `INIT`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### piecewise_peak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Call:**

```cobol
       CALL "rm_dynamics_piecewise_peak" USING BY REFERENCE RM-SDOF
           BY VALUE DT
           BY REFERENCE P
           BY VALUE N
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `DT`: `COMP-2` (by value); `P`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

**Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more.

**It fails when:** `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### newmark

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

**Call:**

```cobol
       CALL "rm_dynamics_newmark" USING BY REFERENCE RM-SDOF
           BY VALUE GAMMA BETA DT
           BY REFERENCE P
           BY VALUE N
           BY REFERENCE INIT OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `GAMMA`: `COMP-2` (by value); `BETA`: `COMP-2` (by value); `DT`: `COMP-2` (by value); `P`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `INIT`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `gamma`, `beta`: the two settings of the method, no unit. Both must be finite and greater than 0. The pair 1/2 and 1/4 is the average acceleration method. The pair 1/2 and 1/6 is the linear acceleration method.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### central_difference

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

**Call:**

```cobol
       CALL "rm_dynamics_central_difference" USING BY REFERENCE RM-SDOF
           BY VALUE DT
           BY REFERENCE P
           BY VALUE N
           BY REFERENCE INIT OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `DT`: `COMP-2` (by value); `P`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `INIT`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable").

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### response_spectrum

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

**Call:**

```cobol
       CALL "rm_dynamics_response_spectrum" USING BY REFERENCE AG
           BY VALUE AG-LEN DT ZETA
           BY REFERENCE PERIODS
           BY VALUE PERIODS-LEN
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `AG`: table of COMP-2 (by reference); `AG-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `DT`: `COMP-2` (by value); `ZETA`: `COMP-2` (by value); `PERIODS`: table of COMP-2 (by reference); `PERIODS-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `ag`: the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite.
- `dt`: time step of the record, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `periods`: the natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0.
- `out`: a list of rows to fill. It needs at least one row for each period.

**Result:** In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s².

**It fails when:** `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### rayleigh_coefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Call:**

```cobol
       CALL "rm_dynamics_rayleigh_coefficients" USING BY VALUE OMEGA-I OMEGA-J ZETA-I ZETA-J
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `OMEGA-I`: `COMP-2` (by value); `OMEGA-J`: `COMP-2` (by value); `ZETA-I`: `COMP-2` (by value); `ZETA-J`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `omega_i`, `omega_j`: two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

**Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative.

**It fails when:** a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### rayleigh_ratio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Call:**

```cobol
       CALL "rm_dynamics_rayleigh_ratio" USING BY VALUE A0 A1 OMEGA
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `A0`: `COMP-2` (by value); `A1`: `COMP-2` (by value); `OMEGA`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `a0`: the part of the mass, in 1/time. It must be finite.
- `a1`: the part of the stiffness, in time. It must be finite.
- `omega`: the frequency, in radians per unit time. It must be finite and greater than 0.

**Result:** The damping ratio, no unit.

**It fails when:** `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### zeta_from_decay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Call:**

```cobol
       CALL "rm_dynamics_zeta_from_decay" USING BY VALUE U-FIRST U-LAST CYCLES
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `U-FIRST`: `COMP-2` (by value); `U-LAST`: `COMP-2` (by value); `CYCLES`: `BINARY-LONG UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `u_first`: a peak at the start, in any unit. It must be finite and greater than 0.
- `u_last`: a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more.

**Result:** The damping ratio, no unit.

**It fails when:** a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### zeta_from_half_power

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Call:**

```cobol
       CALL "rm_dynamics_zeta_from_half_power" USING BY VALUE F1 F2
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `F1`: `COMP-2` (by value); `F2`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

**Result:** The damping ratio, no unit.

**It fails when:** a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### modes_work_len

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**Call:**

```cobol
       CALL "rm_dynamics_modes_work_len" USING BY VALUE N
           RETURNING N  *> size_t
```

Types: `N`: `BINARY-DOUBLE UNSIGNED` (by value).

**Inputs:**
- `n`: the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

**Result:** The needed length of the work list: 3 times `n` times `n`.

**It fails when:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### newmark_mdof_work_len

Call this helper before allocating the workspace of `newmark_mdof`:

```cobol
       CALL "rm_dynamics_newmark_mdof_work_len" USING BY VALUE N
           RETURNING WORK-N
```

`N` and `WORK-N` are `BINARY-DOUBLE UNSIGNED` (C `size_t`). The result is
2 times N times (N + 1) double elements, or the largest `size_t` on overflow.
The call has no detail argument and no status result.

### version

```cobol
       CALL "rm_dynamics_version" RETURNING VERSION-PTR
```

`VERSION-PTR` is `USAGE POINTER`. It points to a library-owned, null-terminated
version string. Do not free or write the string. There are no arguments and no
error detail or status result.

### modes

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

**Call:**

```cobol
       CALL "rm_dynamics_modes" USING BY REFERENCE K M
           BY VALUE N
           BY REFERENCE OMEGA2 PHI WORK RM-DETAIL
           RETURNING ST
```

Types: `K`: table of COMP-2 (by reference); `M`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `OMEGA2`: table of COMP-2 (by reference); `PHI`: table of COMP-2 (by reference); `WORK`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `k`: the stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite.
- `m`: the mass matrix, `n` by `n`, row by row, in mass units. It must be symmetric, finite and positive definite (a real physical mass matrix is).
- `n`: the number of masses. It must be 1 or more.
- `omega2`: a list of `n` places for the squares of the natural frequencies, in (radians per unit time) squared.
- `phi`: a list of `n` times `n` places for the mode shapes. Entry `j` times `n` plus `i` is the part `i` of mode `j`.
- `work`: a list with at least `modes_work_len(n)` places.

**Result:** The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`.

**It fails when:** `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**Call:**

```cobol
       CALL "rm_dynamics_participation" USING BY REFERENCE M
           BY VALUE N
           BY REFERENCE PHI IOTA OUT RM-DETAIL
           RETURNING ST
```

Types: `M`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `PHI`: table of COMP-2 (by reference); `IOTA`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `m`: the mass matrix, `n` by `n`, in mass units. All entries must be finite.
- `n`: the number of masses. It must be 1 or more.
- `phi`: one mode shape of `n` finite values.
- `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground).

**Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass.

**It fails when:** `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Call:**

```cobol
       CALL "rm_dynamics_srss" USING BY REFERENCE R
           BY VALUE N
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `R`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### cqc_correlation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Call:**

```cobol
       CALL "rm_dynamics_cqc_correlation" USING BY VALUE BETA ZETA
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `BETA`: `COMP-2` (by value); `ZETA`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `beta`: the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta`: the damping ratio of both modes, no unit. It must be finite and greater than 0.

**Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1.

**It fails when:** `beta` or `zeta` is not finite or not greater than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Call:**

```cobol
       CALL "rm_dynamics_cqc" USING BY REFERENCE R
           BY VALUE R-LEN
           BY REFERENCE OMEGA
           BY VALUE OMEGA-LEN ZETA
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `R`: table of COMP-2 (by reference); `R-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `OMEGA`: table of COMP-2 (by reference); `OMEGA-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `ZETA`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega`: the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta`: one damping ratio for all modes, no unit. It must be finite and greater than 0.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### half_sine_pulse_response

**In plain words:** Response of a system to a load shaped like half a sine wave, then no load.

**Call:**

```cobol
       CALL "rm_dynamics_half_sine_pulse_response" USING BY REFERENCE RM-SDOF
           BY VALUE TD T
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `TD`: `COMP-2` (by value); `T`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`sys`; `td`: duration of the half sine, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### triangular_pulse_response

**In plain words:** Response of a system to a load shaped like a triangle (up to the middle of `td`, then down), then no load.

**Call:**

```cobol
       CALL "rm_dynamics_triangular_pulse_response" USING BY REFERENCE RM-SDOF
           BY VALUE TD T
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `TD`: `COMP-2` (by value); `T`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`sys`; `td`: duration, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### rayleigh_damping_matrix

**In plain words:** Damping matrix `C = a0 M + a1 K` of a many-mass system.

**Call:**

```cobol
       CALL "rm_dynamics_rayleigh_damping_matrix" USING BY VALUE A0 A1
           BY REFERENCE M K
           BY VALUE N
           BY REFERENCE C RM-DETAIL
           RETURNING ST
```

Types: `A0`: `COMP-2` (by value); `A1`: `COMP-2` (by value); `M`: table of COMP-2 (by reference); `K`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `C`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`a0` (1/time) and `a1` (time): finite coefficients, for example from `rayleigh_coefficients`; `m` and `k`: n by n mass and stiffness matrices; `n`: size, default `nrow(m)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, or a matrix does not have n by n values.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### modal_damping_matrix

**In plain words:** Damping matrix of a many-mass system from a damping ratio for each mode: `C = M Phi diag(2 zeta omega) Phi' M`.

**Call:**

```cobol
       CALL "rm_dynamics_modal_damping_matrix" USING BY REFERENCE M PHI OMEGA2 ZETA
           BY VALUE N
           BY REFERENCE WORK C RM-DETAIL
           RETURNING ST
```

Types: `M`: table of COMP-2 (by reference); `PHI`: table of COMP-2 (by reference); `OMEGA2`: table of COMP-2 (by reference); `ZETA`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `WORK`: table of COMP-2 (by reference); `C`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`m`: n by n mass matrix; `phi`: n by n mode shapes (from `modes`, same order); `omega2`: squared natural frequencies, n values, each greater than 0; `zeta`: damping ratio of each mode, n values, no unit, finite and 0 or more; `n`: size, default `length(omega2)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, `zeta` is negative, or a length does not match.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### modal_damping_ratios

**In plain words:** The damping ratio of each mode of a damping matrix (the diagonal of `Phi' C Phi` in modal terms).

**Call:**

```cobol
       CALL "rm_dynamics_modal_damping_ratios" USING BY REFERENCE C PHI OMEGA2
           BY VALUE N
           BY REFERENCE ZETA RM-DETAIL
           RETURNING ST
```

Types: `C`: table of COMP-2 (by reference); `PHI`: table of COMP-2 (by reference); `OMEGA2`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `ZETA`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`c`: n by n damping matrix; `phi`: n by n mode shapes; `omega2`: squared natural frequencies, n values; `n`: size, default `length(omega2)`.

**Result:** vector of n damping ratios, no unit.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, or a length does not match.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### modal_force_frf

**In plain words:** Frequency response of each mode to a force pattern that goes up and down at the frequency `w`.

**Call:**

```cobol
       CALL "rm_dynamics_modal_force_frf" USING BY REFERENCE OMEGA2 PHI
           BY VALUE N ZETA
           BY REFERENCE FORCE
           BY VALUE W
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `OMEGA2`: table of COMP-2 (by reference); `PHI`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `ZETA`: `COMP-2` (by value); `FORCE`: table of COMP-2 (by reference); `W`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`omega2`: squared natural frequencies, n values; `phi`: n by n mode shapes; `zeta`: one damping ratio for all modes, no unit, finite and 0 or more; `force`: force pattern, n values; `w`: frequency of the push, in rad per time unit, finite and 0 or more; `n`: default `length(omega2)`.

**Result:** complex vector of n values (displacement per unit of force).

**It fails when:** a value is not finite, `omega2` is not greater than 0, `zeta` or `w` is negative, a length does not match, or the response has no end (`zeta` is 0 and `w` is a natural frequency).

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### modal_ground_frf

**In plain words:** Frequency response of each mode to a ground acceleration at the frequency `w`.

**Call:**

```cobol
       CALL "rm_dynamics_modal_ground_frf" USING BY REFERENCE OMEGA2 PHI
           BY VALUE N
           BY REFERENCE GAMMA
           BY VALUE ZETA W
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `OMEGA2`: table of COMP-2 (by reference); `PHI`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `GAMMA`: table of COMP-2 (by reference); `ZETA`: `COMP-2` (by value); `W`: `COMP-2` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`omega2`, `phi`, `zeta`, `w`, `n` as in `modal_force_frf`; `gamma`: participation factor of each mode, n values.

**Result:** complex vector of n values (relative displacement per unit of ground acceleration).

**It fails when:** the same cases as `modal_force_frf`, or a length of `gamma` that does not match.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### modal_time_history

**In plain words:** Displacement of one degree of freedom of a many-mass system under a ground acceleration record, by the sum of the modes.

**Call:**

```cobol
       CALL "rm_dynamics_modal_time_history" USING BY REFERENCE OMEGA2 PHI
           BY VALUE N
           BY REFERENCE GAMMA
           BY VALUE ZETA
           BY REFERENCE AG
           BY VALUE SAMPLES DT DOF
           BY REFERENCE WORK OUT RM-DETAIL
           RETURNING ST
```

Types: `OMEGA2`: table of COMP-2 (by reference); `PHI`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `GAMMA`: table of COMP-2 (by reference); `ZETA`: `COMP-2` (by value); `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `DT`: `COMP-2` (by value); `DOF`: `BINARY-DOUBLE UNSIGNED` (by value); `WORK`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`omega2`, `phi`, `gamma`: as above (n values, n by n, n values); `zeta`: one damping ratio, no unit; `ag`: ground acceleration at equal steps, not empty; `dt`: step, in time units, greater than 0; `dof`: the degree of freedom, counted from 0, less than n.

**Result:** vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared.

**It fails when:** a value or `ag` is not finite, `dt` is 0 or less, `omega2` is not greater than 0, `dof` is n or more, or a length does not match.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### newmark_mdof

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

**Call:**

```cobol
       CALL "rm_dynamics_newmark_mdof" USING BY REFERENCE M C K
           BY VALUE N DT
           BY REFERENCE P
           BY VALUE P-LEN
           BY REFERENCE U0 V0 WORK OUT RM-DETAIL
           RETURNING ST
```

Types: `M`: table of COMP-2 (by reference); `C`: table of COMP-2 (by reference); `K`: table of COMP-2 (by reference); `N`: `BINARY-DOUBLE UNSIGNED` (by value); `DT`: `COMP-2` (by value); `P`: table of COMP-2 (by reference); `P-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `U0`: table of COMP-2 (by reference); `V0`: table of COMP-2 (by reference); `WORK`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`m`, `c`, `k`: n by n matrices; `dt`: step, greater than 0; `p`: load, sample by sample (n values for each sample); `u0`, `v0`: start state, n values each; `n`: default `length(u0)`.

**Result:** list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom.

**It fails when:** `n` is 0, `dt` is 0 or less, a value is not finite, `m` is not positive definite, or a length does not match.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### newmark_bilinear

**In plain words:** Newmark method for a system with a bilinear (elastic, then yielding) spring.

**Call:**

```cobol
       CALL "rm_dynamics_newmark_bilinear" USING BY REFERENCE RM-SDOF
           BY VALUE YIELD-FORCE HARDENING DT
           BY REFERENCE P
           BY VALUE SAMPLES
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `YIELD-FORCE`: `COMP-2` (by value); `HARDENING`: `COMP-2` (by value); `DT`: `COMP-2` (by value); `P`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`sys`; `yield_force`: force at yield, in the unit of the load, greater than 0; `hardening`: slope after yield as a share of the elastic slope, in [0, 1]; `dt`: step, greater than 0; `p`: load for each sample.

**Result:** matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], or `dt` is 0 or less.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### energy_history

**In plain words:** The energies of a system under a ground acceleration record, at each sample.

**Call:**

```cobol
       CALL "rm_dynamics_energy_history" USING BY REFERENCE RM-SDOF
           BY VALUE DT
           BY REFERENCE AG
           BY VALUE SAMPLES
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `DT`: `COMP-2` (by value); `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`sys`; `dt`: step, greater than 0; `ag`: ground acceleration, not empty.

**Result:** matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`.

**It fails when:** `dt` is 0 or less, `ag` is empty or a value is not finite.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### input_energy_spectrum

**In plain words:** Largest input energy and its equivalent velocity for a list of periods.

**Call:**

```cobol
       CALL "rm_dynamics_input_energy_spectrum" USING BY REFERENCE AG
           BY VALUE SAMPLES DT ZETA
           BY REFERENCE PERIODS
           BY VALUE PERIODS-LEN
           BY REFERENCE OUT RM-DETAIL
           RETURNING ST
```

Types: `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `DT`: `COMP-2` (by value); `ZETA`: `COMP-2` (by value); `PERIODS`: table of COMP-2 (by reference); `PERIODS-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`ag`; `dt`; `zeta`: damping ratio, no unit, finite and 0 or more; `periods`: in time units, each greater than 0.

**Result:** matrix with one row for each period and the columns `max_input`, `equivalent_velocity`.

**It fails when:** `ag` is empty, a value is not finite, `dt` is 0 or less, `zeta` is negative, or a period is 0 or less.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### response_spectrum_total

**In plain words:** Largest relative velocity and largest total acceleration for a list of periods.

**Call:**

```cobol
       CALL "rm_dynamics_response_spectrum_total" USING BY REFERENCE AG
           BY VALUE SAMPLES DT ZETA
           BY REFERENCE PERIODS
           BY VALUE PERIODS-LEN
           BY REFERENCE WORK OUT RM-DETAIL
           RETURNING ST
```

Types: `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `DT`: `COMP-2` (by value); `ZETA`: `COMP-2` (by value); `PERIODS`: table of COMP-2 (by reference); `PERIODS-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `WORK`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`ag`; `dt`; `zeta`; `periods`: as for `input_energy_spectrum`.

**Result:** matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`).

**It fails when:** the same cases as `input_energy_spectrum`.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### ductility_demand

**In plain words:** The largest displacement over the yield displacement for a system with a bilinear spring.

**Call:**

```cobol
       CALL "rm_dynamics_ductility_demand" USING BY REFERENCE RM-SDOF
           BY VALUE YIELD-FORCE HARDENING DT
           BY REFERENCE AG
           BY VALUE SAMPLES
           BY REFERENCE WORK OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `YIELD-FORCE`: `COMP-2` (by value); `HARDENING`: `COMP-2` (by value); `DT`: `COMP-2` (by value); `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `WORK`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`sys`; `yield_force`: greater than 0; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the ductility (no unit).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], `dt` is 0 or less, or `ag` is empty.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### yield_strength_for_ductility

**In plain words:** The yield force at which a system reaches a given ductility.

**Call:**

```cobol
       CALL "rm_dynamics_yield_strength_for_ductility" USING BY REFERENCE RM-SDOF
           BY VALUE MU HARDENING DT
           BY REFERENCE AG
           BY VALUE SAMPLES
           BY REFERENCE WORK OUT RM-DETAIL
           RETURNING ST
```

Types: `RM-SDOF`: record RM-SDOF; `MU`: `COMP-2` (by value); `HARDENING`: `COMP-2` (by value); `DT`: `COMP-2` (by value); `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `WORK`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`sys`; `mu`: wanted ductility, 1 or more; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the yield force, in the unit of the load.

**It fails when:** a value is not finite, `mu` is less than 1, `hardening` is outside [0, 1], or the search does not converge (`not_converged`).

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

### constant_ductility_spectrum

**In plain words:** The yield force and the displacement that give one ductility, for a list of periods.

**Call:**

```cobol
       CALL "rm_dynamics_constant_ductility_spectrum" USING BY REFERENCE AG
           BY VALUE SAMPLES DT ZETA MU HARDENING
           BY REFERENCE PERIODS
           BY VALUE PERIODS-LEN
           BY REFERENCE WORK OUT RM-DETAIL
           RETURNING ST
```

Types: `AG`: table of COMP-2 (by reference); `SAMPLES`: `BINARY-DOUBLE UNSIGNED` (by value); `DT`: `COMP-2` (by value); `ZETA`: `COMP-2` (by value); `MU`: `COMP-2` (by value); `HARDENING`: `COMP-2` (by value); `PERIODS`: table of COMP-2 (by reference); `PERIODS-LEN`: `BINARY-DOUBLE UNSIGNED` (by value); `WORK`: table of COMP-2 (by reference); `OUT`: table of COMP-2 (by reference); `RM-DETAIL`: record RM-DETAIL. `ST` is `PIC S9(9) COMP-5`; the call gives 0 on success.

**Inputs:**
`ag`; `dt`; `zeta`; `mu`: wanted ductility; `hardening`; `periods`: each greater than 0.

**Result:** matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`.

**It fails when:** the cases of `yield_strength_for_ductility`, or a period that is 0 or less.

The status `ST` is the kind, plus 256 times (position + 1) when a position applies. `RM-DETAIL` has the field and the reason.

## Examples

The program `cobol/examples/functions.cob` calls one function from three groups: a system and its free shake (`free_response`), a harmonic load (`harmonic_response`) and a combined modal response (`srss`). Its output is in `cobol/examples/functions.out`; `cobol/run_tests.sh` runs it and compares the output.

```cobol
      *> Example: one call from three groups of functions. Build: see cobol/run_tests.sh.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMDETAIL.
       COPY RMSDOF.
       01 ST       PIC S9(9) COMP-5.
       01 W        USAGE COMP-2 VALUE 2.
       01 Z        USAGE COMP-2 VALUE 0.
       01 U0       USAGE COMP-2 VALUE 1.
       01 V0       USAGE COMP-2 VALUE 0.
       01 T        USAGE COMP-2 VALUE 1.5707963267948966.
       01 OUT3.
          05 OUT3-V USAGE COMP-2 OCCURS 3 TIMES.
       01 R        USAGE COMP-2 VALUE 1.
       01 OUT5.
          05 OUT5-V USAGE COMP-2 OCCURS 5 TIMES.
       01 RESP.
          05 RESP-V USAGE COMP-2 OCCURS 3 TIMES.
       01 SRSS-OUT USAGE COMP-2.
       01 N        USAGE BINARY-DOUBLE UNSIGNED VALUE 3.
       PROCEDURE DIVISION.
       MAIN.
      *> Group 1: a system and its free shake. Omega is 2, so the period is pi; at t = pi/2 u is -1.
           CALL "rm_dynamics_sdof_new" USING BY VALUE W Z
               BY REFERENCE RM-SDOF RM-DETAIL RETURNING ST
           CALL "rm_dynamics_free_response" USING BY REFERENCE RM-SDOF
               BY VALUE U0 V0 T
               BY REFERENCE OUT3 RM-DETAIL RETURNING ST
           DISPLAY "free_response u = " OUT3-V(1) " status " ST
      *> Group 2: harmonic load. With no damping and r = 0.5 the factor rd is 1 / (1 - 0.25).
           MOVE 0.5 TO R
           CALL "rm_dynamics_harmonic_response" USING BY VALUE Z R
               BY REFERENCE OUT5 RM-DETAIL RETURNING ST
           DISPLAY "harmonic_response rd = " OUT5-V(1) " status " ST
      *> Group 3: combine three modal responses (3, 4 and 12).
           MOVE 3 TO RESP-V(1)
           MOVE 4 TO RESP-V(2)
           MOVE 12 TO RESP-V(3)
           CALL "rm_dynamics_srss" USING BY REFERENCE RESP
               BY VALUE N BY REFERENCE SRSS-OUT RM-DETAIL RETURNING ST
           DISPLAY "srss = " SRSS-OUT " status " ST
           STOP RUN.
```

Output:

```text
free_response u = -1 status +0000000000
harmonic_response rd = 1.333333333333333 status +0000000000
srss = 13 status +0000000000
```

## Numbers with an uncertainty (optional)

`COPY RMUNCERT.` in the data division and `COPY RMUNCALL.` at the end of the procedure division
add the entries that end in `-U`. They call the C functions that end in `_propagate`, because COBOL
passes arrays by reference. The table `RM-FUNCTIONS-U` lists each function in scope (see
`docs/uncertainty-scope.md`).

```cobol
       MOVE 2 TO RM-U-FN                 *> row of rayleigh_ratio in RM-FUNCTIONS-U
       MOVE 0.5 TO RM-U-VALUE(1)         MOVE 0.01   TO RM-U-STD(1)
       MOVE 0.002 TO RM-U-VALUE(2)       MOVE 0.0001 TO RM-U-STD(2)
       MOVE 10 TO RM-U-VALUE(3)          MOVE 0      TO RM-U-STD(3)
       PERFORM RM-CALL-U
```

One measured number (value and standard deviation) for each input, in the order of the plain call.
A standard deviation of 0 is an exact input. The value in `RM-U-OUT-VALUE` has the same bits as the
plain result; `RM-U-OUT-STD` is the standard deviation and `RM-U-OUT-GRAD` the gradient (row k, column i
at `(k - 1) * inputs + i`). `zeta_from_decay` also takes `RM-U-CYCLES`.

### How to read the note

Read `RM-U-OUT-NOTE(k)` of every output. The status `RM-U-STATUS` is 0 also when the note is not 0.
Note 0: nothing to report. Otherwise note = kind + 256 * (input position + 1). Kind 1 is `near_limit`
(the result is valid, the named input is within 2 standard deviations of its limit). Kind 2 is
`unavailable` (value and standard deviation are NaN). The call `rm_dynamics_note_text` gives the text.
A negative, infinite or NaN standard deviation gives an error of kind `RM-DYNAMICS-BAD-STD-DEV`.

The example program is `cobol/examples/uncertain.cob`. The test `cobol/tests/replay_u.cob` replays
`tests/data/uncertain_reference.tsv`; `tests/cobol_uncertain.rs` fails when a function in scope has no
entry. Run both with `cobol/run_tests.sh`.

## Release notes
Newest first. Only changes that a COBOL user can see are here.
- 0.1.2: this page lists each function of the library with its call, inputs, result and errors.

## Help
If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

## Technical notes
To check this page, run `python3 tools/check_pages.py`. To run the examples, run `cobol/run_tests.sh`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
