# dynamics, for PHP (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.

The PHP package is `ricemath/dynamics`. Its namespace is `RiceMath\Dynamics`. It calls the C library of this project with the FFI extension of PHP. It needs PHP 8.2 or newer and `ext-ffi`. It has no other package.

## Install

The package is not published. Build it from the source. You need PHP 8.2 or newer with the FFI extension, Composer, Rust and a copy of this repository.

1. Copy the `php/` folder of this repository into your project, for example to `libs/dynamics-php`.
2. Build the C library: `cargo build --release -p ricemath-dynamics-capi`. The file is `target/release/libricemath_dynamics_capi.so` (`.dylib` on macOS, `ricemath_dynamics_capi.dll` on Windows).
3. Add the copy as a Composer path repository in the `composer.json` of your project, then run `composer update`:

```json
{
    "repositories": [{ "type": "path", "url": "libs/dynamics-php" }],
    "require": { "ricemath/dynamics": "@dev" }
}
```

4. Tell the package where the C library is. The package looks in this order:
   1. The file named by the environment variable `RICEMATH_DYNAMICS_LIB`.
   2. The folder `lib/` of the package (put the built file in `libs/dynamics-php/lib/`).
   3. The system library search, with the file name only (for example `libricemath_dynamics_capi.so`).

If no place works, `DynamicsException` has the kind `LibraryUnavailable`. Its text names each place that was tried and why it failed.

### The FFI setting and web servers

PHP allows FFI only when the setting `ffi.enable` allows it. The default value is `preload`. With `preload`, FFI works in the command line and in files that `opcache.preload` loads, but a web request cannot use it. For a web server (PHP-FPM or Apache), set `ffi.enable=1` in the `php.ini` of the server. For a script in the command line, you can write `php -d ffi.enable=1 script.php`.

Preloading is optional. You can list the files of `php/src/` in an `opcache.preload` script with `require_once`. PHP then compiles the classes one time when the server starts. The C library still loads at the first call in each worker process, and each worker needs `ffi.enable=1`.

## Quick start

A tank on a tower has a natural period of 0.5 seconds and 5 percent damping. The program below builds the system, asks for its free vibration after 0.25 seconds, shows what an error looks like, and shows a result with a standard deviation. Put it next to the `vendor/` folder of your project.

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Dynamics\Dynamics;
use RiceMath\Dynamics\DynamicsException;
use RiceMath\Dynamics\Measured;

$tank = Dynamics::sdofFromPeriod(0.5, 0.05);
[$u, $v, $a] = Dynamics::freeResponse($tank, 1.0, 0.0, 0.25);
printf("omega = %.4f\n", $tank->omega);
printf("u = %.4f, v = %.4f, a = %.4f\n", $u, $v, $a);

try {
    Dynamics::sdofFromPeriod(-1.0, 0.05);
} catch (DynamicsException $e) {
    printf("kind = %s, field = %s\n", $e->kind->name, $e->field);
}

$factors = Dynamics::harmonicResponse(0.05, 0.5);
$measured = Dynamics::harmonicResponseUncertain(new Measured(0.05, 0.005), new Measured(0.5, 0.01));
printf("rd = %.4f, with an uncertainty: %.4f +/- %.4f, note = %d\n", $factors[0], $measured[0]->value, $measured[0]->stdDev, $measured[0]->note);
```

This is what it prints:

<!-- expected output of the php example of php/README.md -->
```text
EXPECTED
```

## Number types

Each function has two forms. The `double` form has the plain name, for example `freeResponse`. It takes PHP `float` values and lists of `float` values. The `float` form has the ending `F32`, for example `freeResponseF32`. It rounds each input to a 32-bit number, calls the C library and gives the result back as PHP `float` values. Use one form for the whole calculation. The system is a `Sdof` object with `omega` and `zeta`, for both forms.

A list is a PHP array of numbers. A matrix is one list, one row after the other. Where the C library fills a buffer, the method makes the buffer and gives it back as a list. A history has 3 values for each sample: `u`, `v` and `a`. A function that has no `out` or `work` argument here is the same function with a list as result. Use one unit system for all inputs. Angles are in radians.

Each call uses its own memory and keeps nothing after it returns, so the methods keep no state between calls.

## Errors

When the library rejects an input, the method throws `DynamicsException`. It never gives you a status number. It has:
- `kind`: the error kind, an `ErrorKind`: `InvalidInput`, `Unstable`, `NotPositiveDefinite`, `NotConverged`, `NullPointer`, `Panic`, `UnknownError`, `BadStdDev`, `BadCorrelation` or `Unavailable`. Two more kinds come from PHP: `InvalidArgument` (a list has the wrong length, so the library was not called) and `LibraryUnavailable` (the library could not be loaded).
- `field`: the name of the input that is wrong, for example `period`.
- `position`: the zero-based place of the input in the call, or -1.
- `reason`: a short text.
- `expected`, `found`, `index`, `expectedValue` and `foundValue`: each is `null` when the library did not set it. `argumentCode` is the code of the C argument.

The example above prints `kind = InvalidInput, field = period`, because a period of -1 is not allowed. The program goes on after an error.

Not in PHP: `rm_dynamics_error_kind` and `rm_dynamics_error_kind_name`. The reason: they turn a status code of the C library into an error kind. A status code never goes back to you as a number, and `ErrorKind` is the error kind.

## Numbers with an uncertainty

Plain calls do not change. This section is only for a program that has measured inputs.

For each function with an uncertain form there are these methods: the name with the ending `Uncertain` (for example `harmonicResponseUncertain`) and the name with the ending `Propagate`. Use `F32` before the ending for the `float` form (for example `harmonicResponseF32Uncertain`).

- `...Uncertain` takes one `Measured` object (`value` and `stdDev`) for each input, in the order of the plain method. `Measured::exact(x)` is an input with no uncertainty. The system becomes a `MeasuredSdof` object (`omega` and `zeta`, each a `Measured`). It gives one `Uncertain` object, or a list of them when the function has more than one result.
- `...Propagate` takes a list of values, a list of standard deviations and, if the inputs are not independent, a correlation matrix as a list of rows (`null` for independent inputs). An input such as `cycles` is an `int` after the two lists. It also gives the gradient.

An `Uncertain` object has:
- `value` and `stdDev`: the result and its standard deviation. The value has the same bits as the plain result.
- `note` and `noteText`: how to read the note. The call does not fail when the note is not 0. A `note` of 0 means nothing to report. Other notes are `kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: an input, plus or minus 2 standard deviations, is out of its range or near a corner, and the result is valid. Kind 2 is `unavailable`: `value` and `stdDev` are NaN. `noteText` says it in words.
- `isAvailable()`: false when the note kind is 2.
- `gradient`: the partial derivatives, one for each input (a list; it is empty for the `Uncertain` methods and full for the `Propagate` methods).

A `stdDev` that is negative, infinite or NaN gives the kind `BadStdDev`. A correlation matrix that is not valid gives `BadCorrelation`. The [guide page](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) explains warnings, corners, unavailable outputs and correlated inputs.

## Functions

The table has one line for each function. The `float` and uncertain forms are on the line of the plain function. In PHP, the method makes the `out` and `work` lists of the C library and gives the result back, so these arguments are not in the signature. Each method is a static method of `RiceMath\Dynamics\Dynamics`.

<!-- functions-table:begin -->
| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `newmark` | `newmark`, `newmarkF32` | `sys`: the system; `gamma`, `beta`: the two settings of the method, no unit; `dt`: time step, in time units; `p`: the load per unit mass, in length per time squared; `init`: `[u0, v0]`, the start displacement and speed; `out`: a list of rows to fill | In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. |
| `centralDifference` | `centralDifference`, `centralDifferenceF32` | `sys`: the system; `dt`: time step, in time units; `p`: the load per unit mass, in length per time squared; `init`: `[u0, v0]`, the start displacement and speed; `out`: a list of rows to fill | In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. |
| `piecewiseExact` | `piecewiseExact`, `piecewiseExactF32` | `sys`: the system; `dt`: time step, in time units; `p`: the load per unit mass, one value for each step, in length per time squared; `init`: `[u0, v0]`, the start displacement and speed; `out`: a list of rows to fill | In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. |
| `piecewisePeak` | `piecewisePeak`, `piecewisePeakF32` | `sys`: the system; `dt`: time step, in time units; `p`: the load per unit mass, in length per time squared | The largest absolute displacement at the sample times, in length units. |
| `responseSpectrum` | `responseSpectrum`, `responseSpectrumF32` | `ag`: the ground acceleration record, for example in m/s²; `dt`: time step of the record, in time units; `zeta`: damping ratio, no unit; `periods`: the natural periods to check, in the time unit of `dt`; `out`: a list of rows to fill | In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. |
| `modes` | `modes`, `modesF32` | `k`: the stiffness matrix, `n` by `n`, row by row, force per length; `m`: the mass matrix, `n` by `n`, row by row, in mass units; `n`: the number of masses; `omega2`: a list of `n` places for the squares of the natural frequencies, in (radians per unit time) squared; `phi`: a list of `n` times `n` places for the mode shapes; `work`: a list with at least `modes_work_len(n)` places | The function fills `omega2` (smallest first) and `phi` (mass-normalized). |
| `participation` | `participation`, `participationF32` | `m`: the mass matrix, `n` by `n`, in mass units; `n`: the number of masses; `phi`: one mode shape of `n` finite values; `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground) | `[gamma, m_eff]`: the participation factor and the effective modal mass. |
| `srss` | `srss`, `srssF32` | `r`: the peak value of each mode, all in one unit | The combined value, in the unit of `r`. |
| `cqc` | `cqc`, `cqcF32` | `r`: the peak value of each mode, all in one unit; `omega`: the natural frequency of each mode, in the same order as `r`; `zeta`: one damping ratio for all modes, no unit | The combined value, in the unit of `r`. |
| `sdofNew` | `sdofNew`, `sdofNewF32`, `sdofNewUncertain`, `sdofNewPropagate`, `sdofNewF32Uncertain`, `sdofNewF32Propagate` | `omega`: natural frequency, in radians per unit time; `zeta`: damping ratio, no unit | An `Sdof` system. |
| `sdofFromPeriod` | `sdofFromPeriod`, `sdofFromPeriodF32`, `sdofFromPeriodUncertain`, `sdofFromPeriodPropagate`, `sdofFromPeriodF32Uncertain`, `sdofFromPeriodF32Propagate` | `period`: natural period, in time units; `zeta`: damping ratio, no unit | An `Sdof` system with `omega` equal to 2 pi divided by `period`. |
| `sdofFromMassStiffness` | `sdofFromMassStiffness`, `sdofFromMassStiffnessF32`, `sdofFromMassStiffnessUncertain`, `sdofFromMassStiffnessPropagate`, `sdofFromMassStiffnessF32Uncertain`, `sdofFromMassStiffnessF32Propagate` | `m`: mass, for example in kg; `k`: stiffness, force per length, for example in N/m; `c`: damping coefficient, force per speed, for example in N s/m | An `Sdof` system. |
| `harmonicResponse` | `harmonicResponse`, `harmonicResponseF32`, `harmonicResponseUncertain`, `harmonicResponsePropagate`, `harmonicResponseF32Uncertain`, `harmonicResponseF32Propagate` | `zeta`: damping ratio, no unit; `r`: the frequency of the push divided by the natural frequency, no unit | `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility. |
| `resonancePeak` | `resonancePeak`, `resonancePeakF32`, `resonancePeakUncertain`, `resonancePeakPropagate`, `resonancePeakF32Uncertain`, `resonancePeakF32Propagate` | `zeta`: damping ratio, no unit | `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. |
| `rayleighCoefficients` | `rayleighCoefficients`, `rayleighCoefficientsF32`, `rayleighCoefficientsUncertain`, `rayleighCoefficientsPropagate`, `rayleighCoefficientsF32Uncertain`, `rayleighCoefficientsF32Propagate` | `omega_i`, `omega_j`: two natural frequencies, in radians per unit time; `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit | `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). |
| `rayleighRatio` | `rayleighRatio`, `rayleighRatioF32`, `rayleighRatioUncertain`, `rayleighRatioPropagate`, `rayleighRatioF32Uncertain`, `rayleighRatioF32Propagate` | `a0`: the part of the mass, in 1/time; `a1`: the part of the stiffness, in time; `omega`: the frequency, in radians per unit time | The damping ratio, no unit. |
| `zetaFromDecay` | `zetaFromDecay`, `zetaFromDecayF32`, `zetaFromDecayUncertain`, `zetaFromDecayPropagate`, `zetaFromDecayF32Uncertain`, `zetaFromDecayF32Propagate` | `u_first`: a peak at the start, in any unit; `u_last`: a later peak, in the same unit; `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more | The damping ratio, no unit. |
| `zetaFromHalfPower` | `zetaFromHalfPower`, `zetaFromHalfPowerF32`, `zetaFromHalfPowerUncertain`, `zetaFromHalfPowerPropagate`, `zetaFromHalfPowerF32Uncertain`, `zetaFromHalfPowerF32Propagate` | `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2; `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second) | The damping ratio, no unit. |
| `cqcCorrelation` | `cqcCorrelation`, `cqcCorrelationF32`, `cqcCorrelationUncertain`, `cqcCorrelationPropagate`, `cqcCorrelationF32Uncertain`, `cqcCorrelationF32Propagate` | `beta`: the frequency of one mode divided by the frequency of the other, no unit; `zeta`: the damping ratio of both modes, no unit | The correlation, between 0 and 1. |
| `sdofPeriod` | `sdofPeriod`, `sdofPeriodF32`, `sdofPeriodUncertain`, `sdofPeriodPropagate`, `sdofPeriodF32Uncertain`, `sdofPeriodF32Propagate` | none | The natural period, in the time unit of `omega`. |
| `sdofDampedOmega` | `sdofDampedOmega`, `sdofDampedOmegaF32`, `sdofDampedOmegaUncertain`, `sdofDampedOmegaPropagate`, `sdofDampedOmegaF32Uncertain`, `sdofDampedOmegaF32Propagate` | none | The damped frequency, in radians per unit time. |
| `freeResponse` | `freeResponse`, `freeResponseF32`, `freeResponseUncertain`, `freeResponsePropagate`, `freeResponseF32Uncertain`, `freeResponseF32Propagate` | `sys`: the system; `u0`: start displacement, in length units; `v0`: start speed, in length per time; `t`: time after the start, in time units | `[u, v, a]`: displacement, speed and acceleration at time `t`. |
| `stepResponse` | `stepResponse`, `stepResponseF32`, `stepResponseUncertain`, `stepResponsePropagate`, `stepResponseF32Uncertain`, `stepResponseF32Propagate` | `sys`: the system; `t`: time after the load starts, in time units | `[u, v]`: displacement and speed per unit of static deflection. |
| `rectangularPulseResponse` | `rectangularPulseResponse`, `rectangularPulseResponseF32`, `rectangularPulseResponseUncertain`, `rectangularPulseResponsePropagate`, `rectangularPulseResponseF32Uncertain`, `rectangularPulseResponseF32Propagate` | `sys`: the system; `td`: how long the load acts, in time units; `t`: time after the load starts, in time units | `[u, v]`: displacement and speed per unit of static deflection. |
| `rampStepResponse` | `rampStepResponse`, `rampStepResponseF32`, `rampStepResponseUncertain`, `rampStepResponsePropagate`, `rampStepResponseF32Uncertain`, `rampStepResponseF32Propagate` | `sys`: the system; `tr`: the rise time, in time units; `t`: time after the load starts, in time units | `[u, v]`: displacement and speed per unit of static deflection. |
| `rayleighDampingMatrix` | `rayleighDampingMatrix`, `rayleighDampingMatrixF32` | none | n by n matrix `C`. |
| `modalDampingMatrix` | `modalDampingMatrix`, `modalDampingMatrixF32` | none | n by n matrix `C`. |
| `modalDampingRatios` | `modalDampingRatios`, `modalDampingRatiosF32` | none | vector of n damping ratios, no unit. |
| `newmarkBilinear` | `newmarkBilinear`, `newmarkBilinearF32` | none | matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement). |
| `newmarkMdof` | `newmarkMdof`, `newmarkMdofF32` | none | list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom. |
| `energyHistory` | `energyHistory`, `energyHistoryF32` | none | matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`. |
| `inputEnergySpectrum` | `inputEnergySpectrum`, `inputEnergySpectrumF32` | none | matrix with one row for each period and the columns `max_input`, `equivalent_velocity`. |
| `modalTimeHistory` | `modalTimeHistory`, `modalTimeHistoryF32` | none | vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared. |
| `modalForceFrf` | `modalForceFrf`, `modalForceFrfF32` | none | complex vector of n values (displacement per unit of force). |
| `modalGroundFrf` | `modalGroundFrf`, `modalGroundFrfF32` | none | complex vector of n values (relative displacement per unit of ground acceleration). |
| `responseSpectrumTotal` | `responseSpectrumTotal`, `responseSpectrumTotalF32` | none | matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`). |
| `ductilityDemand` | `ductilityDemand`, `ductilityDemandF32` | none | one number, the ductility (no unit). |
| `yieldStrengthForDuctility` | `yieldStrengthForDuctility`, `yieldStrengthForDuctilityF32` | none | one number, the yield force, in the unit of the load. |
| `constantDuctilitySpectrum` | `constantDuctilitySpectrum`, `constantDuctilitySpectrumF32` | none | matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`. |
| `halfSinePulseResponse` | `halfSinePulseResponse`, `halfSinePulseResponseF32`, `halfSinePulseResponseUncertain`, `halfSinePulseResponsePropagate`, `halfSinePulseResponseF32Uncertain`, `halfSinePulseResponseF32Propagate` | none | named vector `c(u, v)`: displacement and speed per unit of static deflection. |
| `triangularPulseResponse` | `triangularPulseResponse`, `triangularPulseResponseF32`, `triangularPulseResponseUncertain`, `triangularPulseResponsePropagate`, `triangularPulseResponseF32Uncertain`, `triangularPulseResponseF32Propagate` | none | named vector `c(u, v)`: displacement and speed per unit of static deflection. |
| `modesWorkLen` | `modesWorkLen` | `n`: the number of masses (the order of the matrices) | The needed length of the work list: 3 times `n` times `n`. |
| `newmarkMdofWorkLen` | `newmarkMdofWorkLen` | none | Returns `triangular_pulse_response` `[u,v]`. |
| `version` | `version` | none | Returns `triangular_pulse_response` `[u,v]`. |
| `noteText` | `noteText` | none | See the C header. |
<!-- functions-table:end -->

<!-- functions-sections:begin -->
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

**In PHP:**

- `Dynamics::newmark(Sdof $sys, float $gamma, float $beta, float $dt, array $p, array $init): array`
- `Dynamics::newmarkF32(Sdof $sys, float $gamma, float $beta, float $dt, array $p, array $init): array`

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

**In PHP:**

- `Dynamics::centralDifference(Sdof $sys, float $dt, array $p, array $init): array`
- `Dynamics::centralDifferenceF32(Sdof $sys, float $dt, array $p, array $init): array`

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

**In PHP:**

- `Dynamics::piecewiseExact(Sdof $sys, float $dt, array $p, array $init): array`
- `Dynamics::piecewiseExactF32(Sdof $sys, float $dt, array $p, array $init): array`

### piecewisePeak

**In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.

**Inputs:**
- `sys`: the system.
- `dt`: time step, in time units. It must be finite and greater than 0.
- `p`: the load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

**Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more.

**It fails when:** `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite.

**In PHP:**

- `Dynamics::piecewisePeak(Sdof $sys, float $dt, array $p): float`
- `Dynamics::piecewisePeakF32(Sdof $sys, float $dt, array $p): float`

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

**In PHP:**

- `Dynamics::responseSpectrum(array $ag, float $dt, float $zeta, array $periods): array`
- `Dynamics::responseSpectrumF32(array $ag, float $dt, float $zeta, array $periods): array`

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

**In PHP:**

- `Dynamics::modes(array $k, array $m, int $n): Modes`
- `Dynamics::modesF32(array $k, array $m, int $n): Modes`

### participation

**In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.

**Inputs:**
- `m`: the mass matrix, `n` by `n`, in mass units. All entries must be finite.
- `n`: the number of masses. It must be 1 or more.
- `phi`: one mode shape of `n` finite values.
- `iota`: the influence vector of `n` finite values (1 for each mass that moves with the ground).

**Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass.

**It fails when:** `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0.

**In PHP:**

- `Dynamics::participation(array $m, int $n, array $phi, array $iota): array`
- `Dynamics::participationF32(array $m, int $n, array $phi, array $iota): array`

### srss

**In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite.

**In PHP:**

- `Dynamics::srss(array $r): float`
- `Dynamics::srssF32(array $r): float`

### cqc

**In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.

**Inputs:**
- `r`: the peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega`: the natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta`: one damping ratio for all modes, no unit. It must be finite and greater than 0.

**Result:** The combined value, in the unit of `r`. It is 0 or more.

**It fails when:** `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0.

**In PHP:**

- `Dynamics::cqc(array $r, array $omega, float $zeta): float`
- `Dynamics::cqcF32(array $r, array $omega, float $zeta): float`

### sdofNew

**In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.

**Inputs:**
- `omega`: natural frequency, in radians per unit time. It must be finite, normal and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system.

**It fails when:** `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`).

**In PHP:**

- `Dynamics::sdofNew(float $omega, float $zeta): Sdof`
- `Dynamics::sdofNewF32(float $omega, float $zeta): Sdof`
- `Dynamics::sdofNewUncertain(Measured $omega, Measured $zeta): array`
- `Dynamics::sdofNewPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::sdofNewF32Uncertain(Measured $omega, Measured $zeta): array`
- `Dynamics::sdofNewF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### sdofFromPeriod

**In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.

**Inputs:**
- `period`: natural period, in time units. It must be finite and greater than 0.
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.

**Result:** An `Sdof` system with `omega` equal to 2 pi divided by `period`.

**It fails when:** `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`).

**In PHP:**

- `Dynamics::sdofFromPeriod(float $period, float $zeta): Sdof`
- `Dynamics::sdofFromPeriodF32(float $period, float $zeta): Sdof`
- `Dynamics::sdofFromPeriodUncertain(Measured $period, Measured $zeta): array`
- `Dynamics::sdofFromPeriodPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::sdofFromPeriodF32Uncertain(Measured $period, Measured $zeta): array`
- `Dynamics::sdofFromPeriodF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### sdofFromMassStiffness

**In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.

**Inputs:**
- `m`: mass, for example in kg. It must be finite and greater than 0.
- `k`: stiffness, force per length, for example in N/m. It must be finite and greater than 0.
- `c`: damping coefficient, force per speed, for example in N s/m. It must be finite and 0 or more.
- All three must use one unit system.

**Result:** An `Sdof` system.

**It fails when:** `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite.

**In PHP:**

- `Dynamics::sdofFromMassStiffness(float $m, float $k, float $c): Sdof`
- `Dynamics::sdofFromMassStiffnessF32(float $m, float $k, float $c): Sdof`
- `Dynamics::sdofFromMassStiffnessUncertain(Measured $m, Measured $k, Measured $c): array`
- `Dynamics::sdofFromMassStiffnessPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::sdofFromMassStiffnessF32Uncertain(Measured $m, Measured $k, Measured $c): array`
- `Dynamics::sdofFromMassStiffnessF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### harmonicResponse

**In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and 0 or more.
- `r`: the frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

**Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility.

**It fails when:** `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type.

**In PHP:**

- `Dynamics::harmonicResponse(float $zeta, float $r): array`
- `Dynamics::harmonicResponseF32(float $zeta, float $r): array`
- `Dynamics::harmonicResponseUncertain(Measured $zeta, Measured $r): array`
- `Dynamics::harmonicResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::harmonicResponseF32Uncertain(Measured $zeta, Measured $r): array`
- `Dynamics::harmonicResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### resonancePeak

**In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.

**Inputs:**
- `zeta`: damping ratio, no unit. It must be finite and greater than 0.

**Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1.

**It fails when:** `zeta` is not finite or not greater than 0.

**In PHP:**

- `Dynamics::resonancePeak(float $zeta): array`
- `Dynamics::resonancePeakF32(float $zeta): array`
- `Dynamics::resonancePeakUncertain(Measured $zeta): array`
- `Dynamics::resonancePeakPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::resonancePeakF32Uncertain(Measured $zeta): array`
- `Dynamics::resonancePeakF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### rayleighCoefficients

**In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.

**Inputs:**
- `omega_i`, `omega_j`: two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i`, `zeta_j`: the wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

**Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative.

**It fails when:** a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0.

**In PHP:**

- `Dynamics::rayleighCoefficients(float $omegaI, float $omegaJ, float $zetaI, float $zetaJ): array`
- `Dynamics::rayleighCoefficientsF32(float $omegaI, float $omegaJ, float $zetaI, float $zetaJ): array`
- `Dynamics::rayleighCoefficientsUncertain(Measured $omegaI, Measured $omegaJ, Measured $zetaI, Measured $zetaJ): array`
- `Dynamics::rayleighCoefficientsPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::rayleighCoefficientsF32Uncertain(Measured $omegaI, Measured $omegaJ, Measured $zetaI, Measured $zetaJ): array`
- `Dynamics::rayleighCoefficientsF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### rayleighRatio

**In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.

**Inputs:**
- `a0`: the part of the mass, in 1/time. It must be finite.
- `a1`: the part of the stiffness, in time. It must be finite.
- `omega`: the frequency, in radians per unit time. It must be finite and greater than 0.

**Result:** The damping ratio, no unit.

**It fails when:** `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0.

**In PHP:**

- `Dynamics::rayleighRatio(float $a0, float $a1, float $omega): float`
- `Dynamics::rayleighRatioF32(float $a0, float $a1, float $omega): float`
- `Dynamics::rayleighRatioUncertain(Measured $a0, Measured $a1, Measured $omega): Uncertain`
- `Dynamics::rayleighRatioPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::rayleighRatioF32Uncertain(Measured $a0, Measured $a1, Measured $omega): Uncertain`
- `Dynamics::rayleighRatioF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### zetaFromDecay

**In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.

**Inputs:**
- `u_first`: a peak at the start, in any unit. It must be finite and greater than 0.
- `u_last`: a later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles`: the number of full cycles between the two peaks, as a whole number of 1 or more.

**Result:** The damping ratio, no unit.

**It fails when:** a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0.

**In PHP:**

- `Dynamics::zetaFromDecay(float $uFirst, float $uLast, int $cycles): float`
- `Dynamics::zetaFromDecayF32(float $uFirst, float $uLast, int $cycles): float`
- `Dynamics::zetaFromDecayUncertain(Measured $uFirst, Measured $uLast, int $cycles): Uncertain`
- `Dynamics::zetaFromDecayPropagate(array $value, array $stdDev, int $cycles, ?array $corr = null): array`
- `Dynamics::zetaFromDecayF32Uncertain(Measured $uFirst, Measured $uLast, int $cycles): Uncertain`
- `Dynamics::zetaFromDecayF32Propagate(array $value, array $stdDev, int $cycles, ?array $corr = null): array`

### zetaFromHalfPower

**In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.

**Inputs:**
- `f1`: the lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2`: the upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

**Result:** The damping ratio, no unit.

**It fails when:** a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`.

**In PHP:**

- `Dynamics::zetaFromHalfPower(float $f1, float $f2): float`
- `Dynamics::zetaFromHalfPowerF32(float $f1, float $f2): float`
- `Dynamics::zetaFromHalfPowerUncertain(Measured $f1, Measured $f2): Uncertain`
- `Dynamics::zetaFromHalfPowerPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::zetaFromHalfPowerF32Uncertain(Measured $f1, Measured $f2): Uncertain`
- `Dynamics::zetaFromHalfPowerF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### cqcCorrelation

**In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.

**Inputs:**
- `beta`: the frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta`: the damping ratio of both modes, no unit. It must be finite and greater than 0.

**Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1.

**It fails when:** `beta` or `zeta` is not finite or not greater than 0.

**In PHP:**

- `Dynamics::cqcCorrelation(float $beta, float $zeta): float`
- `Dynamics::cqcCorrelationF32(float $beta, float $zeta): float`
- `Dynamics::cqcCorrelationUncertain(Measured $beta, Measured $zeta): Uncertain`
- `Dynamics::cqcCorrelationPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::cqcCorrelationF32Uncertain(Measured $beta, Measured $zeta): Uncertain`
- `Dynamics::cqcCorrelationF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### sdofPeriod

**In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.

**Inputs:**
the system only.

**Result:** The natural period, in the time unit of `omega`. It is greater than 0.

**It fails when:** it never fails.

**In PHP:**

- `Dynamics::sdofPeriod(Sdof $sys): float`
- `Dynamics::sdofPeriodF32(Sdof $sys): float`
- `Dynamics::sdofPeriodUncertain(MeasuredSdof $sys): Uncertain`
- `Dynamics::sdofPeriodPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::sdofPeriodF32Uncertain(MeasuredSdof $sys): Uncertain`
- `Dynamics::sdofPeriodF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### sdofDampedOmega

**In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.

**Inputs:**
the system only.

**Result:** The damped frequency, in radians per unit time. It is between 0 and `omega`.

**It fails when:** it never fails.

**In PHP:**

- `Dynamics::sdofDampedOmega(Sdof $sys): float`
- `Dynamics::sdofDampedOmegaF32(Sdof $sys): float`
- `Dynamics::sdofDampedOmegaUncertain(MeasuredSdof $sys): Uncertain`
- `Dynamics::sdofDampedOmegaPropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::sdofDampedOmegaF32Uncertain(MeasuredSdof $sys): Uncertain`
- `Dynamics::sdofDampedOmegaF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### freeResponse

**In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.

**Inputs:**
- `sys`: the system.
- `u0`: start displacement, in length units. It must be finite.
- `v0`: start speed, in length per time. It must be finite.
- `t`: time after the start, in time units. It must be finite and 0 or more.

**Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`.

**It fails when:** `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type.

**In PHP:**

- `Dynamics::freeResponse(Sdof $sys, float $u0, float $v0, float $t): array`
- `Dynamics::freeResponseF32(Sdof $sys, float $u0, float $v0, float $t): array`
- `Dynamics::freeResponseUncertain(MeasuredSdof $sys, Measured $u0, Measured $v0, Measured $t): array`
- `Dynamics::freeResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::freeResponseF32Uncertain(MeasuredSdof $sys, Measured $u0, Measured $v0, Measured $t): array`
- `Dynamics::freeResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### stepResponse

**In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.

**Inputs:**
- `sys`: the system.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values.

**It fails when:** `t` is not finite or is less than 0, or the answer is too large for the number type.

**In PHP:**

- `Dynamics::stepResponse(Sdof $sys, float $t): array`
- `Dynamics::stepResponseF32(Sdof $sys, float $t): array`
- `Dynamics::stepResponseUncertain(MeasuredSdof $sys, Measured $t): array`
- `Dynamics::stepResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::stepResponseF32Uncertain(MeasuredSdof $sys, Measured $t): array`
- `Dynamics::stepResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### rectangularPulseResponse

**In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.

**Inputs:**
- `sys`: the system.
- `td`: how long the load acts, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

**In PHP:**

- `Dynamics::rectangularPulseResponse(Sdof $sys, float $td, float $t): array`
- `Dynamics::rectangularPulseResponseF32(Sdof $sys, float $td, float $t): array`
- `Dynamics::rectangularPulseResponseUncertain(MeasuredSdof $sys, Measured $td, Measured $t): array`
- `Dynamics::rectangularPulseResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::rectangularPulseResponseF32Uncertain(MeasuredSdof $sys, Measured $td, Measured $t): array`
- `Dynamics::rectangularPulseResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### rampStepResponse

**In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.

**Inputs:**
- `sys`: the system.
- `tr`: the rise time, in time units. It must be finite and greater than 0.
- `t`: time after the load starts, in time units. It must be finite and 0 or more.

**Result:** `[u, v]`: displacement and speed per unit of static deflection.

**It fails when:** `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type.

**In PHP:**

- `Dynamics::rampStepResponse(Sdof $sys, float $tr, float $t): array`
- `Dynamics::rampStepResponseF32(Sdof $sys, float $tr, float $t): array`
- `Dynamics::rampStepResponseUncertain(MeasuredSdof $sys, Measured $tr, Measured $t): array`
- `Dynamics::rampStepResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::rampStepResponseF32Uncertain(MeasuredSdof $sys, Measured $tr, Measured $t): array`
- `Dynamics::rampStepResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### rayleighDampingMatrix

**In plain words:** Damping matrix `C = a0 M + a1 K` of a many-mass system.

**Inputs:**
`a0` (1/time) and `a1` (time): finite coefficients, for example from `rayleigh_coefficients`; `m` and `k`: n by n mass and stiffness matrices; `n`: size, default `nrow(m)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, or a matrix does not have n by n values.

**In PHP:**

- `Dynamics::rayleighDampingMatrix(float $a0, float $a1, array $m, array $k, int $n): array`
- `Dynamics::rayleighDampingMatrixF32(float $a0, float $a1, array $m, array $k, int $n): array`

### modalDampingMatrix

**In plain words:** Damping matrix of a many-mass system from a damping ratio for each mode: `C = M Phi diag(2 zeta omega) Phi' M`.

**Inputs:**
`m`: n by n mass matrix; `phi`: n by n mode shapes (from `modes`, same order); `omega2`: squared natural frequencies, n values, each greater than 0; `zeta`: damping ratio of each mode, n values, no unit, finite and 0 or more; `n`: size, default `length(omega2)`.

**Result:** n by n matrix `C`.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, `zeta` is negative, or a length does not match.

**In PHP:**

- `Dynamics::modalDampingMatrix(array $m, array $phi, array $omega2, array $zeta, int $n): array`
- `Dynamics::modalDampingMatrixF32(array $m, array $phi, array $omega2, array $zeta, int $n): array`

### modalDampingRatios

**In plain words:** The damping ratio of each mode of a damping matrix (the diagonal of `Phi' C Phi` in modal terms).

**Inputs:**
`c`: n by n damping matrix; `phi`: n by n mode shapes; `omega2`: squared natural frequencies, n values; `n`: size, default `length(omega2)`.

**Result:** vector of n damping ratios, no unit.

**It fails when:** `n` is 0, a value is not finite, `omega2` is not greater than 0, or a length does not match.

**In PHP:**

- `Dynamics::modalDampingRatios(array $c, array $phi, array $omega2, int $n): array`
- `Dynamics::modalDampingRatiosF32(array $c, array $phi, array $omega2, int $n): array`

### newmarkBilinear

**In plain words:** Newmark method for a system with a bilinear (elastic, then yielding) spring.

**Inputs:**
`sys`; `yield_force`: force at yield, in the unit of the load, greater than 0; `hardening`: slope after yield as a share of the elastic slope, in [0, 1]; `dt`: step, greater than 0; `p`: load for each sample.

**Result:** matrix with one row for each sample and the columns `u`, `v`, `a`, `plastic` (plastic displacement).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], or `dt` is 0 or less.

**In PHP:**

- `Dynamics::newmarkBilinear(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $p): array`
- `Dynamics::newmarkBilinearF32(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $p): array`

### newmarkMdof

**In plain words:** Newmark method (average acceleration) for a many-mass system `M a + C v + K u = p`.

**Inputs:**
`m`, `c`, `k`: n by n matrices; `dt`: step, greater than 0; `p`: load, sample by sample (n values for each sample); `u0`, `v0`: start state, n values each; `n`: default `length(u0)`.

**Result:** list `u`, `v`, `a`: matrices with one row for each sample and one column for each degree of freedom.

**It fails when:** `n` is 0, `dt` is 0 or less, a value is not finite, `m` is not positive definite, or a length does not match.

**In PHP:**

- `Dynamics::newmarkMdof(array $m, array $c, array $k, int $n, float $dt, array $p, array $u0, array $v0): array`
- `Dynamics::newmarkMdofF32(array $m, array $c, array $k, int $n, float $dt, array $p, array $u0, array $v0): array`

### energyHistory

**In plain words:** The energies of a system under a ground acceleration record, at each sample.

**Inputs:**
`sys`; `dt`: step, greater than 0; `ag`: ground acceleration, not empty.

**Result:** matrix with one row for each sample and the columns `kinetic`, `damping`, `strain`, `input`.

**It fails when:** `dt` is 0 or less, `ag` is empty or a value is not finite.

**In PHP:**

- `Dynamics::energyHistory(Sdof $sys, float $dt, array $ag): array`
- `Dynamics::energyHistoryF32(Sdof $sys, float $dt, array $ag): array`

### inputEnergySpectrum

**In plain words:** Largest input energy and its equivalent velocity for a list of periods.

**Inputs:**
`ag`; `dt`; `zeta`: damping ratio, no unit, finite and 0 or more; `periods`: in time units, each greater than 0.

**Result:** matrix with one row for each period and the columns `max_input`, `equivalent_velocity`.

**It fails when:** `ag` is empty, a value is not finite, `dt` is 0 or less, `zeta` is negative, or a period is 0 or less.

**In PHP:**

- `Dynamics::inputEnergySpectrum(array $ag, float $dt, float $zeta, array $periods): array`
- `Dynamics::inputEnergySpectrumF32(array $ag, float $dt, float $zeta, array $periods): array`

### modalTimeHistory

**In plain words:** Displacement of one degree of freedom of a many-mass system under a ground acceleration record, by the sum of the modes.

**Inputs:**
`omega2`, `phi`, `gamma`: as above (n values, n by n, n values); `zeta`: one damping ratio, no unit; `ag`: ground acceleration at equal steps, not empty; `dt`: step, in time units, greater than 0; `dof`: the degree of freedom, counted from 0, less than n.

**Result:** vector with one displacement for each sample of `ag`, in the unit of `ag` times time squared.

**It fails when:** a value or `ag` is not finite, `dt` is 0 or less, `omega2` is not greater than 0, `dof` is n or more, or a length does not match.

**In PHP:**

- `Dynamics::modalTimeHistory(array $omega2, array $phi, int $n, array $gamma, float $zeta, array $ag, float $dt, int $dof): array`
- `Dynamics::modalTimeHistoryF32(array $omega2, array $phi, int $n, array $gamma, float $zeta, array $ag, float $dt, int $dof): array`

### modalForceFrf

**In plain words:** Frequency response of each mode to a force pattern that goes up and down at the frequency `w`.

**Inputs:**
`omega2`: squared natural frequencies, n values; `phi`: n by n mode shapes; `zeta`: one damping ratio for all modes, no unit, finite and 0 or more; `force`: force pattern, n values; `w`: frequency of the push, in rad per time unit, finite and 0 or more; `n`: default `length(omega2)`.

**Result:** complex vector of n values (displacement per unit of force).

**It fails when:** a value is not finite, `omega2` is not greater than 0, `zeta` or `w` is negative, a length does not match, or the response has no end (`zeta` is 0 and `w` is a natural frequency).

**In PHP:**

- `Dynamics::modalForceFrf(array $omega2, array $phi, int $n, float $zeta, array $force, float $w): array`
- `Dynamics::modalForceFrfF32(array $omega2, array $phi, int $n, float $zeta, array $force, float $w): array`

### modalGroundFrf

**In plain words:** Frequency response of each mode to a ground acceleration at the frequency `w`.

**Inputs:**
`omega2`, `phi`, `zeta`, `w`, `n` as in `modal_force_frf`; `gamma`: participation factor of each mode, n values.

**Result:** complex vector of n values (relative displacement per unit of ground acceleration).

**It fails when:** the same cases as `modal_force_frf`, or a length of `gamma` that does not match.

**In PHP:**

- `Dynamics::modalGroundFrf(array $omega2, array $phi, int $n, array $gamma, float $zeta, float $w): array`
- `Dynamics::modalGroundFrfF32(array $omega2, array $phi, int $n, array $gamma, float $zeta, float $w): array`

### responseSpectrumTotal

**In plain words:** Largest relative velocity and largest total acceleration for a list of periods.

**Inputs:**
`ag`; `dt`; `zeta`; `periods`: as for `input_energy_spectrum`.

**Result:** matrix with one row for each period and the columns `sv` (relative velocity) and `sa_total` (total acceleration, in the unit of `ag`).

**It fails when:** the same cases as `input_energy_spectrum`.

**In PHP:**

- `Dynamics::responseSpectrumTotal(array $ag, float $dt, float $zeta, array $periods): array`
- `Dynamics::responseSpectrumTotalF32(array $ag, float $dt, float $zeta, array $periods): array`

### ductilityDemand

**In plain words:** The largest displacement over the yield displacement for a system with a bilinear spring.

**Inputs:**
`sys`; `yield_force`: greater than 0; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the ductility (no unit).

**It fails when:** a value is not finite, `yield_force` is 0 or less, `hardening` is outside [0, 1], `dt` is 0 or less, or `ag` is empty.

**In PHP:**

- `Dynamics::ductilityDemand(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $ag): float`
- `Dynamics::ductilityDemandF32(Sdof $sys, float $yieldForce, float $hardening, float $dt, array $ag): float`

### yieldStrengthForDuctility

**In plain words:** The yield force at which a system reaches a given ductility.

**Inputs:**
`sys`; `mu`: wanted ductility, 1 or more; `hardening`: in [0, 1]; `dt`; `ag`.

**Result:** one number, the yield force, in the unit of the load.

**It fails when:** a value is not finite, `mu` is less than 1, `hardening` is outside [0, 1], or the search does not converge (`not_converged`).

**In PHP:**

- `Dynamics::yieldStrengthForDuctility(Sdof $sys, float $mu, float $hardening, float $dt, array $ag): float`
- `Dynamics::yieldStrengthForDuctilityF32(Sdof $sys, float $mu, float $hardening, float $dt, array $ag): float`

### constantDuctilitySpectrum

**In plain words:** The yield force and the displacement that give one ductility, for a list of periods.

**Inputs:**
`ag`; `dt`; `zeta`; `mu`: wanted ductility; `hardening`; `periods`: each greater than 0.

**Result:** matrix with one row for each period and the columns `yield_force`, `sd`, `ductility`.

**It fails when:** the cases of `yield_strength_for_ductility`, or a period that is 0 or less.

**In PHP:**

- `Dynamics::constantDuctilitySpectrum(array $ag, float $dt, float $zeta, float $mu, float $hardening, array $periods): array`
- `Dynamics::constantDuctilitySpectrumF32(array $ag, float $dt, float $zeta, float $mu, float $hardening, array $periods): array`

### halfSinePulseResponse

**In plain words:** Response of a system to a load shaped like half a sine wave, then no load.

**Inputs:**
`sys`; `td`: duration of the half sine, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

**In PHP:**

- `Dynamics::halfSinePulseResponse(Sdof $sys, float $td, float $t): array`
- `Dynamics::halfSinePulseResponseF32(Sdof $sys, float $td, float $t): array`
- `Dynamics::halfSinePulseResponseUncertain(MeasuredSdof $sys, Measured $td, Measured $t): array`
- `Dynamics::halfSinePulseResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::halfSinePulseResponseF32Uncertain(MeasuredSdof $sys, Measured $td, Measured $t): array`
- `Dynamics::halfSinePulseResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### triangularPulseResponse

**In plain words:** Response of a system to a load shaped like a triangle (up to the middle of `td`, then down), then no load.

**Inputs:**
`sys`; `td`: duration, in time units, finite and greater than 0; `t`: time after the load starts, in time units, finite and 0 or more.

**Result:** named vector `c(u, v)`: displacement and speed per unit of static deflection.

**It fails when:** `td` or `t` is not finite, `td` is 0 or less, or `t` is less than 0.

**In PHP:**

- `Dynamics::triangularPulseResponse(Sdof $sys, float $td, float $t): array`
- `Dynamics::triangularPulseResponseF32(Sdof $sys, float $td, float $t): array`
- `Dynamics::triangularPulseResponseUncertain(MeasuredSdof $sys, Measured $td, Measured $t): array`
- `Dynamics::triangularPulseResponsePropagate(array $value, array $stdDev, ?array $corr = null): array`
- `Dynamics::triangularPulseResponseF32Uncertain(MeasuredSdof $sys, Measured $td, Measured $t): array`
- `Dynamics::triangularPulseResponseF32Propagate(array $value, array $stdDev, ?array $corr = null): array`

### modesWorkLen

**In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.

**Inputs:**
- `n`: the number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

**Result:** The needed length of the work list: 3 times `n` times `n`.

**It fails when:** it never fails. For a very large `n` the answer is not valid, and `modes` rejects it.

**In PHP:**

- `Dynamics::modesWorkLen(int $n): int`

### newmarkMdofWorkLen

**In plain words:** Returns `triangular_pulse_response` `[u,v]`.

**In PHP:**

- `Dynamics::newmarkMdofWorkLen(int $n): int`

### version

**In plain words:** Gives the version text of the C library.

**In PHP:**

- `Dynamics::version(): string`

### noteText

**In plain words:** Gives the text for the note number of an uncertain result.

**In PHP:**

- `Dynamics::noteText(int $note): string`
<!-- functions-sections:end -->

## Release notes
No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
