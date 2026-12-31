# dynamics, for Kotlin (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.

The Kotlin package is `com.ricemath.dynamics.kotlin`. It is a thin layer over the [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) package `com.ricemath.dynamics`. It does no calculation. Each function has named arguments, and the result of a single-time response reads as `State(u, v, a)`.

## Install

The package is for the desktop and server JVM, with Java 22 or later. It does not run on Android. You need the C library of this project, `libricemath_dynamics_capi`, `javac` and `kotlinc`.

1. Build the C library: `cargo build --release -p ricemath-dynamics-capi`.
2. Compile the Java classes: `javac --release 22 -d out/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp out/java -d out/kotlin $(find kotlin/src/main/kotlin -name '*.kt')`.
4. Run your program with `java --enable-native-access=ALL-UNNAMED -Dricemath.dynamics.lib=/path/to/libricemath_dynamics_capi.so`. Put `out/java`, `out/kotlin` and `kotlin-stdlib.jar` on the class path.

## Quick start

A tank on a tower has a natural period of 0.5 seconds and 5 percent damping. The program below builds the system, asks for its free vibration after 0.25 seconds, reads a damping ratio from two measured frequencies, and then shows what an error looks like.

```kotlin
package com.ricemath.dynamics.kotlin.example

import com.ricemath.dynamics.kotlin.DynamicsException
import com.ricemath.dynamics.kotlin.freeResponse
import com.ricemath.dynamics.kotlin.measured
import com.ricemath.dynamics.kotlin.sdofFromPeriod
import com.ricemath.dynamics.kotlin.toState
import com.ricemath.dynamics.kotlin.zetaFromHalfPower
import java.util.Locale

fun main() {
    val tank = sdofFromPeriod(period = 0.5, zeta = 0.05)
    val state = freeResponse(sys = tank, u0 = 1.0, v0 = 0.0, t = 0.25).toState()
    println(String.format(Locale.ROOT, "omega = %.4f", tank.omega()))
    println(String.format(Locale.ROOT, "u = %.4f, v = %.4f, a = %.4f", state.u, state.v, state.a))
    val damping = zetaFromHalfPower(f1 = measured(0.95, 0.01), f2 = measured(1.05, 0.01))
    println(String.format(Locale.ROOT, "zeta = %.4f, stdDev = %.4f, warnings = %s", damping.value(), damping.stdDev(), damping.warnings()))
    try {
        sdofFromPeriod(period = -1.0, zeta = 0.05)
    } catch (e: DynamicsException) {
        println("kind = ${e.kind()}, field = ${e.field()}")
    }
}
```

This is what it prints:

<!-- expected output of kotlin/src/test/kotlin/ReadmeExample.kt -->
```text
omega = 12.5664
u = -0.8545, v = -0.0423, a = 134.9842
zeta = 0.0497, stdDev = 0.0069, warnings = []
kind = INVALID_INPUT, field = period
```

## Number types

Each function has a `Double` form and a `Float` form. The `Double` form takes `Double`, `DoubleArray` and `Sdof`. The `Float` form takes `Float`, `FloatArray` and `SdofF32`. Use one form for the whole calculation. Use one unit system for all inputs. Angles are in radians.

Where the C library fills a buffer, the function makes the buffer and returns it as an array. A history has 3 values for each sample: `u`, `v` and `a`.

## Errors

When the library rejects an input, the function throws `DynamicsException`. It never gives you a status number. Read it with:
- `kind()`: the error kind, an `ErrorKind`, for example `INVALID_INPUT`, `UNSTABLE`, `NOT_POSITIVE_DEFINITE`, `NOT_CONVERGED`, `INVALID_ARGUMENT` (an array has the wrong length, so the library was not called) or `BAD_STD_DEV`.
- `field()`: the name of the input that is wrong, for example `period`.
- `reason()`: a short text.
- `position()`, `expected()`, `found()` and `index()`: where and how the input is wrong. Each has a `has...()` function that tells you if the library set it.

The example above prints `kind = INVALID_INPUT, field = period`, because a period of -1 is not allowed. The program goes on after an error.

The list "Not in this package" at the end of the page names the functions of the C library that have no Kotlin call, each with its reason.

## Numbers with a standard deviation

A function that takes `Measured` numbers (made with `measured(value, stdDev)`) gives you an `Uncertain` result, or an array of them. Read `value()`, the nominal result, and `stdDev()`, its standard deviation, in the unit of the result. `gradient()` shows how much each input moves the result. `warnings()` is a list of notes: a note such as `near_limit` means that the input is close to a limit of the formula, so the standard deviation may be too small. A result with no valid standard deviation throws an error of kind `UNAVAILABLE`. The `...Propagate` functions take arrays of values and standard deviations, and an optional correlation matrix `corr`.

## Functions

The table has one line for each function. A function with the form `float` or `uncertain` shares the line of the `double` form.

<!-- begin generated: function table (tools/gen_kotlin.py) -->

| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `modesWorkLen` | double | `n`: the number of masses (the order of the matrices) | The needed length of the work list: 3 times `n` times `n`. |
| `newmarkMdofWorkLen` | double | `n`: number of degrees of freedom | the work length |
| `version` | double | none | the version |
| `newmark` | double, float | `sys`: the system; `gamma`, `beta`: the two settings of the method, no unit; `dt`: time step, in time units; `p`: the load per unit mass, in length per time squared; `init`: `[u0, v0]`, the start displacement and speed; `out`: a list of rows to fill | In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. |
| `centralDifference` | double, float | `sys`: the system; `dt`: time step, in time units; `p`: the load per unit mass, in length per time squared; `init`: `[u0, v0]`, the start displacement and speed; `out`: a list of rows to fill | In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. |
| `piecewiseExact` | double, float | `sys`: the system; `dt`: time step, in time units; `p`: the load per unit mass, one value for each step, in length per time squared; `init`: `[u0, v0]`, the start displacement and speed; `out`: a list of rows to fill | In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were. |
| `piecewisePeak` | double, float | `sys`: the system; `dt`: time step, in time units; `p`: the load per unit mass, in length per time squared | The largest absolute displacement at the sample times, in length units. It is 0 or more. |
| `responseSpectrum` | double, float | `ag`: the ground acceleration record, for example in m/s²; `dt`: time step of the record, in time units; `zeta`: damping ratio, no unit; `periods`: the natural periods to check, in the time unit of `dt`; `out`: a list of rows to fill | In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s². |
| `modes` | double, float | `k`: the stiffness matrix, `n` by `n`, row by row, force per length; `m`: the mass matrix, `n` by `n`, row by row, in mass units; `n`: the number of masses; `omega2`: a list of `n` places for the squares of the natural frequencies, in (radians per unit time) squared; `phi`: a list of `n` times `n` places for the mode shapes; `work`: a list with at least `modes_work_len(n)` places | The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`. |
| `participation` | double, float | `m`: the mass matrix, `n` by `n`, in mass units; `n`: the number of masses; `phi`: one mode shape of `n` finite values; `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground) | `[gamma, m_eff]`: the participation factor and the effective modal mass. |
| `srss` | double, float | `r`: the peak value of each mode, all in one unit | The combined value, in the unit of `r`. It is 0 or more. |
| `cqc` | double, float | `r`: the peak value of each mode, all in one unit; `omega`: the natural frequency of each mode, in the same order as `r`; `zeta`: one damping ratio for all modes, no unit | The combined value, in the unit of `r`. It is 0 or more. |
| `sdofNew` | double, float, uncertain | `omega`: natural frequency, in radians per unit time; `zeta`: damping ratio, no unit | An `Sdof` system. |
| `sdofFromPeriod` | double, float, uncertain | `period`: natural period, in time units; `zeta`: damping ratio, no unit | An `Sdof` system with `omega` equal to 2 pi divided by `period`. |
| `sdofFromMassStiffness` | double, float, uncertain | `m`: mass, for example in kg; `k`: stiffness, force per length, for example in N/m; `c`: damping coefficient, force per speed, for example in N s/m; All three must use one unit system | An `Sdof` system. |
| `harmonicResponse` | double, float, uncertain | `zeta`: damping ratio, no unit; `r`: the frequency of the push divided by the natural frequency, no unit | `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility. |
| `resonancePeak` | double, float, uncertain | `zeta`: damping ratio, no unit | `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1. |
| `rayleighCoefficients` | double, float, uncertain | `omega_i`, `omega_j`: two natural frequencies, in radians per unit time; `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit | `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative. |
| `rayleighRatio` | double, float, uncertain | `a0`: the part of the mass, in 1/time; `a1`: the part of the stiffness, in time; `omega`: the frequency, in radians per unit time | The damping ratio, no unit. |
| `zetaFromDecay` | double, float, uncertain | `u_first`: a peak at the start, in any unit; `u_last`: a later peak, in the same unit; `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more | The damping ratio, no unit. |
| `zetaFromHalfPower` | double, float, uncertain | `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2; `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second) | The damping ratio, no unit. |
| `cqcCorrelation` | double, float, uncertain | `beta`: the frequency of one mode divided by the frequency of the other, no unit; `zeta`: the damping ratio of both modes, no unit | The correlation, between 0 and 1. It is 1 when `beta` is 1. |
| `sdofPeriod` | double, float, uncertain | none | The natural period, in the time unit of `omega`. It is greater than 0. |
| `sdofDampedOmega` | double, float, uncertain | none | The damped frequency, in radians per unit time. It is between 0 and `omega`. |
| `freeResponse` | double, float, uncertain | `sys`: the system; `u0`: start displacement, in length units; `v0`: start speed, in length per time; `t`: time after the start, in time units | `[u, v, a]`: displacement, speed and acceleration at time `t`. |
| `stepResponse` | double, float, uncertain | `sys`: the system; `t`: time after the load starts, in time units | `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values. |
| `rectangularPulseResponse` | double, float, uncertain | `sys`: the system; `td`: how long the load acts, in time units; `t`: time after the load starts, in time units | `[u, v]`: displacement and speed per unit of static deflection. |
| `rampStepResponse` | double, float, uncertain | `sys`: the system; `tr`: the rise time, in time units; `t`: time after the load starts, in time units | `[u, v]`: displacement and speed per unit of static deflection. |
| `rayleighDampingMatrix` | double, float | none | n by n matrix `C`. |
| `modalDampingMatrix` | double, float | none | n by n matrix `C`. |
| `modalDampingRatios` | double, float | none | vector of n damping ratios, no unit. |
| `newmarkBilinear` | double, float | none | matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement). |
| `newmarkMdof` | double, float | none | list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom. |
| `energyHistory` | double, float | none | matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`. |
| `inputEnergySpectrum` | double, float | none | matrix with one row for each period and the columns `max_input`, `equivalent_velocity`. |
| `modalTimeHistory` | double, float | none | vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared. |
| `modalForceFrf` | double, float | none | complex vector of n values (displacement per unit of force). |
| `modalGroundFrf` | double, float | none | complex vector of n values (relative displacement per unit of ground acceleration). |
| `responseSpectrumTotal` | double, float | none | matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`). |
| `ductilityDemand` | double, float | none | one number, the ductility (no unit). |
| `yieldStrengthForDuctility` | double, float | none | one number, the yield force, in the unit of the load. |
| `constantDuctilitySpectrum` | double, float | none | matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`. |
| `halfSinePulseResponse` | double, float, uncertain | none | named vector `c(u, v)`: displacement and speed per unit of static deflection. |
| `triangularPulseResponse` | double, float, uncertain | none | named vector `c(u, v)`: displacement and speed per unit of static deflection. |
| `rayleighCoefficientsPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `rayleighRatioPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `zetaFromDecayPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `zetaFromHalfPowerPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `cqcCorrelationPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `harmonicResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `resonancePeakPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `freeResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `stepResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `rectangularPulseResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `rampStepResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `halfSinePulseResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `triangularPulseResponsePropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `sdofNewPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `sdofFromPeriodPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `sdofFromMassStiffnessPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `sdofPeriodPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |
| `sdofDampedOmegaPropagate` | uncertain | `value`, `stdDev` (each in the unit of the plain input), `corr` (optional) | one `Uncertain` for each output, in the unit of the plain result |

### sdofNew

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**Inputs:**
- `omega`: natural frequency, in radians per unit time. It must be finite, normal and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system.

**It fails when:** `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`).

### sdofFromPeriod

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**Inputs:**
- `period`: natural period, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system with `omega` equal to 2 pi divided by `period`.

**It fails when:** `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`).

### sdofFromMassStiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**Inputs:**
- `m`: mass, for example in kg. It must be finite and greater than 0.
- `k`: stiffness, force per length, for example in N/m. It must be finite and greater than 0.
- `c`: damping coefficient, force per speed, for example in N s/m. It must be finite and 0 or more.
- All three must use one unit system.

**Result:** An `Sdof` system.

**It fails when:** `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite.

### sdofPeriod

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**Result:** The natural period, in the time unit of `omega`. It is greater than 0.

**It fails when:** it never fails.

### sdofDampedOmega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**Result:** The damped frequency, in radians per unit time. It is between 0 and `omega`.

**It fails when:** it never fails.

### freeResponse

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Inputs:**
- `sys`: the system.
- `u0`: start displacement, in length units. It must be finite.
- `v0`: start speed, in length per time. It must be finite.
- `t`: time after the start, in time units. It must be finite and 0 or more.

**Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`.

**It fails when:** `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type.

### stepResponse

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Inputs:**
- `sys`: the system.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values.

**It fails when:** `t` is not finite or is less than 0, or the answer is too large for the number type.

### rectangularPulseResponse

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Inputs:**
- `sys`: the system.
- `td`: how long the load acts, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

### rampStepResponse

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Inputs:**
- `sys`: the system.
- `tr`: the rise time, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

### harmonicResponse

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `r`: the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

**Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility.

**It fails when:** `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type.

### resonancePeak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and greater than 0.

**Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1.

**It fails when:** `zeta` is not finite or not greater than 0.

### piecewiseExact

**In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

### piecewisePeak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

**Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more.

**It fails when:** `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite.

### newmark

**In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.

**Inputs:**
- `sys`: the system.
- `gamma`, `beta`: the two settings of the method, no unit. Both must be finite and greater than 0. The pair 1/2 and 1/4 is the average acceleration method. The pair 1/2 and 1/6 is the linear acceleration method.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`.

### centralDifference

**In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init`: `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out`: a list of rows to fill. It needs at least as many rows as `p`.

**Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`.

**It fails when:** `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable").

### responseSpectrum

**In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.

**Inputs:**
- `ag`: the ground acceleration record, for example in m/s². It must not be empty. Every value must be finite.
- `dt`: time step of the record, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `periods`: the natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0.
- `out`: a list of rows to fill. It needs at least one row for each period.

**Result:** In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s².

**It fails when:** `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type.

### rayleighCoefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Inputs:**
- `omega_i`, `omega_j`: two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

**Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative.

**It fails when:** a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0.

### rayleighRatio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Inputs:**
- `a0`: the part of the mass, in 1/time. It must be finite.
- `a1`: the part of the stiffness, in time. It must be finite.
- `omega`: the frequency, in radians per unit time. It must be finite and greater than 0.

**Result:** The damping ratio, no unit.

**It fails when:** `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0.

### zetaFromDecay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Inputs:**
- `u_first`: a peak at the start, in any unit. It must be finite and greater than 0.
- `u_last`: a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more.

**Result:** The damping ratio, no unit.

**It fails when:** a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0.

### zetaFromHalfPower

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Inputs:**
- `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

**Result:** The damping ratio, no unit.

**It fails when:** a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`.

### modesWorkLen

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**Inputs:**
- `n`: the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

**Result:** The needed length of the work list: 3 times `n` times `n`.

**It fails when:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

### modes

**In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.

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

**Inputs:**
- `m`: the mass matrix, `n` by `n`, in mass units. All entries must be finite.
- `n`: the number of masses. It must be 1 or more.
- `phi`: one mode shape of `n` finite values.
- `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground).

**Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass.

**It fails when:** `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0.

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite.

### cqcCorrelation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Inputs:**
- `beta`: the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta`: the damping ratio of both modes, no unit. It must be finite and greater than 0.

**Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1.

**It fails when:** `beta` or `zeta` is not finite or not greater than 0.

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega`: the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta`: one damping ratio for all modes, no unit. It must be finite and greater than 0.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0.

### halfSinePulseResponse

**In plain words:** Response of a system to a load shaped like half a sine wave, then no load.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

### triangularPulseResponse

**In plain words:** Response of a system to a load shaped like a triangle (up to the middle of `td`, then down), then no load.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

### rayleighDampingMatrix

**In plain words:** Damping matrix `C = a0 M + a1 K` of a many-mass system.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, or a matrix does not have n by n values.

### modalDampingMatrix

**In plain words:** Damping matrix of a many-mass system from a damping ratio for each mode: `C = M Phi diag(2 zeta omega) Phi' M`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, `zeta` is negative, or a length does not match.

### modalDampingRatios

**In plain words:** The damping ratio of each mode of a damping matrix (the diagonal of `Phi' C Phi` in modal terms).

**Result:** vector of n damping ratios, no unit.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, or a length does not match.

### modalForceFrf

**In plain words:** Frequency response of each mode to a force pattern that goes up and down at the frequency `w`.

**Result:** complex vector of n values (displacement per unit of force).

**It fails when:** a value is not finite, `omega2` is not greater than 0, `zeta` or `w` is negative, a length does not match, or the response has no end (`zeta` is 0 and `w` is a natural frequency).

### modalGroundFrf

**In plain words:** Frequency response of each mode to a ground acceleration at the frequency `w`.

**Result:** complex vector of n values (relative displacement per unit of ground acceleration).

**It fails when:** the same cases as `modal_force_frf`, or a length of `gamma` that does not match.

### modalTimeHistory

**In plain words:** Displacement of one degree of freedom of a many-mass system under a ground acceleration record, by the sum of the modes.

**Result:** vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared.

**It fails when:** a value or `ag` is not finite, `dt` is 0 or less, `omega2` is not greater than 0, `dof` is n or more, or a length does not match.

### newmarkMdof

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

**Result:** list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom.

**It fails when:** `n` is 0, `dt` is 0 or less, a value is not finite, `m` is not positive definite, or a length does not match.

### newmarkBilinear

**In plain words:** Newmark method for a system with a bilinear (elastic, then yielding) spring.

**Result:** matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], or `dt` is 0 or less.

### energyHistory

**In plain words:** The energies of a system under a ground acceleration record, at each sample.

**Result:** matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`.

**It fails when:** `dt` is 0 or less, `ag` is empty or a value is not finite.

### inputEnergySpectrum

**In plain words:** Largest input energy and its equivalent velocity for a list of periods.

**Result:** matrix with one row for each period and the columns `max_input`, `equivalent_velocity`.

**It fails when:** `ag` is empty, a value is not finite, `dt` is 0 or less, `zeta` is negative, or a period is 0 or less.

### responseSpectrumTotal

**In plain words:** Largest relative velocity and largest total acceleration for a list of periods.

**Result:** matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`).

**It fails when:** the same cases as `input_energy_spectrum`.

### ductilityDemand

**In plain words:** The largest displacement over the yield displacement for a system with a bilinear spring.

**Result:** one number, the ductility (no unit).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], `dt` is 0 or less, or `ag` is empty.

### yieldStrengthForDuctility

**In plain words:** The yield force at which a system reaches a given ductility.

**Result:** one number, the yield force, in the unit of the load.

**It fails when:** a value is not finite, `mu` is less than 1, `hardening` is outside [0, 1], or the search does not converge (`not_converged`).

### constantDuctilitySpectrum

**In plain words:** The yield force and the displacement that give one ductility, for a list of periods.

**Result:** matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`.

**It fails when:** the cases of `yield_strength_for_ductility`, or a period that is 0 or less.

### Not in this package

- `rm_dynamics_error_kind`: it turns a status code of the C library into an error kind; a status code never goes back to you as a number, and ErrorKind is the error kind.
- `rm_dynamics_error_kind_name`: it gives the name of an error kind; ErrorKind has its own name.
- `rm_dynamics_note_text`: the text of a warning is in Uncertain.warnings(); no status or note number goes back to you.
- `rm_dynamics_rayleigh_coefficients_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_rayleigh_coefficients_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_rayleigh_ratio_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_rayleigh_ratio_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_zeta_from_decay_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_zeta_from_decay_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_zeta_from_half_power_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_zeta_from_half_power_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_cqc_correlation_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_cqc_correlation_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_harmonic_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_harmonic_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_resonance_peak_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_resonance_peak_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_free_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_free_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_step_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_step_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_rectangular_pulse_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_rectangular_pulse_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_ramp_step_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_ramp_step_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_half_sine_pulse_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_half_sine_pulse_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_triangular_pulse_response_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_triangular_pulse_response_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_new_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_new_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_from_period_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_from_period_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_from_mass_stiffness_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_from_mass_stiffness_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_period_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_period_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_damped_omega_f32_u`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_sdof_damped_omega_f32_propagate`: the uncertain form has the double precision only: Uncertain and Measured hold double values.
- `rm_dynamics_rayleigh_ratio_batch`: the forms of this language come with its own task.
- `rm_dynamics_rayleigh_ratio_batch_f32`: the forms of this language come with its own task.
- `rm_dynamics_rayleigh_ratio_batch_ratio`: the forms of this language come with its own task.
- `rm_dynamics_rayleigh_ratio_batch_i64`: the forms of this language come with its own task.
- `rm_dynamics_cqc_correlation_batch`: the forms of this language come with its own task.
- `rm_dynamics_cqc_correlation_batch_f32`: the forms of this language come with its own task.
- `rm_dynamics_cqc_correlation_batch_ratio`: the forms of this language come with its own task.
- `rm_dynamics_cqc_correlation_batch_i64`: the forms of this language come with its own task.

<!-- end generated: function table -->

## Release notes
No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
