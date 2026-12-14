# dynamics, for Go (ricemath-dynamics)

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#csharp) | [Excel (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#excel) | [PHP (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#vb)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.
Example: a tank on a tower has a natural period of 0.5 seconds and 5 percent damping. You give it a record of an earthquake. The library gives you the largest sideways movement of the tank.
The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.

## Install

The Go package is in this repository. It is not in a package registry, and `go get` does not work yet. Build it from a checkout.

- Go 1.24 or newer. The package uses the standard library only.
- Linux, macOS and Windows. It also builds for ARM64, WebAssembly and big-endian s390x.
- Module path: `github.com/ricemath/ricemath-dynamics-rust/go`. Package name: `dynamics`.

Get a checkout of the repository. In the `go.mod` of your program, point to its `go/` folder with a `replace` line. Change the relative path to fit your folders.

```go.mod
module example.com/vibration

go 1.24

require github.com/ricemath/ricemath-dynamics-rust/go v0.0.0

replace github.com/ricemath/ricemath-dynamics-rust/go => ../ricemath-dynamics-rust/go
```

Import it with:

```go
import dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
```

## Quick start

Program 1 gets a result. A system has a natural frequency of 2 radians per second and 5 percent damping. It is pulled 1 metre and let go.

```go
package main

import (
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func main() {
	sys, err := dynamics.NewSdof(2.0, 0.05)
	if err != nil {
		panic(err)
	}
	state, err := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u=%.6f v=%.6f a=%.6f\n", state[0], state[1], state[2])
}
```

Prints:

```text
u=0.980199 v=-0.393392 a=-3.842117
```

Program 2 shows an error. The time is negative, so the call fails.

```go
package main

import (
	"errors"
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func main() {
	sys, err := dynamics.NewSdof(2.0, 0.05)
	if err != nil {
		panic(err)
	}
	_, err = dynamics.FreeResponse(sys, 1.0, 0.0, -1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, dynamics.ErrInvalidInput))
	var detail *dynamics.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("%s: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\n", err)
}
```

Prints:

```text
invalid input: true
t: must be finite and not negative
invalid input t: must be finite and not negative
```

## Functions

In the examples, `sys, _ :=` skips the error check of the system to keep the example short. Check the error in your own program, as the quick start does.

| Function | What it does |
|---|---|
| [`NewSdof`](#newsdof) | Makes a one-mass system when you know how fast it shakes by itself and how much damping it has |
| [`(*Sdof[T]).SdofFromPeriod`](#sdoftsdoffromperiod) | Makes a one-mass system when you know the time of one full shake |
| [`SdofFromMassStiffness`](#sdoffrommassstiffness) | Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper |
| [`(*Sdof[T]).Period`](#sdoftperiod) | Tells you the time of one full shake of the system with no damping |
| [`(*Sdof[T]).DampedOmega`](#sdoftdampedomega) | Tells you how fast the system really shakes when it has damping |
| [`FreeResponse`](#freeresponse) | Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go |
| [`StepResponse`](#stepresponse) | Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring |
| [`RectangularPulseResponse`](#rectangularpulseresponse) | Tells you how a system moves when a constant load acts for a short time and then stops |
| [`RampStepResponse`](#rampstepresponse) | Tells you how a system moves when a load grows in a straight line for a time and then stays |
| [`HarmonicResponse`](#harmonicresponse) | Tells you how strongly a system shakes when a push goes up and down at a steady rate |
| [`ResonancePeak`](#resonancepeak) | Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is |
| [`PiecewiseExact`](#piecewiseexact) | Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers |
| [`PiecewisePeak`](#piecewisepeak) | Tells you the largest movement of a system that starts at rest, under a load that you give as a list |
| [`Newmark`](#newmark) | Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself |
| [`CentralDifference`](#centraldifference) | Tells you the movement of a system at every time step, with a fast step-by-step method |
| [`ResponseSpectrum`](#responsespectrum) | Tells you how large a movement a ground record causes in systems of many different periods |
| [`RayleighCoefficients`](#rayleighcoefficients) | Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want |
| [`RayleighRatio`](#rayleighratio) | Tells you the damping ratio that Rayleigh damping gives at one frequency |
| [`ZetaFromDecay`](#zetafromdecay) | Tells you the damping ratio of a system from a measurement of its free shake |
| [`ZetaFromHalfPower`](#zetafromhalfpower) | Tells you the damping ratio of a system from a measured resonance curve |
| [`ModesWorkLen`](#modesworklen) | Tells you how much work memory `modes` needs |
| [`Modes`](#modes) | Tells you the natural frequencies and the shake patterns of a system with many masses |
| [`Participation`](#participation) | Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves |
| [`Srss`](#srss) | Adds the largest values of several modes into one value, when the mode frequencies are far from each other |
| [`CqcCorrelation`](#cqccorrelation) | Tells you how strongly two modes work together |
| [`Cqc`](#cqc) | Adds the largest values of several modes into one value, also when some mode frequencies are close |

Other Go functions are in the table at the end of this part.

First, make a system. These functions make it and ask it questions.

### `NewSdof`

- **In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.
- **Call:** `func NewSdof[T Float](omega, zeta T) (*Sdof[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `omega` | `T` | radians per unit time | natural frequency | It must be finite, normal and greater than 0. |
| `zeta` | `T` | none | damping ratio | It must be finite and 0 or more. |

- **Result:** An `Sdof` system. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`). Correct the named input.
- **Example:**

```go
sys, err := dynamics.NewSdof(6.283185307179586, 0.05)
if err != nil {
	panic(err)
}
fmt.Printf("omega=%.6f zeta=%.6f\n", sys.Omega, sys.Zeta)
```

Prints:

```text
omega=6.283185 zeta=0.050000
```

- **Method:** It checks the two numbers and keeps them.

### `(*Sdof[T]).SdofFromPeriod`

- **In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.
- **Call:** `func SdofFromPeriod[T Float](period, zeta T) (*Sdof[T], error)`  (a method of the system that `NewSdof` returns)
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `period` | `T` | time units | natural period | It must be finite and greater than 0. |
| `zeta` | `T` | none | damping ratio | It must be finite and 0 or more. |

- **Result:** An `Sdof` system with `omega` equal to 2 pi divided by `period`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** none. This method does not fail. Cause: `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`). Correct the named input.
- **Example:**

```go
sys, err := dynamics.SdofFromPeriod(0.5, 0.05)
if err != nil {
	panic(err)
}
fmt.Printf("omega=%.6f zeta=%.6f\n", sys.Omega, sys.Zeta)
```

Prints:

```text
omega=12.566371 zeta=0.050000
```

- **Method:** It divides 2 pi by the period and then checks the result as `Sdof::new` does.

### `SdofFromMassStiffness`

- **In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.
- **Call:** `func SdofFromMassStiffness[T Float](m, k, c T) (*Sdof[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `T` | see meaning | mass, for example in kg | It must be finite and greater than 0. |
| `k` | `T` | see meaning | stiffness, force per length, for example in N/m | It must be finite and greater than 0. |
| `c` | `T` | see meaning | damping coefficient, force per speed, for example in N s/m | It must be finite and 0 or more. |

- **Result:** An `Sdof` system. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite. Correct the named input.
- **Example:**

```go
sys, err := dynamics.SdofFromMassStiffness(2.0, 800.0, 8.0)
if err != nil {
	panic(err)
}
fmt.Printf("omega=%.6f zeta=%.6f\n", sys.Omega, sys.Zeta)
```

Prints:

```text
omega=20.000000 zeta=0.100000
```

- **Method:** It sets `omega` to the square root of `k` over `m`, and `zeta` to `c` over twice the square root of `k` times `m`.

### `(*Sdof[T]).Period`

- **In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.
- **Call:** `func (s *Sdof[T]) Period() T`  (a method of the system that `NewSdof` returns)
- **Inputs:**

This call takes no inputs. It reads the fields of the system: `Omega` and `Zeta`.

- **Result:** The natural period, in the time unit of `omega`. It is greater than 0. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** none. This method does not fail. Cause: it never fails. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
fmt.Printf("period=%.6f\n", sys.Period())
```

Prints:

```text
period=3.141593
```

- **Method:** It divides 2 pi by `omega`.

### `(*Sdof[T]).DampedOmega`

- **In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.
- **Call:** `func (s *Sdof[T]) DampedOmega() T`  (a method of the system that `NewSdof` returns)
- **Inputs:**

This call takes no inputs. It reads the fields of the system: `Omega` and `Zeta`.

- **Result:** The damped frequency, in radians per unit time. It is between 0 and `omega`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** none. This method does not fail. Cause: it never fails. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
fmt.Printf("damped omega=%.6f\n", sys.DampedOmega())
```

Prints:

```text
damped omega=1.997498
```

- **Method:** It multiplies `omega` by the square root of 1 minus `zeta` squared, or gives 0 if `zeta` is 1 or more.

The functions below give responses and results.

### `FreeResponse`

- **In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.
- **Call:** `func FreeResponse[T Float](sys *Sdof[T], u0, v0, t T) ([3]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `u0` | `T` | length units | start displacement | It must be finite. |
| `v0` | `T` | length per time | start speed | It must be finite. |
| `t` | `T` | time units | time after the start | It must be finite and 0 or more. |

- **Result:** `[u, v, a]`: displacement, speed and acceleration at time `t`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
r, _ := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)
fmt.Printf("u=%.6f v=%.6f a=%.6f\n", r[0], r[1], r[2])
```

Prints:

```text
u=0.980199 v=-0.393392 a=-3.842117
```

- **Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `StepResponse`

- **In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.
- **Call:** `func StepResponse[T Float](sys *Sdof[T], t T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `t` | `T` | time units | time after the load starts | It must be finite and 0 or more. |

- **Result:** `[u, v]`: displacement and speed per unit of static deflection. Multiply both by the load divided by the stiffness to get real values. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
r, _ := dynamics.StepResponse(sys, 1.0)
fmt.Printf("u=%.6f v=%.6f\n", r[0], r[1])
```

Prints:

```text
u=1.333249 v=1.649475
```

- **Method:** It adds 1 to the free response that starts at minus 1.

### `RectangularPulseResponse`

- **In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.
- **Call:** `func RectangularPulseResponse[T Float](sys *Sdof[T], td, t T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `td` | `T` | time units | how long the load acts | It must be finite and greater than 0. |
| `t` | `T` | time units | time after the load starts | It must be finite and 0 or more. |

- **Result:** `[u, v]`: displacement and speed per unit of static deflection. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
r, _ := dynamics.RectangularPulseResponse(sys, 1.0, 2.0)
fmt.Printf("u=%.6f v=%.6f\n", r[0], r[1])
```

Prints:

```text
u=0.235888 v=-2.884884
```

- **Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `RampStepResponse`

- **In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.
- **Call:** `func RampStepResponse[T Float](sys *Sdof[T], tr, t T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `tr` | `T` | time units | the rise time | It must be finite and greater than 0. |
| `t` | `T` | time units | time after the load starts | It must be finite and 0 or more. |

- **Result:** `[u, v]`: displacement and speed per unit of static deflection. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
r, _ := dynamics.RampStepResponse(sys, 1.0, 2.0)
fmt.Printf("u=%.6f v=%.6f\n", r[0], r[1])
```

Prints:

```text
u=1.709427 v=0.235888
```

- **Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `HarmonicResponse`

- **In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.
- **Call:** `func HarmonicResponse[T Float](zeta, r T) ([5]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zeta` | `T` | none | damping ratio | It must be finite and 0 or more. |
| `r` | `T` | none | the frequency of the push divided by the natural frequency | It must be finite and 0 or more. |

- **Result:** `[rd, phase, rv, ra, tr]`: the factors for displacement, the phase lag in radians (between 0 and pi), the factors for speed and acceleration, and the transmissibility. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the named input.
- **Example:**

```go
r, _ := dynamics.HarmonicResponse(0.05, 1.0)
fmt.Printf("rd=%.6f phase=%.6f rv=%.6f ra=%.6f tr=%.6f\n", r[0], r[1], r[2], r[3], r[4])
```

Prints:

```text
rd=10.000000 phase=1.570796 rv=10.000000 ra=10.000000 tr=10.049876
```

- **Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `ResonancePeak`

- **In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.
- **Call:** `func ResonancePeak[T Float](zeta T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `zeta` | `T` | none | damping ratio | It must be finite and greater than 0. |

- **Result:** `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor. If the damping is large (above about 0.707), the peak is at ratio 0 and the factor is 1. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**

```go
r, _ := dynamics.ResonancePeak(0.05)
fmt.Printf("r_peak=%.6f rd_peak=%.6f\n", r[0], r[1])
```

Prints:

```text
r_peak=0.997497 rd_peak=10.012523
```

- **Method:** It uses the closed-form place of the maximum of the displacement factor.

### `PiecewiseExact`

- **In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.
- **Call:** `func PiecewiseExact[T Float](sys *Sdof[T], dt T, p []T, init [2]T, out [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `dt` | `T` | time units | time step | It must be finite and greater than 0. |
| `p` | `[]T` | length per time squared | the load per unit mass, one value for each step | It must not be empty. Every value must be finite. |
| `init` | `[2]T` | see meaning | `[u0, v0]`, the start displacement and speed | Both must be finite. |
| `out` | `[][3]T` | see meaning | a list of rows to fill | It needs at least as many rows as `p`. |

- **Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. Extra rows stay as they were. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
p := []float64{0, 1, 0}
out := make([][3]float64, len(p))
_ = dynamics.PiecewiseExact(sys, 0.1, p, [2]float64{0, 0}, out)
fmt.Printf("last: u=%.6f v=%.6f a=%.6f\n", out[2][0], out[2][1], out[2][2])
```

Prints:

```text
last: u=0.009786 v=0.095743 a=-0.058293
```

- **Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `PiecewisePeak`

- **In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.
- **Call:** `func PiecewisePeak[T Float](sys *Sdof[T], dt T, p []T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `dt` | `T` | time units | time step | It must be finite and greater than 0. |
| `p` | `[]T` | length per time squared | the load per unit mass | It must not be empty. Every value must be finite. |

- **Result:** The largest absolute displacement at the sample times, in length units. It is 0 or more. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
v, _ := dynamics.PiecewisePeak(sys, 0.1, []float64{0, 1, 0})
fmt.Printf("peak=%.6f\n", v)
```

Prints:

```text
peak=0.009786
```

- **Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `Newmark`

- **In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.
- **Call:** `func Newmark[T Float](sys *Sdof[T], gamma, beta, dt T, p []T, init [2]T, out [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `dt` | `T` | time units | time step | It must be finite and greater than 0. |
| `p` | `[]T` | length per time squared | the load per unit mass | It must not be empty. Every value must be finite. |
| `init` | `[2]T` | see meaning | `[u0, v0]`, the start displacement and speed | Both must be finite. |
| `out` | `[][3]T` | see meaning | a list of rows to fill | It needs at least as many rows as `p`. |

- **Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
p := []float64{0, 1, 0}
out := make([][3]float64, len(p))
_ = dynamics.Newmark(sys, 0.5, 0.25, 0.1, p, [2]float64{0, 0}, out)
fmt.Printf("last: u=%.6f v=%.6f a=%.6f\n", out[2][0], out[2][1], out[2][2])
```

Prints:

```text
last: u=0.009660 v=0.095156 a=-0.057670
```

- **Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `CentralDifference`

- **In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.
- **Call:** `func CentralDifference[T Float](sys *Sdof[T], dt T, p []T, init [2]T, out [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sys` | `*Sdof[T]` | see meaning | the system | none |
| `dt` | `T` | time units | time step | It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2. |
| `p` | `[]T` | length per time squared | the load per unit mass | It must not be empty. Every value must be finite. |
| `init` | `[2]T` | see meaning | `[u0, v0]`, the start displacement and speed | Both must be finite. |
| `out` | `[][3]T` | see meaning | a list of rows to fill | It needs at least as many rows as `p`. |

- **Result:** In row `i` of `out`: `[u, v, a]` at time `i` times `dt`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)` or `errors.Is(err, dynamics.ErrUnstable)`. Use `errors.As` to read the fields. A step that is too large gives `*UnstableError`. Its field `Limit` is the step limit. Give a smaller `dt`. Cause: `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Or `omega` times `dt` is 2 or more (the error is "unstable"). Correct the named input.
- **Example:**

```go
sys, _ := dynamics.NewSdof(2.0, 0.05)
p := []float64{0, 1, 0}
out := make([][3]float64, len(p))
_ = dynamics.CentralDifference(sys, 0.1, p, [2]float64{0, 0}, out)
fmt.Printf("last: u=%.6f v=%.6f a=%.6f\n", out[2][0], out[2][1], out[2][2])
```

Prints:

```text
last: u=0.009901 v=0.096069 a=-0.058818
```

- **Method:** It uses the explicit central difference formulas.

### `ResponseSpectrum`

- **In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.
- **Call:** `func ResponseSpectrum[T Float](ag []T, dt, zeta T, periods []T, out [][3]T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ag` | `[]T` | see meaning | the ground acceleration record, for example in m/s² | It must not be empty. Every value must be finite. |
| `dt` | `T` | time units | time step of the record | It must be finite and greater than 0. |
| `zeta` | `T` | none | damping ratio | It must be finite and 0 or more. |
| `periods` | `[]T` | the time unit of `dt` | the natural periods to check | The list must not be empty. Each period must be finite and greater than 0. |
| `out` | `[][3]T` | see meaning | a list of rows to fill | It needs at least one row for each period. |

- **Result:** In row `j` of `out`: `[SD, PSV, PSA]` for period `j`. These are the largest displacement, the pseudo speed (`omega` times `SD`) and the pseudo acceleration (`omega` times `PSV`). With `ag` in m/s², they are in m, m/s and m/s². For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type. Correct the named input.
- **Example:**

```go
out := make([][3]float64, 1)
_ = dynamics.ResponseSpectrum([]float64{0, 1, 0}, 0.1, 0.05, []float64{1}, out)
fmt.Printf("SD=%.6f PSV=%.6f PSA=%.6f\n", out[0][0], out[0][1], out[0][2])
```

Prints:

```text
SD=0.008734 PSV=0.054878 PSA=0.344809
```

- **Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `RayleighCoefficients`

- **In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.
- **Call:** `func RayleighCoefficients[T Float](omegaI, omegaJ, zetaI, zetaJ T) ([2]T, error)`
- **Inputs:**

This call takes no inputs. It reads the fields of the system: `Omega` and `Zeta`.

- **Result:** `[a0, a1]`: the part of the mass (1/time) and the part of the stiffness (time). They can be negative. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the named input.
- **Example:**

```go
c, _ := dynamics.RayleighCoefficients(10.0, 30.0, 0.05, 0.05)
fmt.Printf("a0=%.6f a1=%.6f\n", c[0], c[1])
```

Prints:

```text
a0=0.750000 a1=0.002500
```

- **Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `RayleighRatio`

- **In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.
- **Call:** `func RayleighRatio[T Float](a0, a1, omega T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a0` | `T` | 1/time | the part of the mass | It must be finite. |
| `a1` | `T` | time | the part of the stiffness | It must be finite. |
| `omega` | `T` | radians per unit time | the frequency | It must be finite and greater than 0. |

- **Result:** The damping ratio, no unit. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the named input.
- **Example:**

```go
v, _ := dynamics.RayleighRatio(0.5, 0.001, 10.0)
fmt.Printf("zeta=%.6f\n", v)
```

Prints:

```text
zeta=0.030000
```

- **Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `ZetaFromDecay`

- **In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.
- **Call:** `func ZetaFromDecay[T Float](uFirst, uLast T, cycles uint32) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `uFirst` | `T` | any unit | a peak at the start | It must be finite and greater than 0. |
| `uLast` | `T` | the same unit | a later peak | It must be greater than 0 and not larger than `u_first`. |
| `cycles` | `uint32` | see meaning | the number of full cycles between the two peaks, as a whole number of 1 or more | none |

- **Result:** The damping ratio, no unit. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the named input.
- **Example:**

```go
v, _ := dynamics.ZetaFromDecay(1.0, 0.5, uint32(1))
fmt.Printf("zeta=%.6f\n", v)
```

Prints:

```text
zeta=0.109653
```

- **Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `ZetaFromHalfPower`

- **In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.
- **Call:** `func ZetaFromHalfPower[T Float](f1, f2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f1` | `T` | see meaning | the lower frequency, where the shaking is the peak divided by the square root of 2 | It must be finite and greater than 0. |
| `f2` | `T` | the same unit as `f1` (hertz or radians per second) | the upper frequency | It must be finite and greater than `f1`. |

- **Result:** The damping ratio, no unit. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the named input.
- **Example:**

```go
v, _ := dynamics.ZetaFromHalfPower(9.5, 10.5)
fmt.Printf("zeta=%.6f\n", v)
```

Prints:

```text
zeta=0.049690
```

- **Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `ModesWorkLen`

- **In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.
- **Call:** `func ModesWorkLen(n int) int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | see meaning | the number of masses (the order of the matrices) | It must be 1 or more, and the result must fit in a `usize`. |

- **Result:** The needed length of the work list: 3 times `n` times `n`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: it never fails. For a very large `n` the answer is not valid, and `modes` rejects it. Correct the named input.
- **Example:**

```go
fmt.Println(dynamics.ModesWorkLen(2))
```

Prints:

```text
12
```

- **Method:** It multiplies 3 by `n` by `n`.

### `Modes`

- **In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.
- **Call:** `func Modes[T Float](k, m []T, n int, omega2, phi, work []T) error`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `[]T` | see meaning | the stiffness matrix, `n` by `n`, row by row, force per length | It must be symmetric and finite. |
| `m` | `[]T` | mass units | the mass matrix, `n` by `n`, row by row | It must be symmetric, finite and positive definite (a real physical mass matrix is). |
| `n` | `int` | see meaning | the number of masses | It must be 1 or more. |
| `omega2` | `[]T` | (radians per unit time) squared | a list of `n` places for the squares of the natural frequencies | none |
| `phi` | `[]T` | see meaning | a list of `n` times `n` places for the mode shapes | Entry `j` times `n` plus `i` is the part `i` of mode `j`. |
| `work` | `[]T` | see meaning | a list with at least `modes_work_len(n)` places | none |

- **Result:** The function fills `omega2` (smallest first) and `phi` (mass-normalized). Take the square root of `omega2` to get `omega`. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)` or `errors.Is(err, dynamics.ErrNotPositiveDefinite)` or `errors.Is(err, dynamics.ErrNotConverged)`. Use `errors.As` to read the fields. A mass matrix that is not positive definite gives `*NotPositiveDefiniteError` (field `Column`, from 0). A method that does not settle gives `*NotConvergedError` (field `Sweeps`). Cause: `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Or `m` is not positive definite. Or the method does not settle within 30 sweeps. Correct the named input.
- **Example:**

```go
k := []float64{2, -1, -1, 2}
m := []float64{1, 0, 0, 1}
omega2 := make([]float64, 2)
phi := make([]float64, 4)
work := make([]float64, dynamics.ModesWorkLen(2))
_ = dynamics.Modes(k, m, 2, omega2, phi, work)
fmt.Printf("omega2=%.6f %.6f\n", omega2[0], omega2[1])
```

Prints:

```text
omega2=1.000000 3.000000
```

- **Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `Participation`

- **In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.
- **Call:** `func Participation[T Float](m []T, n int, phi, influence []T) ([2]T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `[]T` | mass units | the mass matrix, `n` by `n` | All entries must be finite. |
| `n` | `int` | see meaning | the number of masses | It must be 1 or more. |
| `phi` | `[]T` | see meaning | one mode shape of `n` finite values | none |
| `influence` | `[]T` | see meaning | the influence vector of `n` finite values (1 for each mass that moves with the ground) | none |

- **Result:** `[gamma, m_eff]`: the participation factor and the effective modal mass. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the named input.
- **Example:**

```go
r, _ := dynamics.Participation([]float64{1, 0, 0, 1}, 2, []float64{1, 0}, []float64{1, 1})
fmt.Printf("gamma=%.6f effective mass=%.6f\n", r[0], r[1])
```

Prints:

```text
gamma=1.000000 effective mass=1.000000
```

- **Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

### `Srss`

- **In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.
- **Call:** `func Srss[T Float](r []T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[]T` | see meaning | the peak value of each mode, all in one unit | The list must not be empty. Every value must be finite. A value can be negative. |

- **Result:** The combined value, in the unit of `r`. It is 0 or more. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `r` is empty or has a value that is not finite. Correct the named input.
- **Example:**

```go
v, _ := dynamics.Srss([]float64{3, 4})
fmt.Printf("srss=%.6f\n", v)
```

Prints:

```text
srss=5.000000
```

- **Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `CqcCorrelation`

- **In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.
- **Call:** `func CqcCorrelation[T Float](beta, zeta T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beta` | `T` | none | the frequency of one mode divided by the frequency of the other | It must be finite and greater than 0. |
| `zeta` | `T` | none | the damping ratio of both modes | It must be finite and greater than 0. |

- **Result:** The correlation, between 0 and 1. It is 1 when `beta` is 1. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `beta` or `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**

```go
v, _ := dynamics.CqcCorrelation(0.9, 0.05)
fmt.Printf("correlation=%.6f\n", v)
```

Prints:

```text
correlation=0.473028
```

- **Method:** It uses the closed-form CQC formula for equal damping.

### `Cqc`

- **In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.
- **Call:** `func Cqc[T Float](r, omega []T, zeta T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[]T` | see meaning | the peak value of each mode, all in one unit | The list must not be empty. Every value must be finite. |
| `omega` | `[]T` | the same order as `r` | the natural frequency of each mode | It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared. |
| `zeta` | `T` | none | one damping ratio for all modes | It must be finite and greater than 0. |

- **Result:** The combined value, in the unit of `r`. It is 0 or more. For `float32`, pass `float32` values. The result is then `float32`.
- **Errors:** The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.ErrInvalidInput)`. Use `errors.As` to read the fields. Cause: `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the named input.
- **Example:**

```go
v, _ := dynamics.Cqc([]float64{3, 4}, []float64{10, 10.5}, 0.05)
fmt.Printf("cqc=%.6f\n", v)
```

Prints:

```text
cqc=6.661745
```

- **Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

### More functions

These Go functions have no section of their own yet. Read their comments in the `go/` folder.

| Function | What it does | Result |
|---|---|---|
| `NewmarkBilinear` | Step-by-step response of a spring that yields (bilinear), from rest. | `[u, v, a, fs]` per sample |
| `NewmarkMdof` | Step-by-step response of a many-mass system. | displacement, speed and acceleration vectors per sample |
| `NewmarkMdofWorkLen` | Work list size for the many-mass step method: `2*n*n+2*n`. | one integer |
| `EnergyHistory` | Energy of a one-mass system under a ground record, per unit mass. | `[EK, ED, ES, EI]` per sample |
| `InputEnergySpectrum` | Largest input energy for each period. | `[max EI, sqrt(2*max EI)]` per period |
| `ResponseSpectrumTotal` | Response spectrum with total acceleration. | peak velocity and total acceleration per period |
| `HalfSinePulseResponse` | Response to a half-sine pulse, from rest. | `[u, v]` |
| `TriangularPulseResponse` | Response to a triangular pulse, from rest. | `[u, v]` |
| `DuctilityDemand` | Peak displacement divided by yield displacement. | one number |
| `YieldStrengthForDuctility` | Yield force per mass for a target ductility. | one number |
| `ConstantDuctilitySpectrum` | Yield strength, yield displacement and reduction factor for each period. | three numbers per period |
| `RayleighDampingMatrix` | Writes the damping matrix `C = a0*M + a1*K`. | fills `c` |
| `ModalDampingMatrix` | Writes a damping matrix from mode shapes and modal damping ratios. | fills `c` |
| `ModalDampingRatios` | Writes the modal damping ratios of a damping matrix. | fills `zeta` |
| `ModalTimeHistory` | Displacement history at one degree of freedom, from modes. | fills `out` |
| `ModalForceFrf` | Displacement frequency response to a force vector. | `[real, imag]` per degree of freedom |
| `ModalGroundFrf` | Relative displacement frequency response per ground acceleration. | `[real, imag]` per degree of freedom |

## Errors

A function that can fail gives an `error`. It is `nil` when the call works. Check it before you use the result.

| Test with `errors.Is` | Type for `errors.As` | Fields | Message |
|---|---|---|---|
| `dynamics.ErrInvalidInput` | `*dynamics.InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `dynamics.ErrUnstable` | `*dynamics.UnstableError[T]` | `Limit` (the step must be less than it) | `unstable: dt must be less than {limit}` |
| `dynamics.ErrNotPositiveDefinite` | `*dynamics.NotPositiveDefiniteError` | `Column` (from 0) | `mass matrix not positive definite at column {column}` |
| `dynamics.ErrNotConverged` | `*dynamics.NotConvergedError` | `Sweeps` | `no convergence after {sweeps} sweeps` |

Declare a pointer variable and pass its address to `errors.As`. For a stability error, use the type of the call, for example `var detail *dynamics.UnstableError[float32]`. Quick start program 2 shows the code.

## Number types

- The functions are generic. The type `Float` means `float32` or `float64`, or a type that has one of them as base type.
- The result has the type of the inputs. `NewSdof(float32(6), float32(0.05))` gives `*Sdof[float32]`.
- Slice sizes and indexes are `int`. Cycle counts are `uint32`.
- Use one unit system. With metres, seconds and kilograms, `omega` is in radians per second, `zeta` has no unit, and periods and `dt` are in seconds.
- A load `p` for one mass is a force per unit mass (m/s²). For a ground record, use `-ag`.
- Matrices are stored row by row. Entry `phi[j*n+i]` is part `i` of mode `j`.

## Accuracy

The Rust code was compared with reference values. The Go code follows its steps.
The validation report holds 3,870 rows, in f64 and f32. 120 rows test error cases.
The reference values come from mpmath at 60 digits. Some rows also compare with scipy and numpy.
The largest error is in units of `eps * scale`. `eps` is the smallest step of the number type. `scale` is the size of the values in the row.
Each number in the table is the largest over all rows of that function.

| Function | f64 rows | f64 largest error | f32 rows | f32 largest error |
|---|---|---|---|---|
| `sdof` | 42 | 1.25 | 42 | 0.599 |
| `free_response` | 605 | 0.985 | 605 | 0.564 |
| `harmonic_response` | 279 | 1.64 | 279 | 1.23 |
| `resonance_peak` | 15 | 1 | 15 | 0.432 |
| `step_response` | 49 | 0.352 | 49 | 0.345 |
| `rectangular_pulse_response` | 97 | 0.362 | 97 | 0.523 |
| `ramp_step_response` | 97 | 4 | 97 | 4 |
| `newmark` | 240 | 789 | 240 | 992 |
| `central_difference` | 129 | 126 | 129 | 186 |
| `piecewise_exact` | 165 | 597 | 165 | 324 |
| `piecewise_peak` | 6 | 340 | 6 | 103 |
| `response_spectrum` | 53 | 340 | 53 | 103 |
| `rayleigh_coefficients` | 14 | 0.534 | 14 | 0.535 |
| `rayleigh_ratio` | 4 | 0 | 4 | 0.188 |
| `zeta_from_decay` | 8 | 25.2 | 8 | 33.8 |
| `zeta_from_half_power` | 7 | 0.61 | 7 | 0.417 |
| `modes` | 66 | 2.44 | 66 | 2.46 |
| `participation` | 24 | 0.272 | 24 | 0.408 |
| `srss` | 8 | 0 | 8 | 0.211 |
| `cqc_correlation` | 20 | 2.26 | 20 | 1.35 |
| `cqc` | 7 | 0.246 | 7 | 0.0831 |

These numbers do not guarantee the accuracy for every input.
See the [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json).

The Go code uses the Go `math` package. A Go result can differ from the Rust result in the last bits. It is not bit for bit the same.

## Release notes

Newest first. Only changes that a Go user can see are here.

- Unreleased: a Go package is in this repository, in no package registry. You build it from a checkout. It has the functions of the Rust crate, for `float32` and `float64`.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md).

## Help

If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

## Technical notes

The Go functions follow the steps and the order of operations of the Rust code. A product that feeds a sum is rounded as `T(x*y) + z`, so that no machine fuses them. The tests replay the reference tables of the repository for both number types.
Notes for maintainers: [docs/go.md](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/go.md).
To check the examples of this page, run `(cd go && go test -run Readme -v ./...)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
