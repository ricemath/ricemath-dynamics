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
<!-- functions-table:end -->

<!-- functions-sections:begin -->
<!-- functions-sections:end -->

## Release notes
No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
