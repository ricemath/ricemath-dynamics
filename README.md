# ricemath-dynamics

**Languages:** [Rust](https://github.com/ricemath/ricemath-dynamics/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-dynamics/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-dynamics/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-dynamics/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-dynamics/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-dynamics/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-dynamics/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-dynamics/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-dynamics/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-dynamics/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-dynamics/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-dynamics/blob/main/cobol/README.md)

Some things shake: a building in an earthquake, a bridge under a truck, a machine on a floor. This library tells you how they shake.
You describe the thing with a few numbers. You give the push, for example a sudden load or a ground movement. The library gives you how far it moves, how fast it moves and how hard it speeds up.
An engineer who checks a building for an earthquake uses it. So does a person who wants to know if a machine will shake its floor.
Example: a tank on a tower has a natural period of 0.5 seconds and 5 percent damping. You give it a record of an earthquake. The library gives you the largest sideways movement of the tank.
The library only does the calculation. It does not read files and it does not draw graphs. It has no design code rules in it.

This crate calculates linear structural dynamics for engineers and scientists.
It gives SDOF free and forced vibration, Newmark-beta time histories and elastic response spectra.
It also gives Rayleigh damping, natural modes and SRSS and CQC modal combinations.
The methods are the standard methods of structural dynamics textbooks, in consistent units.

- `no_std`: disable the default `std` feature to use the crate without the standard library.
- No allocation: you supply the output and work slices.
- No unsafe code with the default features: the crate root has `#![forbid(unsafe_code)]`.
- `f32` and `f64`: all functions are generic over the sealed `Float` trait.
- Same bits on every platform: transcendental functions use `libm`; the crate also depends on `ricemath-core` for shared measured and uncertain number types.

## Install

Run this command in your project:

```sh
cargo add ricemath-dynamics
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-dynamics = "0.1"
```

- Versions: crates.io has releases 0.1.0 (2026-12-07), 0.1.1 (2026-12-08) and 0.1.2 (2026-12-14). You need Rust 1.85 or newer.
- Platforms: any platform that Rust supports. The crate has no system dependency.
- Go: run `go get ricemath.com/dynamics@latest`. The documentation is at https://pkg.go.dev/ricemath.com/dynamics.
- Ada: the crate is not on the Alire index yet. See [the Ada page](docs/ada.md) for the steps from the source.
- Perl: install the C library, then run `cpanm Math::RiceMath::Dynamics`. See [the Perl install guide](docs/perl.md).
- [Excel XLL](docs/excel-xll.md)
- [Excel add-in](docs/excel.md)
- MATLAB and Octave: the functions `ricemath.dynamics.*` are described in [docs/matlab.md](docs/matlab.md).
- For `no_std`, use `ricemath-dynamics = { version = "0.1", default-features = false }`.

The optional `simd` feature adds AVX2 kernels on x86-64 and NEON kernels on ARM64.
It is off by default. Turn it on in Cargo.toml:

```toml
ricemath-dynamics = { version = "0.1", features = ["simd"] }
```

It applies to `batch::rayleigh_ratio_batch` and `batch::cqc_correlation_batch`.
Each result has the same bits as the scalar function for that element.
The kernels keep the scalar operation order and do not use fused multiply-add.
Other targets use the scalar kernel. On x86-64, AVX2 must be available at run time.
Call `batch::batch_kernel()` to check which kernel is in use.
Speed depends on the function and batch size. See the [measured benchmarks](docs/benchmarks.md).

Import what you need from the crate root:

```rust,ignore
use ricemath_dynamics::{Error, Float, Sdof, free_response};
```

## Quick start

This program makes a one-mass system from mass, stiffness and damping.
Then it gives the free vibration 0.5 s after a start displacement of 0.01 m.

```rust
use ricemath_dynamics::{Error, Sdof, free_response};

fn main() -> Result<(), Error<f64>> {
    let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
    let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?;
    println!("u = {:.5} m, v = {:.5} m/s, a = {:.5} m/s2", u, v, a);
    Ok(())
}
```

```text
u = -0.00529 m, v = 0.06480 m/s, a = 1.98724 m/s2
```

This program gives an input that is not valid.
The error says which input is wrong and why.

```rust
use ricemath_dynamics::Sdof;

fn main() {
    match Sdof::new(-1.0_f64, 0.05) {
        Ok(sys) => println!("omega = {}", sys.omega),
        Err(error) => println!("Error: {}", error),
    }
}
```

```text
Error: invalid input omega: must be finite and greater than 0
```

The [bibliography](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/bibliography.md) names the source of each function.

See the [worked examples](docs/pages/examples.md) for daily dynamics calculations.

## Functions

Use one consistent unit system. The examples use metres (m), seconds (s) and kilograms (kg).
Some words that the sections use:

- **SDOF**: a system with one mass that moves in one direction. The type `Sdof` holds it.
- **`omega`**: the natural circular frequency, in radians per second (rad/s). It is how fast the system shakes by itself.
- **`zeta`**: the damping ratio. It has no unit. 0 means no damping. 1 is critical damping. 5 percent is 0.05.
- **Period**: the time of one full shake. It is 2 pi divided by `omega`.
- **Load `p`**: force per unit mass (m/s²), or `-ag` for ground acceleration `ag`.
- **Pulse functions**: `u` is the displacement divided by the static deflection (the movement under the same load held still). `v` is the speed divided by the static deflection.
- Angles are radians. Matrices are row-major. `modes` stores component `i` of mode `j` at `phi[j * n + i]`.

This index lists every function that [the crate root](https://github.com/ricemath/ricemath-dynamics/blob/main/src/lib.rs) re-exports, and the `Sdof` methods.
Each name links to its section below.

- [`free_response`](#free_response): returns `[u, v, a]` (m, m/s, m/s²); inputs `sys`, `u0` (m), `v0` (m/s), `t` (s). Closed-form free vibration for every damping ratio.
- [`harmonic_response`](#harmonic_response): returns `[rd, phase, rv, ra, tr]` (factors dimensionless; phase rad); inputs `zeta`, forcing/natural frequency ratio `r` (dimensionless). Displacement, velocity, acceleration amplification and transmissibility.
- [`resonance_peak`](#resonance_peak): returns `[r_peak, rd_peak]` (dimensionless); inputs `zeta` (dimensionless). Requires positive damping; returns `[0, 1]` when no nonzero-frequency peak exists.
- [`step_response`](#step_response): returns Normalized `[u, v]` (dimensionless, s⁻¹); inputs `sys`, `t` (s). Unit step from rest.
- [`rectangular_pulse_response`](#rectangular_pulse_response): returns Normalized `[u, v]` (dimensionless, s⁻¹); inputs `sys`, duration `td`, `t` (s). Rectangular pulse from rest.
- [`ramp_step_response`](#ramp_step_response): returns Normalized `[u, v]` (dimensionless, s⁻¹); inputs `sys`, rise time `tr`, `t` (s). Ramp to a constant force from rest.
- [`newmark`](#newmark): returns `()`; writes `[u, v, a]` per sample (m, m/s, m/s²); inputs `sys`, `gamma`, `beta` (dimensionless), `dt` (s), `p`, initial `[u0, v0]`, `out`. Newmark-beta; average and linear acceleration choices.
- [`central_difference`](#central_difference): returns `()`; writes `[u, v, a]` per sample (m, m/s, m/s²); inputs `sys`, `dt` (s), `p`, initial `[u0, v0]`, `out`. Explicit method; requires `omega * dt < 2`.
- [`piecewise_exact`](#piecewise_exact): returns `()`; writes `[u, v, a]` per sample (m, m/s, m/s²); inputs `sys`, `dt` (s), `p`, initial `[u0, v0]`, `out`. Exact solution for a load linear between samples.
- [`piecewise_peak`](#piecewise_peak): returns Maximum sampled absolute displacement (m); inputs `sys`, `dt` (s), `p`. Same piecewise linear load, starting from rest.
- [`response_spectrum`](#response_spectrum): returns `()`; writes `[SD, PSV, PSA]` per period (m, m/s, m/s²); inputs `ag` (m/s²), `dt` (s), `zeta`, periods (s), `out`. Piecewise exact oscillator response from rest; sample peaks only.
- [`rayleigh_coefficients`](#rayleigh_coefficients): returns `[a0, a1]` (s⁻¹, s); inputs Two distinct `omega` (rad/s), two `zeta` (dimensionless). Fits mass- and stiffness-proportional damping.
- [`rayleigh_ratio`](#rayleigh_ratio): returns Damping ratio (dimensionless); inputs `a0` (s⁻¹), `a1` (s), `omega` (rad/s). Computes `a0 / (2 omega) + a1 omega / 2`.
- [`zeta_from_decay`](#zeta_from_decay): returns Damping ratio (dimensionless); inputs `u_first`, `u_last` (same displacement units), cycle count. Logarithmic decrement of positive free-decay peaks.
- [`zeta_from_half_power`](#zeta_from_half_power): returns Damping ratio (dimensionless); inputs `f1`, `f2` (same frequency units, e.g. Hz). Exact half-power relation stated in the spec.
- [`modes_work_len`](#modes_work_len): returns Work slice length (number of scalar elements); inputs Matrix order `n` (count). `3 * n * n`; the length must fit in `usize`.
- [`modes`](#modes): returns `()`; writes `omega2` (s⁻²), mass-normalized `phi` (kg⁻¹ᐟ²); inputs Stiffness `k` (N/m), mass `m` (kg), order `n`, output and work slices. Cholesky and cyclic Jacobi solve `K phi = omega² M phi`; eigenvalues sorted ascending.
- [`participation`](#participation): returns `[gamma, effective_mass]` (inverse mode-shape units, kg); inputs Mass matrix (kg), `n`, one mode `phi`, dimensionless influence `iota`. For mass-normalized modes, `gamma` has units kg¹ᐟ².
- [`srss`](#srss): returns Combined modal peak (same units as `r`); inputs Modal peaks `r` (one consistent response unit). Square root of sum of squares.
- [`cqc_correlation`](#cqc_correlation): returns Correlation coefficient (dimensionless); inputs Frequency ratio `beta`, common `zeta` (dimensionless). Der Kiureghian complete quadratic combination correlation.
- [`cqc`](#cqc): returns Combined modal peak (same units as `r`); inputs Modal peaks `r`, frequencies `omega` (rad/s), common `zeta`. Complete quadratic combination, including cross-modal correlations.
- [`Sdof::new`](#sdofnew): returns `Sdof` with `omega` (rad/s), `zeta` (dimensionless); inputs `omega` (rad/s), `zeta`. Validates frequency and damping.
- [`Sdof::from_period`](#sdoffrom_period): returns `Sdof`; inputs Natural period (s), `zeta`. Converts period to circular frequency.
- [`Sdof::from_mass_stiffness`](#sdoffrom_mass_stiffness): returns `Sdof`; inputs Mass (kg), stiffness (N/m), viscous damping (N·s/m). Computes `omega` and `zeta`.
- [`Sdof::period`](#sdofperiod): returns Natural period (s); inputs `&self`. `2 pi / omega`.
- [`Sdof::damped_omega`](#sdofdamped_omega): returns Damped circular frequency (rad/s); inputs `&self`. Zero for critical or overdamping.

`Float` is the sealed arithmetic trait for `f32` and `f64`. `Error` is the shared error type. `VERSION` is the version string.
Each function works with `f32` and with `f64`: `T` in a call is one of the two. The section of a function shows the `f64` call.
The structs and enums are described in the section of the first function that uses them:
`Sdof` (fields `omega` and `zeta`, both `T`) in `Sdof::new`, and `Error` in the Errors section.

### `Sdof::new`

- **In plain words:** Makes a one-mass system when you know how fast it shakes by itself and how much damping it has. Use it when you have `omega` and `zeta`. If you know the period or the mass and the stiffness, use the other two.
- **Call:**

```text
pub fn new(omega: T, zeta: T) -> Result<Sdof<T>, Error<T>>
```

- **Inputs:**

- `omega` (`T`; rad/time): Natural frequency, in radians per unit time. It must be finite, normal and greater than 0.
- `zeta` (`T`; none): Damping ratio, no unit. It must be finite and 0 or more.

- **Result:** `Sdof<T>`; the system (`omega` in rad per time unit, `zeta` with no unit).
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `omega` is not finite, is too small to be a normal number or is not greater than 0 (the error names `omega`). Or `zeta` is not finite or is less than 0 (the error names `zeta`). Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::new(10.0_f64, 0.05)?;
println!("omega = {}, zeta = {}", sys.omega, sys.zeta);
Ok::<(), Error<f64>>(())
```

```text
omega = 10, zeta = 0.05
```

- **Method:** It checks the two numbers and keeps them.

### `Sdof::from_period`

- **In plain words:** Makes a one-mass system when you know the time of one full shake. Use it when you have a measured or planned period instead of a frequency.
- **Call:**

```text
pub fn from_period(period: T, zeta: T) -> Result<Sdof<T>, Error<T>>
```

- **Inputs:**

- `period` (`T`; time): Natural period, in time units. It must be finite and greater than 0.
- `zeta` (`T`; none): Damping ratio, no unit. It must be finite and 0 or more.

- **Result:** `Sdof<T>` with `omega` equal to 2 pi divided by `period`.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `period` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or 2 pi divided by `period` is too large for the number type (the error names `omega`). Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::from_period(0.5_f64, 0.05)?;
println!("omega = {:.4}", sys.omega);
Ok::<(), Error<f64>>(())
```

```text
omega = 12.5664
```

- **Method:** It divides 2 pi by the period and then checks the result as `Sdof::new` does.

### `Sdof::from_mass_stiffness`

- **In plain words:** Makes a one-mass system from real values: the mass, the stiffness of the spring and the damping of the damper. Use it when you know the parts and not the frequency.
- **Call:**

```text
pub fn from_mass_stiffness(
    m: T,
    k: T,
    c: T,
) -> Result<Sdof<T>, Error<T>>
```

- **Inputs:**

- `m` (`&[T]`; mass): Mass, for example in kg. It must be finite and greater than 0.
- `k` (`&[T]`; force/length): Stiffness, force per length, for example in N/m. It must be finite and greater than 0.
- `c` (`T`; force/speed): Damping coefficient, force per speed, for example in N s/m. It must be finite and 0 or more.
- (all three): All three must use one unit system.

- **Result:** `Sdof<T>`; the system.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `m` or `k` is not finite or not greater than 0. Or `c` is not finite or is less than 0. Or the square root of `k` over `m` is not a normal positive number. Or the damping ratio is not finite. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
println!("omega = {:.4}, zeta = {:.4}", sys.omega, sys.zeta);
Ok::<(), Error<f64>>(())
```

```text
omega = 20.0000, zeta = 0.0500
```

- **Method:** It sets `omega` to the square root of `k` over `m`, and `zeta` to `c` over twice the square root of `k` times `m`.

### `Sdof::period`

- **In plain words:** Tells you the time of one full shake of the system with no damping. Use it when you have an `Sdof` and need its period.
- **Call:**

```text
pub fn period(&self) -> T
```

- **Inputs:**

None. The method uses `&self`, the `Sdof` value.

- **Result:** `T`; the natural period, in the time unit of `omega`. It is greater than 0.
- **Errors:**
  - None. This function does not return a `Result`.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::new(10.0_f64, 0.05)?;
println!("period = {:.4}", sys.period());
Ok::<(), Error<f64>>(())
```

```text
period = 0.6283
```

- **Method:** It divides 2 pi by `omega`.

### `Sdof::damped_omega`

- **In plain words:** Tells you how fast the system really shakes when it has damping. Use it when you want the frequency that you would measure on a free shake. The answer is 0 when the damping is 1 or more, because then nothing swings.
- **Call:**

```text
pub fn damped_omega(&self) -> T
```

- **Inputs:**

None. The method uses `&self`, the `Sdof` value.

- **Result:** `T`; the damped circular frequency, in rad per time unit, between 0 and `omega`.
- **Errors:**
  - None. This function does not return a `Result`.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::new(10.0_f64, 0.05)?;
println!("damped omega = {:.4}", sys.damped_omega());
Ok::<(), Error<f64>>(())
```

```text
damped omega = 9.9875
```

- **Method:** It multiplies `omega` by the square root of 1 minus `zeta` squared, or gives 0 if `zeta` is 1 or more.

### `free_response`

- **In plain words:** Tells you where a system is, how fast it moves and how hard it accelerates at one time, when you pull it away or hit it at the start and then let it go. Use it for a shake with no outside load.
- **Call:**

```text
pub fn free_response<T: Float>(
    sys: &Sdof<T>,
    u0: T,
    v0: T,
    t: T,
) -> Result<[T; 3], Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `u0` (`T`; length): Start displacement, in length units. It must be finite.
- `v0` (`T`; length/time): Start speed, in length per time. It must be finite.
- `t` (`T`; time): Time after the start, in time units. It must be finite and 0 or more.

- **Result:** `[T; 3]` = `[u, v, a]`: displacement (length), speed (length/time), acceleration (length/time²) at time `t`.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `u0` or `v0` is not finite. Or `t` is not finite or is less than 0. Or the answer is too large for the number type. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, free_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?;
println!("{:.6} {:.6} {:.6}", u, v, a);
Ok::<(), Error<f64>>(())
```

```text
0.001788 0.074911 -0.253697
```

- **Method:** It uses the closed-form solution for under, critical and over damping, in a form that stays exact near critical damping.

### `step_response`

- **In plain words:** Tells you how a system moves from rest when a load starts at once and then stays, for example a weight put on a spring. Use it for sudden loads that do not end.
- **Call:**

```text
pub fn step_response<T: Float>(
    sys: &Sdof<T>,
    t: T,
) -> Result<[T; 2], Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `t` (`T`; time): Time after the load starts, in time units. It must be finite and 0 or more.

- **Result:** `[T; 2]` = `[u, v]`: displacement and speed per unit of static deflection (no unit, and 1/time). Multiply both by the load divided by the stiffness.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `t` is not finite or is less than 0, or the answer is too large for the number type. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, step_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v] = step_response(&sys, 0.5)?;
println!("{:.4} {:.4}", u, v);
Ok::<(), Error<f64>>(())
```

```text
0.8212 -7.4911
```

- **Method:** It adds 1 to the free response that starts at minus 1.

### `rectangular_pulse_response`

- **In plain words:** Tells you how a system moves when a constant load acts for a short time and then stops. Use it for a blast or a knock of known length.
- **Call:**

```text
pub fn rectangular_pulse_response<T: Float>(
    sys: &Sdof<T>,
    td: T,
    t: T,
) -> Result<[T; 2], Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `td` (`T`; time): How long the load acts, in time units. It must be finite and greater than 0.
- `t` (`T`; time): Time after the load starts, in time units. It must be finite and 0 or more.

- **Result:** `[T; 2]` = `[u, v]`: displacement and speed per unit of static deflection (no unit, and 1/time).
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `td` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, rectangular_pulse_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v] = rectangular_pulse_response(&sys, 0.2, 0.5)?;
println!("{:.4} {:.4}", u, v);
Ok::<(), Error<f64>>(())
```

```text
-1.0242 -8.7393
```

- **Method:** Before `td` it uses the step response. After `td` it uses the free response from the state at `td`.

### `ramp_step_response`

- **In plain words:** Tells you how a system moves when a load grows in a straight line for a time and then stays. Use it when a load arrives slowly and not at once.
- **Call:**

```text
pub fn ramp_step_response<T: Float>(
    sys: &Sdof<T>,
    tr: T,
    t: T,
) -> Result<[T; 2], Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `tr` (`T`; time): The rise time, in time units. It must be finite and greater than 0.
- `t` (`T`; time): Time after the load starts, in time units. It must be finite and 0 or more.

- **Result:** `[T; 2]` = `[u, v]`: displacement and speed per unit of static deflection (no unit, and 1/time).
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `tr` is not finite or not greater than 0. Or `t` is not finite or is less than 0. Or a state is too large for the number type. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, ramp_step_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v] = ramp_step_response(&sys, 0.3, 0.5)?;
println!("{:.4} {:.4}", u, v);
Ok::<(), Error<f64>>(())
```

```text
1.5417 -1.7068
```

- **Method:** It adds the straight-line load to a free response during the rise, and then uses a free response from the state at `tr`.

### `harmonic_response`

- **In plain words:** Tells you how strongly a system shakes when a push goes up and down at a steady rate. Use it to find out how much a machine or a wind push is made larger by the system.
- **Call:**

```text
pub fn harmonic_response<T: Float>(
    zeta: T,
    r: T,
) -> Result<[T; 5], Error<T>>
```

- **Inputs:**

- `zeta` (`T`; none): Damping ratio, no unit. It must be finite and 0 or more.
- `r` (`T`; none): The frequency of the push divided by the natural frequency, no unit. It must be finite and 0 or more.

- **Result:** `[T; 5]` = `[rd, phase, rv, ra, tr]`: displacement factor, phase lag (rad, 0 to pi), speed factor, acceleration factor and transmissibility. All but the phase have no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `zeta` is not finite or is less than 0. Or `r` is not finite or is less than 0. Or `zeta` is 0 and `r` is 1, because then the shaking has no end. Or a factor is too large for the number type. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, harmonic_response};
let [rd, phase, rv, ra, tr] = harmonic_response(0.05_f64, 0.9)?;
println!("{:.4} {:.4} {:.4} {:.4} {:.4}", rd, phase, rv, ra, tr);
Ok::<(), Error<f64>>(())
```

```text
4.7565 0.4424 4.2809 3.8528 4.7757
```

- **Method:** It uses the closed-form steady-state formulas for a one-mass system.

### `resonance_peak`

- **In plain words:** Tells you the worst case of a steady up and down push: at which frequency ratio the shaking is largest, and how large it is. Use it for a quick check of the worst case.
- **Call:**

```text
pub fn resonance_peak<T: Float>(zeta: T) -> Result<[T; 2], Error<T>>
```

- **Inputs:**

- `zeta` (`T`; none): Damping ratio, no unit. It must be finite and greater than 0.

- **Result:** `[T; 2]` = `[r_peak, rd_peak]`: the frequency ratio of the peak and the largest displacement factor, both with no unit. For `zeta` above about 0.707 the result is `[0, 1]`.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `zeta` is not finite or not greater than 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, resonance_peak};
let [ratio, factor] = resonance_peak(0.05_f64)?;
println!("{:.4} {:.4}", ratio, factor);
Ok::<(), Error<f64>>(())
```

```text
0.9975 10.0125
```

- **Method:** It uses the closed-form place of the maximum of the displacement factor.

### `piecewise_exact`

- **In plain words:** Tells you the full movement of a system, at every time step, under a load that you give as a list of numbers. Use it for a measured force or ground record. It stays exact for any step size, if the load is a straight line between two numbers.
- **Call:**

```text
pub fn piecewise_exact<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    p: &[T],
    init: [T; 2],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `dt` (`T`; time): Time step, in time units. It must be finite and greater than 0.
- `p` (`&[T]`; length/time²): The load per unit mass, one value for each step, in length per time squared. It must not be empty. Every value must be finite.
- `init` (`[T; 2]`; length, length/time): `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out` (`&mut [[T; 3]]`): A list of rows to fill. It needs at least as many rows as `p`. See the Errors line.

- **Result:** `()`. The function writes row `i` of `out` as `[u, v, a]` (length, length/time, length/time²) at time `i * dt`. Extra rows stay as they were.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, piecewise_exact};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let mut out = [[0.0_f64; 3]; 5];
piecewise_exact(&sys, 0.1, &p, [0.0, 0.0], &mut out)?;
for row in &out {
    println!("{:.4?}", row);
}
Ok::<(), Error<f64>>(())
```

```text
[0.0000, 0.0000, 0.0000]
[0.0015, 0.0445, 0.8008]
[0.0104, 0.1333, 0.8247]
[0.0238, 0.0955, -1.4768]
[0.0238, -0.1097, -2.2672]
```

- **Method:** It solves each step exactly, for a load that is a straight line between two samples.

### `piecewise_peak`

- **In plain words:** Tells you the largest movement of a system that starts at rest, under a load that you give as a list. Use it when you do not need the whole history.
- **Call:**

```text
pub fn piecewise_peak<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    p: &[T],
) -> Result<T, Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `dt` (`T`; time): Time step, in time units. It must be finite and greater than 0.
- `p` (`&[T]`; length/time²): The load per unit mass, in length per time squared. It must not be empty. Every value must be finite.

- **Result:** `T`; the largest absolute displacement at the sample times, in length units. It is 0 or more.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `dt` is not finite or not greater than 0, or `p` is empty or has a value that is not finite. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, piecewise_peak};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let peak = piecewise_peak(&sys, 0.1, &p)?;
println!("{:.6}", peak);
Ok::<(), Error<f64>>(())
```

```text
0.023812
```

- **Method:** It runs the steps of `piecewise_exact` from rest and keeps the largest absolute displacement.

### `newmark`

- **In plain words:** Tells you the movement of a system at every time step, with a step-by-step method that you set up yourself. Use it when you want the common Newmark method with your own settings.
- **Call:**

```text
pub fn newmark<T: Float>(
    sys: &Sdof<T>,
    gamma: T,
    beta: T,
    dt: T,
    p: &[T],
    init: [T; 2],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `gamma` (`T`; none): The two settings of the method, no unit. Both must be finite and greater than 0. The pair 1/2 and 1/4 is the average acceleration method. The pair 1/2 and 1/6 is the linear acceleration method.
- `beta` (`T`; none): The two settings of the method, no unit. Both must be finite and greater than 0. The pair 1/2 and 1/4 is the average acceleration method. The pair 1/2 and 1/6 is the linear acceleration method.
- `dt` (`T`; time): Time step, in time units. It must be finite and greater than 0.
- `p` (`&[T]`; length/time²): The load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init` (`[T; 2]`; length, length/time): `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out` (`&mut [[T; 3]]`): A list of rows to fill. It needs at least as many rows as `p`. See the Errors line.

- **Result:** `()`. The function writes row `i` of `out` as `[u, v, a]` (length, length/time, length/time²) at time `i * dt`.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `gamma`, `beta` or `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, newmark};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let mut out = [[0.0_f64; 3]; 5];
newmark(&sys, 0.5, 0.25, 0.1, &p, [0.0, 0.0], &mut out)?;
for row in &out {
    println!("{:.4?}", row);
}
Ok::<(), Error<f64>>(())
```

```text
[0.0000, 0.0000, 0.0000]
[0.0019, 0.0385, 0.7692]
[0.0099, 0.1213, 0.8876]
[0.0212, 0.1045, -1.2244]
[0.0230, -0.0684, -2.2321]
```

- **Method:** It uses the Newmark-beta update with the balance of forces at each sample.

### `central_difference`

- **In plain words:** Tells you the movement of a system at every time step, with a fast step-by-step method. Use it when the time step is small. The method gives wrong answers when the step is too large, so the function stops you.
- **Call:**

```text
pub fn central_difference<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    p: &[T],
    init: [T; 2],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `sys` (`&Sdof<T>`): The system. See the Errors line.
- `dt` (`T`; time): Time step, in time units. It must be finite and greater than 0. The value of `omega` times `dt` must be less than 2.
- `p` (`&[T]`; length/time²): The load per unit mass, in length per time squared. It must not be empty. Every value must be finite.
- `init` (`[T; 2]`; length, length/time): `[u0, v0]`, the start displacement and speed. Both must be finite.
- `out` (`&mut [[T; 3]]`): A list of rows to fill. It needs at least as many rows as `p`. See the Errors line.

- **Result:** `()`. The function writes row `i` of `out` as `[u, v, a]` (length, length/time, length/time²) at time `i * dt`.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `dt` is not finite or not greater than 0. Or `p` is empty or has a value that is not finite. Or `u0` or `v0` is not finite. Or `out` has fewer rows than `p`. Correct the input that the error names.
  - `Error::Unstable { limit }`: `omega` times `dt` is 2 or more. `limit` is the largest allowed time step (exclusive). Use a `dt` that is smaller than `limit`.
- **Example:**

```rust
use ricemath_dynamics::{Error, Sdof, central_difference};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let mut out = [[0.0_f64; 3]; 5];
central_difference(&sys, 0.1, &p, [0.0, 0.0], &mut out)?;
for row in &out {
    println!("{:.4?}", row);
}
Ok::<(), Error<f64>>(())
```

```text
[0.0000, 0.0000, 0.0000]
[0.0000, 0.0476, 0.9524]
[0.0095, 0.1406, 0.9070]
[0.0281, 0.0908, -1.9026]
[0.0277, -0.1360, -2.6326]
```

- **Method:** It uses the explicit central difference formulas.

### `response_spectrum`

- **In plain words:** Tells you how large a movement a ground record causes in systems of many different periods. Use it to see which systems an earthquake hits hardest.
- **Call:**

```text
pub fn response_spectrum<T: Float>(
    ag: &[T],
    dt: T,
    zeta: T,
    periods: &[T],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `ag` (`&[T]`; length/time²): The ground acceleration record, for example in m/s². It must not be empty. Every value must be finite.
- `dt` (`T`; time): Time step of the record, in time units. It must be finite and greater than 0.
- `zeta` (`T`; none): Damping ratio, no unit. It must be finite and 0 or more.
- `periods` (`&[T]`; time): The natural periods to check, in the time unit of `dt`. The list must not be empty. Each period must be finite and greater than 0.
- `out` (`&mut [[T; 3]]`): A list of rows to fill. It needs at least one row for each period. See the Errors line.

- **Result:** `()`. The function writes row `j` of `out` as `[SD, PSV, PSA]` for `periods[j]`: largest displacement (length), pseudo speed (length/time) and pseudo acceleration (length/time²).
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `ag` is empty or has a value that is not finite. Or `dt` is not finite or not greater than 0. Or `zeta` is not finite or is less than 0. Or `periods` is empty or has a period that is not finite or not greater than 0. Or `out` has fewer rows than `periods`. Or a period makes `omega` too large for the number type. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, response_spectrum};
let ag = [0.0_f64, 0.2, -0.1, 0.0];
let periods = [0.2, 1.0, 2.0];
let mut out = [[0.0; 3]; 3];
response_spectrum(&ag, 0.01, 0.05, &periods, &mut out)?;
for row in &out {
    println!("{:.6?}", row);
}
Ok::<(), Error<f64>>(())
```

```text
[0.000026, 0.000828, 0.026008]
[0.000030, 0.000186, 0.001171]
[0.000030, 0.000094, 0.000295]
```

- **Method:** For each period it makes a system and takes the largest displacement from `piecewise_peak` under the load `-ag`.

### `rayleigh_coefficients`

- **In plain words:** Tells you the two numbers that make damping from the mass and the stiffness, so that two chosen frequencies get the damping that you want. Use it to set up a damping model for a many-mass system.
- **Call:**

```text
pub fn rayleigh_coefficients<T: Float>(
    omega_i: T,
    omega_j: T,
    zeta_i: T,
    zeta_j: T,
) -> Result<[T; 2], Error<T>>
```

- **Inputs:**

- `omega_i` (`T`; rad/time): Two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `omega_j` (`T`; rad/time): Two natural frequencies, in radians per unit time. Both must be finite and greater than 0. They must be different.
- `zeta_i` (`T`; none): The wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.
- `zeta_j` (`T`; none): The wanted damping ratios at those frequencies, no unit. Both must be finite and 0 or more.

- **Result:** `[T; 2]` = `[a0, a1]`: the mass part (1/time) and the stiffness part (time). Both can be negative.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: a frequency is not finite or not greater than 0. Or the two frequencies are equal. Or a damping ratio is not finite or is less than 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, rayleigh_coefficients};
let [a0, a1] = rayleigh_coefficients(5.0_f64, 20.0, 0.05, 0.05)?;
println!("{:.5} {:.5}", a0, a1);
Ok::<(), Error<f64>>(())
```

```text
0.40000 0.00400
```

- **Method:** It solves two equations of the Rayleigh damping formula for the two numbers.

### `rayleigh_ratio`

- **In plain words:** Tells you the damping ratio that Rayleigh damping gives at one frequency. Use it to check how the damping changes with frequency.
- **Call:**

```text
pub fn rayleigh_ratio<T: Float>(
    a0: T,
    a1: T,
    omega: T,
) -> Result<T, Error<T>>
```

- **Inputs:**

- `a0` (`T`; 1/time): The part of the mass, in 1/time. It must be finite.
- `a1` (`T`; time): The part of the stiffness, in time. It must be finite.
- `omega` (`T`; rad/time): The frequency, in radians per unit time. It must be finite and greater than 0.

- **Result:** `T`; the damping ratio, no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `a0` or `a1` is not finite, or `omega` is not finite or not greater than 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, rayleigh_ratio};
let zeta = rayleigh_ratio(0.4_f64, 0.002, 10.0)?;
println!("{:.4}", zeta);
Ok::<(), Error<f64>>(())
```

```text
0.0300
```

- **Method:** It computes `a0` over twice `omega`, plus `a1` times `omega` over 2.

### `zeta_from_decay`

- **In plain words:** Tells you the damping ratio of a system from a measurement of its free shake. Use it when you hit a structure, record how the shaking dies out and want its damping.
- **Call:**

```text
pub fn zeta_from_decay<T: Float>(
    u_first: T,
    u_last: T,
    cycles: u32,
) -> Result<T, Error<T>>
```

- **Inputs:**

- `u_first` (`T`; any (same as `u_last`)): A peak at the start, in any unit. It must be finite and greater than 0.
- `u_last` (`T`; same as `u_first`): A later peak, in the same unit. It must be greater than 0 and not larger than `u_first`.
- `cycles` (`u32`; count): The number of full cycles between the two peaks, as a whole number of 1 or more. See the Errors line.

- **Result:** `T`; the damping ratio, no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: a peak is not finite or not greater than 0. Or `u_last` is larger than `u_first`. Or `cycles` is 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, zeta_from_decay};
let zeta = zeta_from_decay(1.0_f64, 0.5, 5)?;
println!("{:.5}", zeta);
Ok::<(), Error<f64>>(())
```

```text
0.02206
```

- **Method:** It takes the logarithmic decrement of the two peaks and converts it to the exact damping ratio.

### `zeta_from_half_power`

- **In plain words:** Tells you the damping ratio of a system from a measured resonance curve. Use it when you shake a structure at many frequencies and read two frequencies from the peak.
- **Call:**

```text
pub fn zeta_from_half_power<T: Float>(
    f1: T,
    f2: T,
) -> Result<T, Error<T>>
```

- **Inputs:**

- `f1` (`T`; frequency (Hz or rad/time)): The lower frequency, where the shaking is the peak divided by the square root of 2. It must be finite and greater than 0.
- `f2` (`T`; same as `f1`): The upper frequency, in the same unit as `f1` (hertz or radians per second). It must be finite and greater than `f1`.

- **Result:** `T`; the damping ratio, no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: a frequency is not finite or not greater than 0, or `f2` is not greater than `f1`. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, zeta_from_half_power};
let zeta = zeta_from_half_power(9.5_f64, 10.5)?;
println!("{:.5}", zeta);
Ok::<(), Error<f64>>(())
```

```text
0.04969
```

- **Method:** It uses the exact relation between the half-power frequencies and the damping ratio.

### `modes_work_len`

- **In plain words:** Tells you how much work memory `modes` needs. Use it to make the work list the right size before you call `modes`.
- **Call:**

```text
pub const fn modes_work_len(n: usize) -> usize
```

- **Inputs:**

- `n` (`usize`; count): The number of masses (the order of the matrices). It must be 1 or more, and the result must fit in a `usize`.

- **Result:** `usize`; the number of scalars that `work` needs: 3 times `n` times `n`.
- **Errors:**
  - None. This function never returns an error.
- **Example:**

```rust
use ricemath_dynamics::{Error, modes_work_len};
let len = modes_work_len(2);
println!("{}", len);
Ok::<(), Error<f64>>(())
```

```text
12
```

- **Method:** It multiplies 3 by `n` by `n`.

### `modes`

- **In plain words:** Tells you the natural frequencies and the shake patterns of a system with many masses. Use it when you have a mass matrix and a stiffness matrix and you want to know how the system shakes by itself.
- **Call:**

```text
pub fn modes<T: Float>(
    k: &[T],
    m: &[T],
    n: usize,
    omega2: &mut [T],
    phi: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>>
```

- **Inputs:**

- `k` (`&[T]`; force/length): The stiffness matrix, `n` by `n`, row by row, force per length. It must be symmetric and finite.
- `m` (`&[T]`; mass): The mass matrix, `n` by `n`, row by row, in mass units. It must be symmetric, finite and positive definite (a real physical mass matrix is).
- `n` (`usize`; count): The number of masses. It must be 1 or more.
- `omega2` (`&mut [T]`; rad²/time²): A list of `n` places for the squares of the natural frequencies, in (radians per unit time) squared. See the Errors line.
- `phi` (`&mut [T]`; 1/sqrt(mass)): A list of `n` times `n` places for the mode shapes. Entry `j` times `n` plus `i` is the part `i` of mode `j`. See the Errors line.
- `work` (`&mut [T]`): A list with at least `modes_work_len(n)` places. See the Errors line.

- **Result:** `()`. The function fills `omega2` (squares of the natural frequencies, rad² per time², smallest first) and `phi` (mass-normalized mode shapes, 1/sqrt(mass); entry `j * n + i` is part `i` of mode `j`).
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `n` is 0 or too large. Or a matrix is too short, not finite or not symmetric. Correct the input that the error names.
  - `Error::NotPositiveDefinite { column }`: `m` has a pivot that is not positive at column `column` (counted from 0). Give a real mass matrix.
  - `Error::NotConverged { sweeps }`: the Jacobi method did not settle within 30 sweeps. Check that `k` and `m` are symmetric and well scaled.
- **Example:**

```rust
use ricemath_dynamics::{Error, modes};
let k = [1200.0_f64, -400.0, -400.0, 400.0];
let m = [2.0_f64, 0.0, 0.0, 1.0];
let mut omega2 = [0.0; 2];
let mut phi = [0.0; 4];
let mut work = [0.0; 12];
modes(&k, &m, 2, &mut omega2, &mut phi, &mut work)?;
println!("{:.4?}", omega2);
println!("{:.4?}", phi);
Ok::<(), Error<f64>>(())
```

```text
[200.0000, 800.0000]
[0.4082, 0.8165, 0.5774, -0.5774]
```

- **Method:** It splits `m` with a Cholesky split and then finds the modes with the cyclic Jacobi method.

### `participation`

- **In plain words:** Tells you how strongly one mode takes part in a ground movement, and how much mass that mode moves. Use it to see which modes matter for an earthquake.
- **Call:**

```text
pub fn participation<T: Float>(
    m: &[T],
    n: usize,
    phi: &[T],
    iota: &[T],
) -> Result<[T; 2], Error<T>>
```

- **Inputs:**

- `m` (`&[T]`; mass): The mass matrix, `n` by `n`, in mass units. All entries must be finite. See the Errors line.
- `n` (`usize`; count): The number of masses. It must be 1 or more.
- `phi` (`&[T]` (`&mut [T]` in `modes`); mode-shape unit): One mode shape of `n` finite values. See the Errors line.
- `iota` (`&[T]`; none): The influence vector of `n` finite values (1 for each mass that moves with the ground). See the Errors line.

- **Result:** `[T; 2]` = `[gamma, m_eff]`: the participation factor (1/mode-shape unit; kg^1/2 for mass-normalized modes) and the effective modal mass (mass units).
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `n` is 0. Or a list is too short or has a value that is not finite. Or the modal mass of `phi` is not greater than 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, participation};
let m = [2.0_f64, 0.0, 0.0, 1.0];
let phi = [0.3, 0.6];
let iota = [1.0, 1.0];
let [gamma, m_eff] = participation(&m, 2, &phi, &iota)?;
println!("{:.4} {:.4}", gamma, m_eff);
Ok::<(), Error<f64>>(())
```

```text
2.2222 2.6667
```

- **Method:** It divides `phi` times `m` times `iota` by `phi` times `m` times `phi`.

### `srss`

- **In plain words:** Adds the largest values of several modes into one value, when the mode frequencies are far from each other. Use it for a quick combination of peak modal results.
- **Call:**

```text
pub fn srss<T: Float>(r: &[T]) -> Result<T, Error<T>>
```

- **Inputs:**

- `r` (`&[T]`; one response unit): The peak value of each mode, all in one unit. The list must not be empty. Every value must be finite. A value can be negative.

- **Result:** `T`; the combined value, in the unit of `r`. It is 0 or more.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `r` is empty or has a value that is not finite. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, srss};
let total = srss(&[3.0_f64, 4.0])?;
println!("{:.4}", total);
Ok::<(), Error<f64>>(())
```

```text
5.0000
```

- **Method:** It takes the square root of the sum of the squares, and it scales first so that large and small values do not overflow.

### `cqc_correlation`

- **In plain words:** Tells you how strongly two modes work together. Use it to see if two modes are close enough that SRSS is not good.
- **Call:**

```text
pub fn cqc_correlation<T: Float>(
    beta: T,
    zeta: T,
) -> Result<T, Error<T>>
```

- **Inputs:**

- `beta` (`T`; none): The frequency of one mode divided by the frequency of the other, no unit. It must be finite and greater than 0.
- `zeta` (`T`; none): The damping ratio of both modes, no unit. It must be finite and greater than 0.

- **Result:** `T`; the correlation, no unit, between 0 and 1. It is 1 when `beta` is 1.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `beta` or `zeta` is not finite or not greater than 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, cqc_correlation};
let rho = cqc_correlation(0.95_f64, 0.05)?;
println!("{:.4}", rho);
Ok::<(), Error<f64>>(())
```

```text
0.7914
```

- **Method:** It uses the closed-form CQC formula for equal damping.

### `cqc`

- **In plain words:** Adds the largest values of several modes into one value, also when some mode frequencies are close. Use it when SRSS can be wrong because modes are near each other.
- **Call:**

```text
pub fn cqc<T: Float>(
    r: &[T],
    omega: &[T],
    zeta: T,
) -> Result<T, Error<T>>
```

- **Inputs:**

- `r` (`&[T]`; one response unit): The peak value of each mode, all in one unit. The list must not be empty. Every value must be finite.
- `omega` (`&[T]`; rad/time): The natural frequency of each mode, in the same order as `r`. It has the same length as `r`. Each value must be finite and greater than 0. Give `omega`, not `omega` squared.
- `zeta` (`T`; none): One damping ratio for all modes, no unit. It must be finite and greater than 0.

- **Result:** `T`; the combined value, in the unit of `r`. It is 0 or more.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: `r` is empty or has a value that is not finite. Or `omega` has another length than `r`, or a value that is not finite or not greater than 0. Or `zeta` is not finite or not greater than 0. Correct the input that the error names.
- **Example:**

```rust
use ricemath_dynamics::{Error, cqc};
let total = cqc(&[3.0_f64, 4.0], &[10.0, 10.5], 0.05)?;
println!("{:.4}", total);
Ok::<(), Error<f64>>(())
```

```text
6.6617
```

- **Method:** It sums the products of the peaks and the correlations of all pairs of modes, and then takes the square root.

### More functions in the modules

The crate has more public functions outside the crate root. Each has rustdoc with units, range and an example, at https://docs.rs/ricemath-dynamics.

- Pulses: `half_sine_pulse_response`, `triangular_pulse_response`.
- Damping matrices: `rayleigh_damping_matrix`, `modal_damping_matrix`, `modal_damping_ratios`.
- MDOF time stepping and modal history: `newmark_mdof` (with `newmark_mdof_work_len`), `modal_time_history`, `modal_force_frf`, `modal_ground_frf`.
- Nonlinear SDOF and energy: `newmark_bilinear`, `energy_history`, `input_energy_spectrum`.
- Spectra: `spectrum::response_spectrum_total` (total acceleration), `ductility_demand`, `yield_strength_for_ductility`, `constant_ductility_spectrum` (inelastic).

Spectra and `piecewise_peak` use peaks at sample times only. They do not search for extrema between samples.
`response_spectrum` is elastic and gives pseudo-acceleration. It does not give total acceleration or design-code spectra.
The [guide index](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/index.md) maps common questions to pages:

- [Compute free vibration of a damped SDOF system](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/free-vibration-of-damped-sdof.md): displacement, velocity, and acceleration for every damping ratio.
- [Compute harmonic response and resonance](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/harmonic-response-and-resonance.md): amplification, phase lag, and transmissibility.
- [Compute step, pulse, and ramp response](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/step-pulse-and-ramp-response.md): closed-form Duhamel responses from rest.
- [Compute time histories from sampled loads](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/time-history-from-sampled-loads.md): Newmark-beta, central difference, and piecewise exact integration.
- [Compute an elastic earthquake response spectrum](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/elastic-earthquake-response-spectrum.md): spectral displacement (SD), pseudo-velocity (PSV), and pseudo-acceleration (PSA).
- [Estimate damping and fit Rayleigh coefficients](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/damping-estimates-and-rayleigh-coefficients.md): free decay, half-power frequencies, and Rayleigh damping.
- [Compute natural modes and combine modal peaks](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/natural-modes-and-modal-combination.md): Cholesky and cyclic Jacobi, participation factors, SRSS, and Der Kiureghian CQC.

## Errors

Fallible calls return `Result<_, Error<T>>`. The enum is non-exhaustive; include a fallback arm when you match it.

- `InvalidInput { name, reason }`: a value is not finite or is outside its range, a required record is empty, or a slice is too short. The checks follow the order of the arguments. The first failure names the input.
- `Unstable { limit }`: `central_difference` rejects `dt >= 2 / omega`. `limit` is the exclusive time-step limit in your time unit.
- `NotPositiveDefinite { column }`: `modes` finds a mass-matrix pivot that is not positive. Columns count from zero.
- `NotConverged { sweeps }`: `modes` does not settle within its limit of 30 sweeps.

Input rules for all functions:

- Frequencies, periods, mass, stiffness, time steps and pulse durations must be finite and positive.
- Damping ratios must be finite and 0 or more. `resonance_peak`, `cqc_correlation` and `cqc` need a damping ratio above 0.
- Time must be 0 or more. Undamped harmonic resonance (`zeta = 0`, `r = 1`) returns `InvalidInput`.
- Newmark `gamma` and `beta` must be positive. Rayleigh coefficients can be negative but must be finite.
- Decay needs `0 < u_last <= u_first` and at least one cycle. Half-power frequencies need `0 < f1 < f2`.
- For time histories, give at least as many output rows as load samples, and a finite start displacement and speed.
- For `modes`, give symmetric matrices and a positive-definite mass matrix, with output and work slices of the sizes in the `modes` section.
- Each public item has rustdoc with its full argument checks.

## Number types

Each function `name` takes `f64`; `name_f32` takes `f32` and rounds the result one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. For example, a zero input gives `rayleigh_ratio(0.0, 0.0, 1.0) -> 0.0`, `rayleigh_ratio_f32(0.0_f32, 0.0, 1.0) -> 0.0_f32`, and the measured form gives `rayleigh_ratio_u(exact(0.0), exact(0.0), exact(1.0)) -> 0.0 ± 0.0`. The ratio result is exact when the listed formula uses only exact arithmetic and the result fits; otherwise it is rounded once. A 64-bit integer that `f64` cannot hold is an error, not a rounded input. The full list is [docs/number-forms.tsv](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/number-forms.tsv).

Choose `f32` or `f64` with a type annotation such as `0.05_f32` or `0.05_f64`. Results have the same type.
The `Float` trait is sealed: only `f32` and `f64` implement it.
The library allocates nothing. You supply output and work slices. Transcendental functions use `libm` through `Float`, so results have the same bits on every platform. The crate also depends on `ricemath-core` for shared measured and uncertain number types.
Matrices use row-major storage. Modes satisfy `phiᵀ M phi = 1`, and `participation` takes one mode at a time.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json) lists what was compared.
It has test cases for `f32` and `f64`. Some of them check that the right error is reported.
The report has each function that has reference values. A function with no reference values is not in it: it is checked by other tests.

- Each result was compared with a reference value that mpmath computed at 60 digits. The input was first rounded to the tested type.
- For many cases, the result was also compared with scipy and numpy in `f64`. This is a coarse check.
- The report gives `worst` for each function: the error divided by (machine epsilon times the scale of the result). It is not a relative error.
- The largest `worst` for each function is in the report. It is the number to compare with the bound of the test case.
- Each test case has its own bound, `|y - o| <= k * eps * scale`, and the tests require every result to stay within it.

These are measurements of the tested cases. They are not accuracy guarantees for every input.

## Sources

The methods are the standard methods of structural dynamics. The Rust code was written new from the mathematics. No code of another program was ported.
These books and papers name the methods. The authors did not read their text for this crate (`read: none`).

- A. K. Chopra, *Dynamics of Structures*: SDOF response, damping, spectra and modal methods.
- R. W. Clough and J. Penzien, *Dynamics of Structures*: free vibration.
- N. M. Newmark, *A method of computation for structural dynamics* (1959): Newmark-beta integration.
- N. C. Nigam and P. C. Jennings, *Calculation of response spectra from strong-motion earthquake records* (1969): piecewise exact response and spectra.
- A. Der Kiureghian, *A response spectrum method for random vibration analysis of MDF systems* (1981): CQC correlation.
- G. H. Golub and C. F. Van Loan, *Matrix Computations*: Cholesky and cyclic Jacobi.

The programs mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 gave reference values only. Their source was not read.
[PROVENANCE.md](https://github.com/ricemath/ricemath-dynamics/blob/main/PROVENANCE.md) has the full citation table with its Read column. [NOTICE](https://github.com/ricemath/ricemath-dynamics/blob/main/NOTICE) has the roles and licences.

## Numbers with an uncertainty
The `Measured` type is shared by the ricemath libraries: it is the type of the `ricemath-core` crate, so a measured value of this library goes into another ricemath library with no conversion. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.

You can skip this section. Every call above works without it. If an input is a measured number with a standard deviation, a `_u` function takes one `Measured` (value, `std_dev`) for each input and gives each result with a `std_dev`. The value has the same bits as the plain value.

```rust
use ricemath_dynamics::harmonic::resonance_peak_u;
use ricemath_dynamics::uncertain::{Measured, UncertainError};
use ricemath_dynamics::resonance_peak;

fn main() -> Result<(), UncertainError<f64>> {
    let [ratio, _] = resonance_peak(0.05_f64)?;
    let peak = resonance_peak_u(Measured::new(0.05_f64, 0.002)?)?;
    println!("plain: ratio = {:.4}", ratio);
    if let Ok(r) = peak.ratio {
        println!("uncertain: {:.4} +/- {:.4}", r.value, r.std_dev);
    }
    Ok(())
}
```

```text
plain: ratio = 0.9975
uncertain: 0.9975 +/- 0.0002
```

The [guide](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/guide/numbers-with-an-uncertainty.md) has warnings, corners, unavailable outputs and correlated inputs.

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-dynamics/blob/main/CHANGELOG.md) has the full list for all languages.

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch` with `rayleigh_ratio_batch` and `cqc_correlation_batch`. Each one runs its function for many inputs in one call. Each result has the same bits as one call of the function. `batch_kernel` tells you which kernel runs.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-08)

- The README of the crate now explains the library for users.

### Rust 0.1.0 (2026-12-07)

- First release of the Rust crate `ricemath-dynamics` on crates.io.
- Shared types: the `Float` trait for f32 and f64, the `Error` type and the `Sdof` one-mass system, with functions to make it from a frequency, a period, or mass and stiffness.
- Free vibration for every damping ratio, harmonic amplification and resonance peak, and responses from rest to a step, a rectangular pulse and a ramp.
- Step-by-step responses: Newmark-beta (average and linear acceleration), central difference with its stability check, and the exact response to a load that is a straight line between samples, with its peak displacement.
- Elastic response spectra: spectral displacement, pseudo speed and pseudo acceleration.
- Rayleigh damping numbers and ratios, and damping estimates from a free decay or from half-power frequencies.
- Modes of a many-mass system with memory that you provide, mass normalization, participation factors, effective modal masses, and SRSS and CQC combination.
- The library does not allocate memory and has no unsafe code. It works without the standard library (`no_std`). Its only dependency is `libm`.
- A [validation report](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/validation-report.json) lists the measured errors of the functions.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-dynamics/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
