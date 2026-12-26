# Numbers with an uncertainty

Use this page when a number you give to the library comes from a measurement and you know how far it can be wrong. The library then gives each result with a `std_dev`, so you see how much the result can be wrong. If you do not have this data, you do not need this page: the plain calls of the other guides do the work.

The `Measured` type is shared by the ricemath libraries: it is the type of the `ricemath-core` crate, so a measured value of this library goes into another ricemath library with no conversion. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.

## When to use it

- You measured a damping ratio, a frequency or a time, and you know its standard deviation.
- You want to know how large the error of the result is, for example of a resonance peak.
- You want to know which input makes the result least sure.

## Without uncertainty nothing changes

The plain call is the same as before. It has the same name, the same arguments, the same type of result and the same error messages. It is not slower. There is no new argument and nothing more to install. If you never write a measured number, you never see one.

To go from the plain call to the uncertain call, change each input to one measured number (value, `std_dev`), in the order of the plain call.

## What `std_dev` means

`std_dev` is the standard deviation of an input: about two thirds of the repeated measurements are within one `std_dev` of the value. It has the unit of the input. For a temperature it is a difference. A `std_dev` of 0 means the input is exact. If all inputs are exact, the result has `std_dev` 0.

The value of an uncertain result has the same bits as the value of the plain result.

The result `std_dev` is the square root of the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`. `g` are the partial derivatives of the result, `u` the standard deviations of the inputs and `r` the correlation matrix. When you give no matrix, the inputs count as independent. A `std_dev` that is negative, infinite or not a number gives an error that names `std_dev`.

The method is first order. It uses the slope of the function at the value. For a large `std_dev` the real spread of the result can differ from the `std_dev` that you get.

## Example: the resonance peak

The most used function of the library, `free_response`, needs a system object. The peak function is shorter, so this page uses it. `resonance_peak` gives the frequency ratio and the amplification of the peak for a damping ratio `zeta` of 0.05.

Plain call (Rust):

```rust
use ricemath_dynamics::{Error, resonance_peak};

fn main() -> Result<(), Error<f64>> {
    let [ratio, amplification] = resonance_peak(0.05_f64)?;
    println!("ratio = {:.4}, amplification = {:.3}", ratio, amplification);
    Ok(())
}
```

```text
ratio = 0.9975, amplification = 10.013
```

Uncertain call (Rust). The measured number is `zeta` = 0.05 with a `std_dev` of 0.002:

```rust
use ricemath_dynamics::harmonic::resonance_peak_u;
use ricemath_dynamics::uncertain::{Measured, UncertainError};

fn main() -> Result<(), UncertainError<f64>> {
    let zeta = Measured::new(0.05_f64, 0.002)?;
    let peak = resonance_peak_u(zeta)?;
    if let (Ok(ratio), Ok(amp)) = (peak.ratio, peak.amplification) {
        println!("ratio = {:.4} +/- {:.4}", ratio.value, ratio.std_dev);
        println!("amplification = {:.3} +/- {:.3}", amp.value, amp.std_dev);
    }
    Ok(())
}
```

```text
ratio = 0.9975 +/- 0.0002
amplification = 10.013 +/- 0.399
```

The same pair in the other languages (plain call first, then the uncertain call). Each language page has the full rules.

Python:

```python
plain = d.resonance_peak(0.05)
measured = d.resonance_peak(u(0.05, 0.002))  # fields have .nominal and .std_dev
```

R:

```r
plain <- resonance_peak(0.05)
measured <- resonance_peak(u(0.05, 0.002))  # value and std_dev of the input
```

JavaScript. The inputs count as independent:

```js
const plain = m.f64.resonancePeak(0.05);
const measured = m.f64.resonancePeak({ value: 0.05, stdDev: 0.002 });
```

Perl. The inputs count as independent:

```perl
my $plain = resonance_peak(0.05);
my $measured = resonance_peak( { value => 0.05, std_dev => 0.002 } );
```

MATLAB. The inputs count as independent. See the [MATLAB page](../matlab.md).

Go:

```go
plain, err := dynamics.RayleighRatio(0.5, 0.002, 10.0)
```

```go
u, err := dynamics.RayleighRatioU(
	dynamics.Measured[float64]{Value: 0.5, StdDev: 0.01},
	dynamics.Exact(0.002),
	dynamics.Exact(10.0),
)
```

Java:

```java
double[] plain = Dynamics.harmonicResponse(0.05, 0.5);
Uncertain[] measured = Dynamics.harmonicResponse(new Measured(0.05, 0.005), new Measured(0.5, 0.01));
```

C#:

```csharp
double plain = Dynamics.RayleighRatio(0.5, 0.002, 10.0);
Uncertain measured = Dynamics.RayleighRatio(new Measured(0.5, 0.01), Measured.Exact(0.002), Measured.Exact(10.0));
```

Ada, Fortran, Excel and COBOL have the same rules. See the [Ada page](../ada.md), the [Excel page](../excel.md) and the [Go page](../go.md).

## A warning

When an input, plus or minus 2 standard deviations, leaves its range, you get the full result and a warning that names the input. It is not a failure, and it is never silent. A nominal value outside the range is an error, as in the plain call.

Here `zeta` = 0.05 has a `std_dev` of 0.03. Two `std_dev` below the value is below 0, so the warning names `zeta`:

```rust
use ricemath_dynamics::harmonic::resonance_peak_u;
use ricemath_dynamics::uncertain::{Measured, UncertainError};

fn main() -> Result<(), UncertainError<f64>> {
    let peak = resonance_peak_u(Measured::new(0.05_f64, 0.03)?)?;
    match peak.amplification {
        Ok(amp) => println!("{amp}"),
        Err(why) => println!("{why}"),
    }
    Ok(())
}
```

```text
10.012523486435176 +/- 5.992457665565713 (warning: near_limit: zeta)
```

In Python the warning is `NearLimitWarning`. In R it is a `warning()` of the class `ricemath_dynamics_near_limit`. In JavaScript and Perl a `near_limit` entry is in `warnings`. In Go and Java the result shows it in its text and in a field.

Near a corner, a place where the formula of the function changes, the library gives the larger `+/-` of the two sides, with the same warning. Example: `resonance_peak` at `zeta` = 0.7 with a `std_dev` of 0.005.

## An output that is unavailable

At a jump, the value of an output changes by more than its `std_dev` can cover. No `+/-` is right there, so the library does not give one. That output is unavailable and has a reason. The other outputs are normal. In Rust the field is `Err(Unavailable)`, and the text is `unavailable: <reason>`. In Python and R the field is `None` or `NA`. In JavaScript and Perl it is `null` or `undef`, and `unavailable` has the reason. A function with only one output gives an error.

What to do: use a smaller `std_dev`, move the nominal value away from the jump, or use the plain call and your own limits. No function of the current list has a jump; the corners of [uncertainty-scope](../uncertainty-scope.md) give a result with a warning.

## Correlated inputs

When two inputs are not independent, give a correlation matrix. In Rust, the `_propagate` form takes arrays of values and standard deviations and an optional matrix, and it also gives the gradient. Here `zeta` and `r` of `harmonic_response` have a correlation of 0.8:

```rust
use ricemath_dynamics::harmonic::harmonic_response_propagate;
use ricemath_dynamics::uncertain::UncertainError;

fn main() -> Result<(), UncertainError<f64>> {
    let values = [0.05_f64, 0.9];
    let std_dev = [0.005, 0.05];
    let corr = [[1.0, 0.8], [0.8, 1.0]];
    let alone = harmonic_response_propagate(values, std_dev, None)?;
    let linked = harmonic_response_propagate(values, std_dev, Some(&corr))?;
    if let (Ok(a), Ok(b)) = (alone.outputs[0], linked.outputs[0]) {
        println!("independent: {:.4} +/- {:.4}", a.value, a.std_dev);
        println!("correlated: {:.4} +/- {:.4}", b.value, b.std_dev);
    }
    Ok(())
}
```

```text
independent: 4.7565 +/- 1.7939
correlated: 4.7565 +/- 1.7228
```

The value is the same. Only the `std_dev` changes. Do not add two results by hand if they share an input: the `+/-` of the sum is wrong when you ignore the link.

## Which functions

The table of [uncertainty-scope](../uncertainty-scope.md) lists the functions that take measured numbers. [Functions](../pages/functions.md) has one line for each function. Functions that take arrays of samples or a callback take plain numbers only.

## Release notes

- Added this page. The plain calls did not change.

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
