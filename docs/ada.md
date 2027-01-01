# ricemath_dynamics, for Ada (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

## What it does

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
The Ada library has the same functions as the Rust crate. It is written in Ada 2022. It does not read files and it does not allocate memory: you give it the output arrays.

## Install

The crate is not in the Alire index yet. Make a copy of this repository. Then, in your crate, run this command. The crate name is the name in `ada/alire.toml`:

```sh
alr with ricemath_dynamics --use=<path of the copy>/ada
```

Or use the project file in `ada/` with `gprbuild`. Build the library and point your project file at it:

```sh
cd ada
gprbuild -P ricemath_dynamics.gpr
```

```ada
with "path/to/ada/ricemath_dynamics.gpr";
```

You need a GNAT compiler with Ada 2022 support. Use `--use` until the crate is in the Alire index.

## Use

The root package is generic. Make one copy for `Float` or `Long_Float`. Each part is a generic child package: make a copy of it in the same way.

```ada
package Core is new Ricemath_Dynamics (Long_Float);
package Free is new Core.Free;
```

A system is the record `Core.Sdof` with the fields `Omega` (circular frequency) and `Zeta` (damping ratio). `Omega` must be positive and finite. `Zeta` must be finite and not negative. The functions do not check the system.

A call that can fail returns a result record. Check the `Ok` field first. If `Ok` is `False`, the `Failure` field holds the error. No function raises an exception for a bad input.

## Units

Use one consistent unit system. With metres, seconds and kilograms, `Omega` is rad/s, `Zeta` has no unit, periods and time steps are seconds, and `[u, v, a]` is in m, m/s and m/s². Angles are in radians. A load `P` for a SDOF system is force per mass (m/s²); for ground acceleration use `P = -Ag`. Pulse results are per unit static deflection. Matrices are row-major. `Phi (J*N + I)` is the component `I` of mode `J`, counted from zero. The function sections give the units of each call.

## Errors

| Kind | Meaning | Text from `Error_Text` |
|---|---|---|
| `Invalid_Input` | A value is not finite, is out of range, or an array is too short. | `invalid input {name}: {reason}` |
| `Unstable` | The time step is too large for central difference. | `unstable: dt must be less than {limit}` |
| `Not_Positive_Definite` | The mass matrix is not positive definite. | `mass matrix not positive definite at column {column}` |
| `Not_Converged` | The mode solver did not converge. | `no convergence after {sweeps} sweeps` |

The checks run in the order that each function section gives. A failed call does not change the output arrays, unless the section says so.

## Functions

### `Free_Response`

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

Ada call: `Free.Free_Response (Sys, U0, V0, T)` returns `Free.State_Result`. Types: `Sdof`, then `Real` values. Units: `U0` length, `V0` length/time, `T` time. Limits: `U0`, `V0` finite; `T` finite and not negative. Result: `[u, v, a]`. Errors: `Invalid_Input` with name `u0`, `v0` or `t`.

```ada
Free.Free_Response (Sys, U0 => 1.0, V0 => 0.0, T => 0.5)
```

### `Step_Response`

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

Ada call: `Pulse.Step_Response (Sys, T)` returns `Pair_Result`. Units: `T` time. Limits: `T` finite and not negative. Result: `[u, v]`; `u` is per unit static deflection, `v` is per time. Errors: `Invalid_Input` with name `t`.

```ada
Pulse.Step_Response (Sys, 0.5)
```

### `Rectangular_Pulse_Response`

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

Ada call: `Pulse.Rectangular_Pulse_Response (Sys, Td, T)` returns `Pair_Result`. Units: `Td` and `T` time. Limits: `Td` finite and positive; `T` finite and not negative. Result: `[u, v]`. Errors: `Invalid_Input` with name `td` or `t`.

```ada
Pulse.Rectangular_Pulse_Response (Sys, 0.2, 0.5)
```

### `Ramp_Step_Response`

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

Ada call: `Pulse.Ramp_Step_Response (Sys, Tr, T)` returns `Pair_Result`. Units: `Tr` rise time, `T` time. Limits: `Tr` finite and positive; `T` finite and not negative. Result: `[u, v]`. Errors: `Invalid_Input` with name `tr` or `t`.

```ada
Pulse.Ramp_Step_Response (Sys, 0.2, 0.5)
```

### `Half_Sine_Pulse_Response`

**In plain words:** Tells you how a system moves under a load that rises and falls like half a sine wave. Use it for a short smooth shock. This function is in the Ada and Go libraries.

Ada call: `Pulse.Half_Sine_Pulse_Response (Sys, Td, T)` returns `Pair_Result`. Units, limits and errors are as for `Rectangular_Pulse_Response`. Result: `[u, v]`.

```ada
Pulse.Half_Sine_Pulse_Response (Sys, 0.2, 0.5)
```

### `Triangular_Pulse_Response`

**In plain words:** Tells you how a system moves under a load that rises in a straight line to a peak and falls back in a straight line. Use it for a shock with a sharp peak.

Ada call: `Pulse.Triangular_Pulse_Response (Sys, Td, T)` returns `Pair_Result`. Units, limits and errors are as for `Rectangular_Pulse_Response`. Result: `[u, v]`.

```ada
Pulse.Triangular_Pulse_Response (Sys, 0.2, 0.5)
```

### `Harmonic_Response`

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

Ada call: `Harmonic.Harmonic_Response (Zeta, R)` returns `Harmonic.Response_Result`. Units: `Zeta` and `R` (frequency ratio) have no unit. Limits: both finite and not negative; `R = 1` with `Zeta = 0` is an error. Result: `[Rd, phase, Rv, Ra, Tr]`; the phase is in radians. Errors: `Invalid_Input` with name `zeta` or `r`.

```ada
Harmonic.Harmonic_Response (Zeta => 0.05, R => 0.8)
```

### `Resonance_Peak`

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

Ada call: `Harmonic.Resonance_Peak (Zeta)` returns `Pair_Result`. Limits: `Zeta` finite and positive. Result: `[r_peak, rd_peak]`, no unit. Errors: `Invalid_Input` with name `zeta`.

```ada
Harmonic.Resonance_Peak (0.05)
```

### `Piecewise_Exact`

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

Ada call: `Piecewise.Piecewise_Exact (Sys, Dt, P, Init, Out_Rows)` returns `Status`. Units: `Dt` time, `P` length/time², `Init` is `[u0, v0]`. Limits: `Dt` finite and positive; `P` not empty and finite; `Out_Rows` has one row per sample. Result: `Out_Rows (i)` is `[u, v, a]` at time `i*Dt`. Errors: `Invalid_Input` with name `dt`, `p`, `u0`, `v0` or `out`.

```ada
S := Piecewise.Piecewise_Exact (Sys, 0.01, P, [0.0, 0.0], Rows);
```

### `Piecewise_Peak`

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

Ada call: `Piecewise.Piecewise_Peak (Sys, Dt, P)` returns `Piecewise.Peak_Result`. Units: `Dt` time, `P` length/time², result length. Limits: `Dt` finite and positive; `P` not empty and finite. Errors: `Invalid_Input` with name `dt` or `p`.

```ada
Piecewise.Piecewise_Peak (Sys, 0.01, P)
```

### `Newmark`

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

Ada call: `Newmark.Newmark (Sys, Gamma, Beta, Dt, P, Init, Out_Rows)` returns `Status`. Units: `Gamma` and `Beta` have no unit, `Dt` time, `P` length/time², `Init` is `[u0, v0]`. Limits: `Gamma`, `Beta` and `Dt` finite and positive; `P` not empty and finite; `Out_Rows` at least as long as `P`. Use `Gamma = 0.5` and `Beta = 0.25` for the average acceleration method. Result: `Out_Rows (i)` is `[u, v, a]`. Errors: `Invalid_Input`, checked before any write.

```ada
S := Newmark.Newmark (Sys, 0.5, 0.25, 0.01, P, [0.0, 0.0], Rows);
```

### `Newmark_Mdof`

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

`Newmark.Newmark_Mdof (M, C, K, N, Dt, P, U0, V0, Work, Output)` returns
`Status`. Matrices use row order. Loads contain N force values per time step.
Each output step contains N displacements, N velocities, then N accelerations.
Use `Newmark_Mdof_Work_Len (N)` workspace elements and at least `3*P'Length`
output elements. Array lower bounds may differ. Invalid inputs preserve the
output; a factor failure can change the workspace.


### `Newmark_Mdof_Work_Len`

**In plain words:** Tells you how many numbers of work memory the many-mass Newmark method needs. Use it to make the work array the right size.

Ada call: `Newmark.Newmark_Mdof_Work_Len (N)` returns `Natural`: `2*N*(N+1)` numbers. The count saturates at `Natural'Last` on overflow. It has no error result.

```ada
Newmark.Newmark_Mdof_Work_Len (3)  --  24
```

### `Central_Difference`

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

Ada call: `Central.Central_Difference (Sys, Dt, P, Init, Out_Rows)` returns `Central.Step_Result`. Units: `Dt` time, `P` length/time², `Init` is `[u0, v0]`. Limits: `Dt` finite and positive; `Omega*Dt` less than 2. Result: `[u, v, a]` per sample. Errors: `Invalid_Input`, then `Unstable` with the limit `2/Omega`.

```ada
S := Central.Central_Difference (Sys, 0.01, P, [0.0, 0.0], Rows);
```

### `Response_Spectrum`

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

Ada call: `Spectrum.Response_Spectrum (Ag, Dt, Zeta, Periods, Out_Rows)` returns `Status`. Units: `Ag` acceleration, `Dt` and `Periods` time. Limits: `Ag` not empty and finite; `Dt` finite and positive; `Zeta` finite and not negative; every period finite and positive; `Out_Rows` has one row per period. Result: row `J` is `[SD, PSV, PSA]`: displacement, pseudo-velocity and pseudo-acceleration. Errors: `Invalid_Input` with name `ag`, `dt`, `zeta`, `periods` or `out`.

```ada
S := Spectrum.Response_Spectrum (Ag, 0.01, 0.05, Periods, Rows);
```

### `Response_Spectrum_Total`

**In plain words:** Tells you the largest velocity and the largest total acceleration of systems of many periods under a ground record. Use it when you need the total acceleration, not only the relative one.

Ada call: `Spectrum.Response_Spectrum_Total (Ag, Dt, Zeta, Periods, Work, Out_Rows)` returns `Status`. `Work` has one row per sample. Result: row `J` of `Out_Rows` is `[SV, SA]`. Errors: as `Response_Spectrum`, then `work`.

```ada
S := Spectrum.Response_Spectrum_Total (Ag, 0.01, 0.05, Periods, Work, Rows);
```

### `Energy_History`

**In plain words:** Tells you how the energy of a system changes during a ground record: moving, spent in damping, stored in the spring, and put in by the ground. Use it to see where the energy of a quake goes.

Ada call: `Piecewise.Energy_History (Sys, Dt, Ag, Out_Rows)` returns `Status`. `Out_Rows` is a `Row4_Array` with one row per sample. Units: `Dt` time, `Ag` ground acceleration (not its negative), energies per unit mass (length²/time²). Limits: `Dt` finite and positive; `Ag` not empty and finite. Result: row `I` is `[E_K, E_D, E_S, E_I]` (kinetic, damping, strain, input); row 1 is all zero. The balance `E_I - (E_K + E_D + E_S)` closes to the trapezoid error only. Errors: `Invalid_Input` with name `dt`, `ag` or `out`; `Out_Rows` does not change on an error.

```ada
S := Piecewise.Energy_History ((Omega => 2.0, Zeta => 0.0), 0.1, [1.0, 1.0, 1.0], Rows);
```

Output (`Rows (3)`): `[1.89558306658022E-02, 0.0, 7.78920833476568E-04, 1.96689250974693E-02]`.

### `Input_Energy_Spectrum`

**In plain words:** Tells you the largest input energy, and the speed that has the same energy, for systems of many periods under a ground record. Use it to compare how much energy a record puts into structures.

Ada call: `Piecewise.Input_Energy_Spectrum (Ag, Dt, Zeta, Periods, Out_Rows)` returns `Status`. `Out_Rows` is a `Row2_Array` with one row per period. Units: `Ag` acceleration, `Dt` and `Periods` time, result per unit mass: energy length²/time², equivalent velocity length/time. Limits: `Ag` not empty and finite; `Dt` finite and positive; `Zeta` finite and not negative; every period finite and positive. Result: row `J` is `[max E_I, sqrt (2 max E_I)]`. Errors: `Invalid_Input` with name `ag`, `dt`, `zeta`, `periods`, `out` or `omega`; earlier rows can change on a later error.

```ada
S := Piecewise.Input_Energy_Spectrum ([0.0, 1.0, 0.0, -1.0, 0.0], 0.1, 0.05, [0.5], Rows);
```

Output: `Rows (1) = [1.48102850392064E-02, 1.72106275534661E-01]`.

### `Newmark_Bilinear`

**In plain words:** Tells you how a system moves when its spring is elastic up to a yield force and softer after that. Use it for a structure that yields in a strong shake.

Ada call: `Newmark.Newmark_Bilinear (Sys, Yield_Force, Hardening, Dt, P, Out_Rows)` returns `Status`. `Out_Rows` is a `Row4_Array` with one row per sample; the system starts at rest. Units: `Yield_Force` and `P` force per unit mass (length/time²), `Hardening` the share of the elastic stiffness after yield (no unit), `Dt` time. Limits: `Yield_Force` finite and positive; `Hardening` finite and in [0, 1]; `Dt` finite and positive; `P` not empty and finite. Result: row `I` is `[u, v, a, fs]`; row 1 is `[0, 0, P(1), 0]`. Errors: `Invalid_Input` with name `yield_force`, `hardening`, `dt`, `p` or `out`, before any write.

```ada
S := Newmark.Newmark_Bilinear ((Omega => 2.0, Zeta => 0.05), 0.1, 0.05, 0.01, [0.0, 1.0, 0.0], Rows);
```

Output (`Rows (2)`): `[2.49725302167616E-05, 4.99450604335231E-03, 9.98901208670463E-01, 9.98901208670463E-05]`.

### `Ductility_Demand`

**In plain words:** Tells you how far a yielding system moves compared with the move at which it starts to yield. Use it to see how much a system uses its ability to bend without breaking.

Ada call: `Spectrum.Ductility_Demand (Sys, Yield_Force, Hardening, Dt, Ag, Work)` returns `Spectrum.Real_Result`. `Work` is a `Row4_Array` with one row per sample. Units: `Yield_Force` and `Ag` acceleration, `Dt` time, result no unit (peak `|u|` over `Yield_Force / omega²`). Limits: as `Newmark_Bilinear`. Errors: `Invalid_Input` with name `yield_force`, `hardening`, `dt`, `ag` or `work`.

```ada
V := Spectrum.Ductility_Demand ((Omega => 2.0, Zeta => 0.05), 1.0, 0.0, 0.01, [0.0, 0.0], Work);
```

Output: `V.Value = 0.0`.

### `Yield_Strength_For_Ductility`

**In plain words:** Tells you the yield force that a system needs to keep its ductility at a chosen value. Use it to size the strength for a given allowed damage.

Ada call: `Spectrum.Yield_Strength_For_Ductility (Sys, Mu, Hardening, Dt, Ag, Work)` returns `Spectrum.Real_Result`. Units: result force per unit mass (acceleration), `Mu` and `Hardening` no unit. Limits: `Mu` finite and at least 1; others as `Ductility_Demand`. `Mu = 1` gives the elastic strength. Errors: `Invalid_Input` with name `mu`, `hardening`, `dt`, `ag` or `work`; `Not_Converged` when the record gives no response or no strength reaches `Mu`.

```ada
V := Spectrum.Yield_Strength_For_Ductility ((Omega => 2.0, Zeta => 0.05), 1.0, 0.0, 0.01, [1.0, 1.0, 1.0], Work);
```

Output: `V.Value = 7.98642021196522E-04`.

### `Constant_Ductility_Spectrum`

**In plain words:** Tells you, for systems of many periods, the yield force that keeps the ductility at one chosen value. Use it to draw a strength spectrum for a given allowed damage.

Ada call: `Spectrum.Constant_Ductility_Spectrum (Ag, Dt, Zeta, Mu, Hardening, Periods, Work, Out_Rows)` returns `Status`. `Work` has one row per sample and `Out_Rows` (a `Row3_Array`) one row per period. Units: `Ag` acceleration, `Dt` and `Periods` time. Result: row `J` is `[fy, fy/omega², f0/fy]`: yield force per unit mass, yield displacement and the ratio of the elastic strength to `fy` (1 for `Mu = 1`). Errors: `Invalid_Input` with name `ag`, `dt`, `zeta`, `mu`, `hardening`, `periods`, `work` or `out`; `Not_Converged` as `Yield_Strength_For_Ductility`; finished rows stay when a later period fails.

```ada
S := Spectrum.Constant_Ductility_Spectrum ([1.0, 1.0, 1.0], 0.01, 0.05, 1.0, 0.0, [1.0], Work, Rows);
```

Output: `Rows (1) = [7.84319028968233E-03, 1.98670330920676E-04, 1.0]`.

### `Rayleigh_Coefficients`

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

Ada call: `Damping.Rayleigh_Coefficients (Omega_I, Omega_J, Zeta_I, Zeta_J)` returns `Pair_Result`. Units: frequencies rad/time. Limits: both frequencies finite, positive and different; both ratios finite and not negative. Result: `[a0, a1]`; `a0` is 1/time and `a1` is time. Errors: `Invalid_Input`.

```ada
Damping.Rayleigh_Coefficients (6.0, 30.0, 0.05, 0.05)
```

### `Rayleigh_Ratio`

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

Ada call: `Damping.Rayleigh_Ratio (A0, A1, Omega)` returns `Damping.Real_Result`. Limits: `A0` and `A1` finite; `Omega` finite and positive. Result: the ratio, no unit. Errors: `Invalid_Input`.

```ada
Damping.Rayleigh_Ratio (0.5, 0.002, 10.0)
```

### `Zeta_From_Decay`

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

Ada call: `Damping.Zeta_From_Decay (U_First, U_Last, Cycles)` returns `Damping.Real_Result`. Units: two peak amplitudes in one length unit, `Cycles` a count. Limits: both amplitudes finite and positive; `U_Last` not above `U_First`; `Cycles` at least 1. Errors: `Invalid_Input`.

```ada
Damping.Zeta_From_Decay (1.0, 0.5, 5)
```

### `Zeta_From_Half_Power`

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

Ada call: `Damping.Zeta_From_Half_Power (F1, F2)` returns `Damping.Real_Result`. Units: two frequencies in one unit. Limits: both finite and positive; `F2` above `F1`. Errors: `Invalid_Input`.

```ada
Damping.Zeta_From_Half_Power (9.5, 10.5)
```

### `Rayleigh_Damping_Matrix`

**In plain words:** Tells you the damping matrix that comes from the mass matrix and the stiffness matrix with two Rayleigh numbers. Use it to fill the damping matrix of a many-mass system.

Ada call: `Damping.Rayleigh_Damping_Matrix (A0, A1, M, K, N, C)` returns `Status`. Matrices are row-major with `N*N` numbers. Units: `C` is mass/time. Errors: `Invalid_Input` for `N`, a nonfinite value or a short `C`.

```ada
S := Damping.Rayleigh_Damping_Matrix (0.5, 0.002, M, K, 2, C);
```

### `Modal_Damping_Matrix`

**In plain words:** Tells you the damping matrix that gives each mode the damping ratio that you choose. Use it when you know the damping of each mode.

Ada call: `Damping.Modal_Damping_Matrix (M, Phi, Omega2, Zeta, N, Work, C)` returns `Status`. Modes are mass-normalized. `Omega2` must be positive and `Zeta` not negative. Errors: `Invalid_Input`.

```ada
S := Damping.Modal_Damping_Matrix (M, Phi, Omega2, Zeta, 2, Work, C);
```

### `Modal_Damping_Ratios`

**In plain words:** Tells you the damping ratio that a damping matrix gives to each mode. Use it to check a damping matrix.

Ada call: `Damping.Modal_Damping_Ratios (C, Phi, Omega2, N, Zeta)` returns `Status`. Result: one ratio per mode in `Zeta`, no unit. Errors: `Invalid_Input`.

```ada
S := Damping.Modal_Damping_Ratios (C, Phi, Omega2, 2, Zeta);
```

### `Modes_Work_Len`

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

Ada call: `Modes.Modes_Work_Len (N)` returns `3*N*N`, a count of numbers. It has no error result.

```ada
Modes.Modes_Work_Len (2)  --  12
```

### `Modes`

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

Ada call: `Modes.Modes (K, M, N, Omega2, Phi, Work)` returns `Status`. Matrices are row-major. Units: `Omega2` is rad²/time², sorted from small to large. The modes in `Phi` are normalized to the mass matrix. Errors: `Invalid_Input`, `Not_Positive_Definite` (with the column) or `Not_Converged` (after 30 sweeps).

```ada
S := Modes.Modes (K, M, 2, Omega2, Phi, Work);
```

### `Participation`

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

Ada call: `Modal.Participation (M, N, Phi, Iota)` returns `Pair_Result`. `Iota` is the direction vector, no unit. Result: `[gamma, m_eff]`; `m_eff` is a mass. Errors: `Invalid_Input` for `N`, a short or nonfinite array, or a modal mass that is not positive.

```ada
Modal.Participation (M, 2, Phi, Iota)
```

### `Srss`

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

Ada call: `Modal.Srss (R)` returns `Modal.Real_Result`. Units: those of `R`. Limits: `R` not empty and finite. Errors: `Invalid_Input` with name `r`.

```ada
Modal.Srss ([3.0, 4.0])  --  5.0
```

### `Cqc_Correlation`

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

Ada call: `Modal.Cqc_Correlation (Beta, Zeta)` returns `Modal.Real_Result`. `Beta` is the frequency ratio of the two modes. Limits: finite; `Zeta` positive. Result: a number from 0 to 1, no unit. Errors: `Invalid_Input` with name `beta` or `zeta`.

```ada
Modal.Cqc_Correlation (1.0, 0.05)  --  1.0
```

### `Cqc`

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

Ada call: `Modal.Cqc (R, Omega, Zeta)` returns `Modal.Real_Result`. `R` and `Omega` have one entry per mode; `Omega` is in rad/time and positive. Errors: `Invalid_Input` with name `r`, `omega` or `zeta`.

```ada
Modal.Cqc ([3.0, 4.0], [6.0, 6.2], 0.05)
```

### `Modal_Time_History`

**In plain words:** Tells you the displacement of one degree of freedom at every time step, under a ground record, from the modes. Use it after `Modes` and `Participation`.

Ada call: `Modal.Modal_Time_History (Omega2, Phi, N, Gamma, Zeta, Ag, Dt, Dof, Work, Out_Data)` returns `Status`. `Dof` counts from 0. `Work` holds 3 rows. A failed call writes nothing. Errors: `Invalid_Input`.

```ada
S := Modal.Modal_Time_History (Omega2, Phi, 2, Gamma, 0.05, Ag, 0.01, 0, Work, Disp);
```

### `Modal_Force_Frf`

**In plain words:** Tells you the displacement of a system at every degree of freedom for a force that goes up and down at one frequency. Use it for a frequency response.

Ada call: `Modal.Modal_Force_Frf (Omega2, Phi, N, Zeta, Force, W, Out_Data)` returns `Status`. `W` is in rad/time. Result: pairs `[re, im]` in length. Errors: `Invalid_Input`; `W` at an undamped resonance is an error.

```ada
S := Modal.Modal_Force_Frf (Omega2, Phi, 2, 0.05, Force, 5.0, Out_Pairs);
```

### `Modal_Ground_Frf`

**In plain words:** Tells you the displacement of a system for each unit of ground acceleration at one frequency. Use it for a frequency response to ground movement.

Ada call: `Modal.Modal_Ground_Frf (Omega2, Phi, N, Gamma, Zeta, W, Out_Data)` returns `Status`. Result: pairs `[re, im]`, in time². Errors: as `Modal_Force_Frf`.

```ada
S := Modal.Modal_Ground_Frf (Omega2, Phi, 2, Gamma, 0.05, 5.0, Out_Pairs);
```

## Helper functions

These helpers are public too. Most programs do not need them.

- `Transition`: the exact step of free motion, `EC` and `ES`, in package `Free`.
- `Input_Check`, `Factor` and `Solve`: the matrix helpers of `Newmark.Mdof_Support`.
- `From_F64`, `From_U32`, `To_F64`, `Abs_Value`, `Min`, `Max`, `Is_NaN`, `Is_Finite`: number helpers of the root package.
- `Text`: the decimal text of a count, in package `Ricemath_Dynamics_Counts`.
- `Hypot`, `Invalid` and `Error_Text`: the root helpers for errors and lengths.

## Example

The program below is `ada/examples/doc_example.adb`. A test keeps this text and the output equal to the files. It uses three main functions and one error case.

<!-- example code: ada/examples/doc_example.adb -->

```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Dynamics;
with Ricemath_Dynamics.Free;
with Ricemath_Dynamics.Harmonic;
with Ricemath_Dynamics.Pulse;

package body Doc_Example is

   package Core is new Ricemath_Dynamics (Long_Float);
   package Free is new Core.Free;
   package Harmonic is new Core.Harmonic;
   package Pulse is new Core.Pulse;

   LF : constant Character := Ada.Characters.Latin_1.LF;

   function Num (X : Long_Float) return String is
      Text : String (1 .. 12);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Num;

   function Output return String is
      Sys      : constant Core.Sdof := (Omega => 6.0, Zeta => 0.05);
      Free_Out : constant Free.State_Result :=
        Free.Free_Response (Sys, U0 => 1.0, V0 => 0.0, T => 0.5);
      Harm     : constant Harmonic.Response_Result :=
        Harmonic.Harmonic_Response (Zeta => 0.05, R => 0.8);
      Step     : constant Core.Pair_Result := Pulse.Step_Response (Sys, 0.5);
      Bad      : constant Free.State_Result :=
        Free.Free_Response (Sys, U0 => 1.0, V0 => 0.0, T => -1.0);
   begin
      return
        "free u = "
        & Num (Free_Out.Value (1))
        & LF
        & "harmonic rd = "
        & Num (Harm.Value (1))
        & LF
        & "step u = "
        & Num (Step.Value (1))
        & LF
        & "error: "
        & Core.Error_Text (Bad.Failure)
        & LF;
   end Output;

end Doc_Example;
```

The program prints this text:

<!-- example output -->

```text
free u = -0.845392
harmonic rd = 2.711631
step u = 1.845392
error: invalid input t: must be finite and not negative
```

## Numbers with an uncertainty

This section is optional. The calls above do not change when you do not use it. The package `Ricemath_Dynamics_Uncertain` calls the C library of this repository (`ricemath_dynamics_uncertain.h`), so link the static library of the `capi` crate when you use it.

For each function that can take numbers with an uncertainty, the package has a function with the same name. It takes one `Measured` (`Value`, `Std_Dev`) for each input, in the order of the plain function, and an optional correlation matrix `Corr` (row-major; independent inputs when you give none). `Std_Dev` 0 is an exact input. The functions are `Rayleigh_Coefficients`, `Rayleigh_Ratio`, `Zeta_From_Decay`, `Zeta_From_Half_Power`, `Cqc_Correlation`, `Harmonic_Response`, `Resonance_Peak`, `Free_Response`, `Step_Response`, `Rectangular_Pulse_Response`, `Ramp_Step_Response`, `Half_Sine_Pulse_Response`, `Triangular_Pulse_Response`, `Sdof_New`, `Sdof_From_Period`, `Sdof_From_Mass_Stiffness`, `Sdof_Period` and `Sdof_Damped_Omega`. Plain and uncertain call, side by side:

```ada
Plain : constant Real_Result := Rayleigh_Ratio (0.5, 0.002, 3.0);
Unc   : constant Uncertain_Result :=
  Rayleigh_Ratio (Measure (0.5, 0.01), Measure (0.002, 0.0001), Measure (3.0, 0.05));
```

The result has one `Output` for each output (`Value`, `Std_Dev`, `Note`) and the full gradient `Gradient (K, I)`. The value has the same bits as the plain result. Read the `Note` of every output: `Status` 0 does not mean that `Note` is 0. `Kind (O)` is `Near_Limit` when an input, plus or minus 2 standard deviations, leaves its range (the result is valid; `Input_Position (O)` names the input) or `Unavailable` when the output has no valid +/- (`Value (O)` then raises `Unavailable_Output`). `Image (O)` gives the text of the note. A negative, infinite or NaN `Std_Dev` gives a `Status` of 8. Plain calls do not change.

The helper `Measure` (`Value`, `Std_Dev`) makes a `Measured` from plain numbers. `Kind` gives the kind of the note, `Input_Position` gives the position (1 ...) of the input that the note names, or 0, and `Image` gives the text of the note.

## Release notes

- 0.1.1: the first Ada release. It has every public function of the Rust crate, and the pulse, damping and modal functions that the Go library has.

## Licence

Copyright (c) 2026 Kevin J. Rice. You can use the library under the MIT licence or the Apache Licence 2.0, at your option.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
