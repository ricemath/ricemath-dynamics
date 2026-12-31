# dynamics, for Java (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.

The Java package is `com.ricemath.dynamics`. It calls the C library of this project through the Foreign Function and Memory API of Java. It has no other package and no JNI code.

## Install

You need Java 22 or newer. Java 22 is the first Java with the final Foreign Function and Memory API.

Install the package with the version of this release:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-dynamics</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-dynamics:0.1.2'
```

If the registry does not have this version, build it from the source. You need Rust and a copy of this repository.

1. Build the C library: `cargo build --release -p ricemath-dynamics-capi`.
2. Compile the classes: `javac --release 22 -d out $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-dynamics.jar -C out .`.
4. Run your program with `-cp ricemath-dynamics.jar`, with `--enable-native-access=ALL-UNNAMED`, and with `-Dricemath.dynamics.lib=target/release/libricemath_dynamics_capi.so` (the system property that names the C library).

The jar from the registry holds the C library for each platform, so you install no C library.

Run your program with `--enable-native-access=ALL-UNNAMED`.

Platforms in the jar (`native/<os>-<arch>/<file>`): linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64.
The loader copies the file of your platform to a private temporary folder, loads it and removes it when the process ends. On another platform the error names the platform and the property `ricemath.dynamics.lib`.

The package finds the library in this order:
1. The file named by the system property `ricemath.dynamics.lib`.
2. The file named by the environment variable `RICEMATH_DYNAMICS_LIB`.
3. The library packed in the jar for your platform.
4. The system library path.

If none works, the error `LIBRARY_UNAVAILABLE` names the property `ricemath.dynamics.lib` and the expected file name, for example `libricemath_dynamics_capi.so`.

## Quick start

A tank on a tower has a natural period of 0.5 seconds and 5 percent damping. The program below builds the system, asks for its free vibration after 0.25 seconds, and then shows what an error looks like.

```java
package com.ricemath.dynamics;

/** The example of java/README.md. */
public final class ReadmeExample {
    private ReadmeExample() {
    }

    /**
     * Prints the example output.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        Sdof tank = Dynamics.sdofFromPeriod(0.5, 0.05);
        double[] state = Dynamics.freeResponse(tank, 1.0, 0.0, 0.25);
        System.out.printf("omega = %.4f%n", tank.omega());
        System.out.printf("u = %.4f, v = %.4f, a = %.4f%n", state[0], state[1], state[2]);
        try {
            Dynamics.sdofFromPeriod(-1.0, 0.05);
        } catch (DynamicsException e) {
            System.out.println("kind = " + e.kind() + ", field = " + e.field());
        }
    }
}
```

This is what it prints:

<!-- expected output of java/src/test/java/com/ricemath/dynamics/ReadmeExample.java -->
```text
omega = 12.5664
u = -0.8545, v = -0.0423, a = 134.9842
kind = INVALID_INPUT, field = period
```

## Number types

Each function has two forms. The `double` form takes `double`, `double[]` and the record `Sdof`. The `float` form takes `float`, `float[]` and the record `SdofF32`. Use one form for the whole calculation.

Where the C library fills a buffer, the Java method makes the buffer and returns it as an array. A history has 3 values for each sample: `u`, `v` and `a`. Use one unit system for all inputs. Angles are in radians.

Each call uses its own confined memory and keeps nothing after it returns. The methods keep no state, so more than one thread can call them at the same time.

## Errors

When the library rejects an input, the method throws `DynamicsException`. It is unchecked. It never gives you a status number. It has:
- `kind()`: the error kind, an `ErrorKind`: `INVALID_INPUT`, `UNSTABLE`, `NOT_POSITIVE_DEFINITE`, `NOT_CONVERGED`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. Two more kinds come from Java: `INVALID_ARGUMENT` (an array has the wrong length, so the library was not called) and `LIBRARY_UNAVAILABLE` (the library could not be loaded).
- `field()`: the name of the input that is wrong, for example `period`.
- `position()`: the zero-based place of the input in the call, or -1.
- `reason()`: a short text.
- `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()`, each with a `has...()` method that tells you if the library set it. `argumentCode()` is the code of the C argument.

The example above prints `kind = INVALID_INPUT, field = period`, because a period of -1 is not allowed. The program goes on after an error.

Not in Java: `rm_dynamics_error_kind` and `rm_dynamics_error_kind_name`. The reason: they turn a status code of the C library into an error kind. A status code never goes back to you as a number, and `ErrorKind` is the error kind. No function of the C library takes a callback, so the package has no functional interface.

## Functions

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

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] newmark(Sdof sys, double gamma, double beta, double dt, double[] p, double[] init)`
- `static float[] newmark(SdofF32 sys, float gamma, float beta, float dt, float[] p, float[] init)`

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

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] centralDifference(Sdof sys, double dt, double[] p, double[] init)`
- `static float[] centralDifference(SdofF32 sys, float dt, float[] p, float[] init)`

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

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] piecewiseExact(Sdof sys, double dt, double[] p, double[] init)`
- `static float[] piecewiseExact(SdofF32 sys, float dt, float[] p, float[] init)`

### piecewisePeak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

**Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more.

**It fails when:** `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double piecewisePeak(Sdof sys, double dt, double[] p)`
- `static float piecewisePeak(SdofF32 sys, float dt, float[] p)`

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

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] responseSpectrum(double[] ag, double dt, double zeta, double[] periods)`
- `static float[] responseSpectrum(float[] ag, float dt, float zeta, float[] periods)`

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

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static Modes modes(double[] k, double[] m, int n)`
- `static ModesF32 modes(float[] k, float[] m, int n)`

### participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**Inputs:**
- `m`: the mass matrix, `n` by `n`, in mass units. All entries must be finite.
- `n`: the number of masses. It must be 1 or more.
- `phi`: one mode shape of `n` finite values.
- `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground).

**Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass.

**It fails when:** `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] participation(double[] m, int n, double[] phi, double[] iota)`
- `static float[] participation(float[] m, int n, float[] phi, float[] iota)`

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double srss(double[] r)`
- `static float srss(float[] r)`

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega`: the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta`: one damping ratio for all modes, no unit. It must be finite and greater than 0.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double cqc(double[] r, double[] omega, double zeta)`
- `static float cqc(float[] r, float[] omega, float zeta)`

### sdofNew

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**Inputs:**
- `omega`: natural frequency, in radians per unit time. It must be finite, normal and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system.

**It fails when:** `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`).

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static Sdof sdofNew(double omega, double zeta)`
- `static SdofF32 sdofNew(float omega, float zeta)`

### sdofFromPeriod

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**Inputs:**
- `period`: natural period, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system with `omega` equal to 2 pi divided by `period`.

**It fails when:** `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`).

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static Sdof sdofFromPeriod(double period, double zeta)`
- `static SdofF32 sdofFromPeriod(float period, float zeta)`

### sdofFromMassStiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**Inputs:**
- `m`: mass, for example in kg. It must be finite and greater than 0.
- `k`: stiffness, force per length, for example in N/m. It must be finite and greater than 0.
- `c`: damping coefficient, force per speed, for example in N s/m. It must be finite and 0 or more.
- All three must use one unit system.

**Result:** An `Sdof` system.

**It fails when:** `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static Sdof sdofFromMassStiffness(double m, double k, double c)`
- `static SdofF32 sdofFromMassStiffness(float m, float k, float c)`

### harmonicResponse

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `r`: the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

**Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility.

**It fails when:** `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] harmonicResponse(double zeta, double r)`
- `static float[] harmonicResponse(float zeta, float r)`

### resonancePeak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and greater than 0.

**Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1.

**It fails when:** `zeta` is not finite or not greater than 0.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] resonancePeak(double zeta)`
- `static float[] resonancePeak(float zeta)`

### rayleighCoefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Inputs:**
- `omega_i`, `omega_j`: two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

**Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative.

**It fails when:** a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] rayleighCoefficients(double omegaI, double omegaJ, double zetaI, double zetaJ)`
- `static float[] rayleighCoefficients(float omegaI, float omegaJ, float zetaI, float zetaJ)`

### rayleighRatio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Inputs:**
- `a0`: the part of the mass, in 1/time. It must be finite.
- `a1`: the part of the stiffness, in time. It must be finite.
- `omega`: the frequency, in radians per unit time. It must be finite and greater than 0.

**Result:** The damping ratio, no unit.

**It fails when:** `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double rayleighRatio(double a0, double a1, double omega)`
- `static float rayleighRatio(float a0, float a1, float omega)`

### zetaFromDecay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Inputs:**
- `u_first`: a peak at the start, in any unit. It must be finite and greater than 0.
- `u_last`: a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more.

**Result:** The damping ratio, no unit.

**It fails when:** a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double zetaFromDecay(double uFirst, double uLast, int cycles)`
- `static float zetaFromDecay(float uFirst, float uLast, int cycles)`

### zetaFromHalfPower

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Inputs:**
- `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

**Result:** The damping ratio, no unit.

**It fails when:** a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double zetaFromHalfPower(double f1, double f2)`
- `static float zetaFromHalfPower(float f1, float f2)`

### cqcCorrelation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Inputs:**
- `beta`: the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta`: the damping ratio of both modes, no unit. It must be finite and greater than 0.

**Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1.

**It fails when:** `beta` or `zeta` is not finite or not greater than 0.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double cqcCorrelation(double beta, double zeta)`
- `static float cqcCorrelation(float beta, float zeta)`

### sdofPeriod

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**Inputs:** the system only.

**Result:** The natural period, in the time unit of `omega`. It is greater than 0.

**It fails when:** it never fails.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double sdofPeriod(Sdof sys)`
- `static float sdofPeriod(SdofF32 sys)`

### sdofDampedOmega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**Inputs:** the system only.

**Result:** The damped frequency, in radians per unit time. It is between 0 and `omega`.

**It fails when:** it never fails.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double sdofDampedOmega(Sdof sys)`
- `static float sdofDampedOmega(SdofF32 sys)`

### freeResponse

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Inputs:**
- `sys`: the system.
- `u0`: start displacement, in length units. It must be finite.
- `v0`: start speed, in length per time. It must be finite.
- `t`: time after the start, in time units. It must be finite and 0 or more.

**Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`.

**It fails when:** `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] freeResponse(Sdof sys, double u0, double v0, double t)`
- `static float[] freeResponse(SdofF32 sys, float u0, float v0, float t)`

### stepResponse

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Inputs:**
- `sys`: the system.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values.

**It fails when:** `t` is not finite or is less than 0, or the answer is too large for the number type.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] stepResponse(Sdof sys, double t)`
- `static float[] stepResponse(SdofF32 sys, float t)`

### rectangularPulseResponse

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Inputs:**
- `sys`: the system.
- `td`: how long the load acts, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] rectangularPulseResponse(Sdof sys, double td, double t)`
- `static float[] rectangularPulseResponse(SdofF32 sys, float td, float t)`

### rampStepResponse

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Inputs:**
- `sys`: the system.
- `tr`: the rise time, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] rampStepResponse(Sdof sys, double tr, double t)`
- `static float[] rampStepResponse(SdofF32 sys, float tr, float t)`

### rayleighDampingMatrix

**In plain words:** m,k,c have n n values.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] rayleighDampingMatrix(double a0, double a1, double[] m, double[] k, int n)`
- `static float[] rayleighDampingMatrix(float a0, float a1, float[] m, float[] k, int n)`

### modalDampingMatrix

**In plain words:** m,phi,work,c have n n values; omega2,zeta have n.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] modalDampingMatrix(double[] m, double[] phi, double[] omega2, double[] zeta, int n)`
- `static float[] modalDampingMatrix(float[] m, float[] phi, float[] omega2, float[] zeta, int n)`

### modalDampingRatios

**In plain words:** c,phi have n n values; omega2,zeta have n.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] modalDampingRatios(double[] c, double[] phi, double[] omega2, int n)`
- `static float[] modalDampingRatios(float[] c, float[] phi, float[] omega2, int n)`

### newmarkBilinear

**In plain words:** p has samples values; out has samples rows [u,v,a,plastic displacement].

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] newmarkBilinear(Sdof sys, double yieldForce, double hardening, double dt, double[] p)`
- `static float[] newmarkBilinear(SdofF32 sys, float yieldForce, float hardening, float dt, float[] p)`

### newmarkMdof

**In plain words:** m,c,k have n n values; u0,v0 have n; p has p_len values (sample-major); out has 3 p_len values; work has newmark_mdof_work_len(n). Work may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] newmarkMdof(double[] m, double[] c, double[] k, int n, double dt, double[] p, double[] u0, double[] v0)`
- `static float[] newmarkMdof(float[] m, float[] c, float[] k, int n, float dt, float[] p, float[] u0, float[] v0)`

### energyHistory

**In plain words:** ag has samples values; out has samples rows [kinetic,strain,damping,input].

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] energyHistory(Sdof sys, double dt, double[] ag)`
- `static float[] energyHistory(SdofF32 sys, float dt, float[] ag)`

### inputEnergySpectrum

**In plain words:** ag has samples values; periods has periods_len values; out has periods_len pairs. Earlier rows may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] inputEnergySpectrum(double[] ag, double dt, double zeta, double[] periods)`
- `static float[] inputEnergySpectrum(float[] ag, float dt, float zeta, float[] periods)`

### modalTimeHistory

**In plain words:** omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] modalTimeHistory(double[] omega2, double[] phi, int n, double[] gamma, double zeta, double[] ag, double dt, int dof)`
- `static float[] modalTimeHistory(float[] omega2, float[] phi, int n, float[] gamma, float zeta, float[] ag, float dt, int dof)`

### modalForceFrf

**In plain words:** omega2,force have n values; phi has n n; out has n [real,imaginary] pairs.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] modalForceFrf(double[] omega2, double[] phi, int n, double zeta, double[] force, double w)`
- `static float[] modalForceFrf(float[] omega2, float[] phi, int n, float zeta, float[] force, float w)`

### modalGroundFrf

**In plain words:** omega2,gamma have n values; phi has n n; out has n [real,imaginary] pairs.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] modalGroundFrf(double[] omega2, double[] phi, int n, double[] gamma, double zeta, double w)`
- `static float[] modalGroundFrf(float[] omega2, float[] phi, int n, float[] gamma, float zeta, float w)`

### responseSpectrumTotal

**In plain words:** ag has samples values; periods has periods_len values; work has samples triples; out has periods_len [SD,total acceleration] pairs. Work and earlier rows may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] responseSpectrumTotal(double[] ag, double dt, double zeta, double[] periods)`
- `static float[] responseSpectrumTotal(float[] ag, float dt, float zeta, float[] periods)`

### ductilityDemand

**In plain words:** ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double ductilityDemand(Sdof sys, double yieldForce, double hardening, double dt, double[] ag)`
- `static float ductilityDemand(SdofF32 sys, float yieldForce, float hardening, float dt, float[] ag)`

### yieldStrengthForDuctility

**In plain words:** ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double yieldStrengthForDuctility(Sdof sys, double mu, double hardening, double dt, double[] ag)`
- `static float yieldStrengthForDuctility(SdofF32 sys, float mu, float hardening, float dt, float[] ag)`

### constantDuctilitySpectrum

**In plain words:** ag has samples values; periods has periods_len; work has samples quadruples; out has periods_len [yield force,SD,ductility] triples. Work and earlier rows may change on error.

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] constantDuctilitySpectrum(double[] ag, double dt, double zeta, double mu, double hardening, double[] periods)`
- `static float[] constantDuctilitySpectrum(float[] ag, float dt, float zeta, float mu, float hardening, float[] periods)`

### halfSinePulseResponse

**In plain words:** Returns half_sine_pulse_response [u,v].

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] halfSinePulseResponse(Sdof sys, double td, double t)`
- `static float[] halfSinePulseResponse(SdofF32 sys, float td, float t)`

### triangularPulseResponse

**In plain words:** Returns triangular_pulse_response [u,v].

**In Java:** there are no `out` or `work` arguments: the method makes them and returns the result.

- `static double[] triangularPulseResponse(Sdof sys, double td, double t)`
- `static float[] triangularPulseResponse(SdofF32 sys, float td, float t)`

### modesWorkLen

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**Inputs:**
- `n`: the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

**Result:** The needed length of the work list: 3 times `n` times `n`.

**It fails when:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

**In Java:** the method gives the number as a `long`.

- `static long modesWorkLen(int n)`

### newmarkMdofWorkLen

**In plain words:** Returns the number of work values that the multi-degree Newmark method needs.

**In Java:** the method gives the number as a `long`.

- `static long newmarkMdofWorkLen(int n)`

### version

**In plain words:** Returns the version text of the C library.

**In Java:** the method gives the version as a `String`.

- `static String version()`

## Numbers with an uncertainty

Plain calls do not change: same method names, same arguments, same results, same errors. This section is only for a program that has measured inputs.

Each in-scope method has an overload with the same name. Each input becomes one `Measured(value, stdDev)`, in the order of the plain method. `Measured.exact(x)` is an input with no uncertainty. The system of a method such as `stepResponse` becomes a `MeasuredSdof(omega, zeta)`.

```java
double[] plain = Dynamics.harmonicResponse(0.05, 0.5);
Uncertain[] measured = Dynamics.harmonicResponse(new Measured(0.05, 0.005), new Measured(0.5, 0.01));
System.out.println(plain[0] + " " + measured[0].value() + " +/- " + measured[0].stdDev());
```

The value of an uncertain result has the same bits as the plain result. A result of type `Uncertain` has `value()`, `stdDev()`, `gradient()` (the partial derivatives, one for each input), `warnings()` and `isAvailable()`. The standard deviation uses the full gradient: the variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. The overload takes independent inputs. The method with the ending `Propagate` (for example `harmonicResponsePropagate(double[] value, double[] stdDev, double[][] corr)`) takes arrays and a correlation matrix; `corr` is `null` for independent inputs.

- A `stdDev` that is negative, infinite or NaN throws `DynamicsException` of kind `BAD_STD_DEV`. A matrix that is not valid gives `BAD_CORRELATION`.
- When an input, plus or minus 2 standard deviations, leaves its range, or the result is near a corner of the function, you get the full result and `warnings()` holds `near_limit: <input>`. `toString()` shows it, and the library writes one `System.Logger` message of level WARNING.
- When a seam makes an output unavailable, `isAvailable()` is false and `value()` throws `DynamicsException` of kind `UNAVAILABLE`. A method with one output throws it at once.
- The overloads use `double` only. The `float` methods keep their plain form.

The [guide page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, corners, unavailable outputs and correlated inputs.

## Release notes
Newest first. Only changes that a Java user can see are here.
- 0.1.2: first Java release. It has the functions of the C library, for `double` and `float`, with the loader, the error class and the records.

## Help
If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

The source of this package is in [the java folder](https://github.com/ricemath/ricemath-dynamics/tree/main/java).

## Technical notes
The methods follow the C header `capi/include/ricemath_dynamics.h`, one method for each function, in lowerCamelCase. The tests are plain Java programs in `java/src/test/java`. They replay the reference tables of the repository for both number types, check that every function of the header has a method, check the errors, and run 4 threads at once. To run them, use `tools/gate.sh`.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

The following C batch forms are not wrapped: `rm_dynamics_rayleigh_ratio_batch`, `rm_dynamics_rayleigh_ratio_batch_f32`, `rm_dynamics_rayleigh_ratio_batch_ratio`, `rm_dynamics_rayleigh_ratio_batch_i64`, `rm_dynamics_cqc_correlation_batch`, `rm_dynamics_cqc_correlation_batch_f32`, `rm_dynamics_cqc_correlation_batch_ratio`, `rm_dynamics_cqc_correlation_batch_i64`. The forms of this language come with its own task.
