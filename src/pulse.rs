//! Response of a damped SDOF system from rest to a unit step force, a rectangular pulse and a
//! ramp to a constant force (per unit static deflection).
//!
//! Closed forms built on the free vibration, with fixture replay and properties in
//! `tests/pulse.rs`; formulas and validation routes are specified in `spec/pulse.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn step_response<T: Float>(sys: &Sdof<T>, t: T) -> Result<[T; 2], Error<T>>
//! pub fn rectangular_pulse_response<T: Float>(sys: &Sdof<T>, td: T, t: T) -> Result<[T; 2], Error<T>>
//! pub fn ramp_step_response<T: Float>(sys: &Sdof<T>, tr: T, t: T) -> Result<[T; 2], Error<T>>
//! ```
//!
//! Each function gives `[u, v]` at time `t` from rest, with `u` in units of the static
//! deflection `p0 / k` (the load per unit mass is `omega^2` times the shape). Write each one
//! with `crate::free::free_response` (seed; it covers every `zeta`):
//!
//! ```text
//! step_response:  f = free_response(sys, -1, 0, t);  [1 + f.u, f.v]
//! rectangular_pulse_response:  t <= td: step_response(sys, t)
//!     else: (u1, v1) = step_response(sys, td); f = free_response(sys, u1, v1, t - td); [f.u, f.v]
//! ramp_step_response:  t <= tr: f = free_response(sys, 2 * zeta / (omega * tr), -(1 / tr), t)
//!         [(t - 2 * zeta / omega) / tr + f.u, 1 / tr + f.v]
//!     else: (u1, v1) = ramp_step_response(sys, tr, tr); f = free_response(sys, u1 - 1, v1, t - tr)
//!         [1 + f.u, f.v]
//! ```
//!
//! Inputs, in this order: `td` or `tr` finite and > 0 (`InvalidInput` `"td"` / `"tr"`); `t`
//! finite and >= 0 (`"t"`).
//!
//! Fixture rows: `args` = `omega,zeta,t` (step), `omega,zeta,td,t`, `omega,zeta,tr,t`; `index`
//! 0 (u) and 1 (v).
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.

use crate::error::{Error, check_nonnegative, check_positive};
use crate::float::Float;
use crate::free::free_response;
use crate::harmonic::harmonic_response;
use crate::system::Sdof;

/// Response `[u, v]` from rest to a unit step, per unit static deflection.
/// Use it to see how a system moves from rest when a load starts at once and then stays, like a
/// weight put on a spring.
///
/// With `[uf, vf, _] = free_response(sys, -1, 0, t)`, the response is
/// `[1 + uf, vf]`. Time `t` must be finite and nonnegative.
///
/// # Usage
///
/// Use it for a load applied suddenly at `t = 0` and then held. For a load that ends use
/// [`rectangular_pulse_response`]; for one that rises over a time use [`ramp_step_response`].
/// `t` is finite and >= 0, in the time unit of `sys.omega`; any valid `zeta` works.
/// The result is per unit static deflection: for a load `p0` on a spring `k`, multiply
/// `u` and `v` by `p0 / k`. Common mistake: using `u` as a length without that factor.
///
/// # Errors
///
/// `InvalidInput` `"t"` when `t` is not finite and >= 0, or when the free response is not
/// finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, step_response};
/// let sys = Sdof::new(2.0_f64, 0.0)?;
/// // An undamped system overshoots to twice the static deflection after half a period.
/// let [u, v] = step_response(&sys, core::f64::consts::PI / 2.0)?;
/// assert!((u - 2.0).abs() < 1e-14 && v.abs() < 1e-14);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Give it a system from [`Sdof::new`](crate::Sdof::new). If the load stops after a time, use
/// [`rectangular_pulse_response`]; if it grows slowly, use
/// [`ramp_step_response`]; for a measured load use
/// [`piecewise_exact`](crate::piecewise_exact). The load is a [step
/// function](https://en.wikipedia.org/wiki/Heaviside_step_function).
///
/// # See also
///
/// - [`rectangular_pulse_response`]: the step load removed at `td`.
/// - [`ramp_step_response`]: the load rises linearly instead of jumping.
/// - [`crate::free_response`]: no load, from an initial state.
/// - [`crate::piecewise_exact`]: any sampled load, linear between samples.
///
/// # Units and range
/// Units: `t` time; the result `[u/ust, v/ust]` is dimensionless and 1/time (per unit static
/// deflection `ust`). Range: `t` finite and >= 0.
pub fn step_response<T: Float>(sys: &Sdof<T>, t: T) -> Result<[T; 2], Error<T>> {
    check_nonnegative("t", t)?;
    let [u, v, _] = free_response(sys, -T::ONE, T::ZERO, t)?;
    Ok([T::ONE + u, v])
}

/// Response `[u, v]` from rest to a rectangular pulse of duration `td`.
/// Use it to see how a system moves when a constant load acts for a short time and then stops,
/// like a knock or a blast of known length.
///
/// The response equals `step_response(sys, t)` for `t <= td`; afterward it is
/// the free vibration from the step state at `td`, evaluated at `t - td`.
/// Displacement is per unit static deflection. Duration `td` must be finite and
/// positive, and time `t` must be finite and nonnegative.
///
/// # Usage
///
/// Use it for a constant load applied from `t = 0` to `td`. For a load that stays use
/// [`step_response`]; for a gradual rise use [`ramp_step_response`].
/// `td` is finite and > 0; `t` is finite and >= 0; both are in the time unit of
/// `sys.omega`. Multiply `u` and `v` by `p0 / k` for a load `p0` on a spring `k`.
/// Common mistakes: swapping `td` and `t`, and measuring `t` from the end of the pulse.
///
/// # Errors
///
/// `InvalidInput` `"td"` when `td` is not finite and > 0, then `"t"` when `t` is not finite
/// and >= 0. `"u0"`, `"v0"` or `"t"` when a state of the step or free response is not finite
/// in the type.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, rectangular_pulse_response};
/// let sys = Sdof::new(2.0_f64, 0.0)?;
/// // A pulse lasting one undamped period leaves the system at rest.
/// let [u, v] = rectangular_pulse_response(&sys, core::f64::consts::PI, 4.0)?;
/// assert!(u.abs() < 1e-14 && v.abs() < 1e-14);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Before `td` it equals [`step_response`]; after `td` it follows
/// [`free_response`] from the state at `td`. For a load that grows slowly
/// use [`ramp_step_response`]; for any shape use
/// [`piecewise_exact`](crate::piecewise_exact). The load is a [rectangular
/// function](https://en.wikipedia.org/wiki/Rectangular_function).
///
/// # See also
///
/// - [`step_response`]: the same load never removed.
/// - [`ramp_step_response`]: a load that rises linearly and stays.
/// - [`crate::free_response`]: the motion after the pulse, from any state.
/// - [`crate::piecewise_exact`]: any sampled load, linear between samples.
///
/// # Units and range
/// Units: `td`, `t` time; the result `[u/ust, v/ust]` is dimensionless and 1/time (per unit
/// static deflection `ust`). Range: `td` finite and > 0; `t` finite and >= 0.
pub fn rectangular_pulse_response<T: Float>(
    sys: &Sdof<T>,
    td: T,
    t: T,
) -> Result<[T; 2], Error<T>> {
    check_positive("td", td)?;
    check_nonnegative("t", t)?;
    if t <= td {
        return step_response(sys, t);
    }
    let [u1, v1] = step_response(sys, td)?;
    let [u, v, _] = free_response(sys, u1, v1, t - td)?;
    Ok([u, v])
}

/// Response `[u, v]` from rest to a ramp reaching a constant unit load at `tr`.
/// Use it to see how a system moves when a load grows in a straight line for a rise time and
/// then stays.
///
/// For `t <= tr`, add `[(t - 2 zeta / omega) / tr, 1 / tr]` to the free
/// response from `[2 zeta / (omega tr), -1 / tr]`. After `tr`, use
/// `[1 + uf, vf]`, where the free response starts from `[u(tr) - 1, v(tr)]`
/// and runs for `t - tr`. Displacement is per unit static deflection.
/// Duration `tr` must be finite and positive; time `t` finite and nonnegative.
///
/// # Usage
///
/// Use it for a load that rises linearly over `tr` and then stays. For a sudden load use
/// [`step_response`]; for a load that ends use [`rectangular_pulse_response`].
/// `tr` is finite and > 0; `t` is finite and >= 0; both are in the time unit of
/// `sys.omega`. Multiply `u` and `v` by `p0 / k` for a final load `p0` on a spring `k`.
/// Common mistakes: passing a load rate as `tr`, and `tr = 0` (use [`step_response`]).
///
/// # Errors
///
/// `InvalidInput` `"tr"` when `tr` is not finite and > 0, then `"t"` when `t` is not finite
/// and >= 0. `"u0"` or `"v0"` when an internal free-vibration state (for example `-1 / tr`)
/// is not finite in the type, and `"t"` when the free response is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, ramp_step_response};
/// let sys = Sdof::new(2.0_f64, 0.0)?;
/// // A rise time of one undamped period ends at the static deflection, at rest.
/// let tr = core::f64::consts::PI;
/// let [u, v] = ramp_step_response(&sys, tr, tr)?;
/// assert!((u - 1.0).abs() < 1e-14 && v.abs() < 1e-14);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Use [`step_response`] when the load arrives at once and
/// [`rectangular_pulse_response`] when it stops again. The
/// code builds on [`free_response`]. For a load of any shape use
/// [`piecewise_exact`](crate::piecewise_exact). See the [ramp
/// function](https://en.wikipedia.org/wiki/Ramp_function).
///
/// # See also
///
/// - [`step_response`]: the load applied at once.
/// - [`rectangular_pulse_response`]: a sudden load removed at `td`.
/// - [`crate::piecewise_exact`]: any sampled load, linear between samples.
///
/// # Units and range
/// Units: `tr`, `t` time; the result `[u/ust, v/ust]` is dimensionless and 1/time (per unit
/// static deflection `ust`). Range: `tr` finite and > 0; `t` finite and >= 0.
pub fn ramp_step_response<T: Float>(sys: &Sdof<T>, tr: T, t: T) -> Result<[T; 2], Error<T>> {
    check_positive("tr", tr)?;
    check_nonnegative("t", t)?;
    if t <= tr {
        let [u, v, _] =
            free_response(sys, T::TWO * sys.zeta / (sys.omega * tr), -(T::ONE / tr), t)?;
        return Ok([
            (t - T::TWO * sys.zeta / sys.omega) / tr + u,
            T::ONE / tr + v,
        ]);
    }
    let [u1, v1] = ramp_step_response(sys, tr, tr)?;
    let [u, v, _] = free_response(sys, u1 - T::ONE, v1, t - tr)?;
    Ok([T::ONE + u, v])
}

/// Forced state of the half-sine load `sin(pi t / td)` at `t <= td`, from rest.
fn half_sine_forced<T: Float>(sys: &Sdof<T>, td: T, t: T) -> Result<[T; 2], Error<T>> {
    let (w, om) = (T::PI / td, sys.omega);
    let r = w / om;
    if sys.zeta > T::ZERO {
        let [rd, phase, ..] = harmonic_response(sys.zeta, r)?;
        let [uf, vf, _] = free_response(sys, rd * phase.sin(), -(rd * w * phase.cos()), t)?;
        let arg = w * t - phase;
        return Ok([rd * arg.sin() + uf, rd * w * arg.cos() + vf]);
    }
    if r == T::ONE {
        let (s, c) = ((om * t).sin(), (om * t).cos());
        return Ok([(s - om * t * c) * T::HALF, om * om * t * s * T::HALF]);
    }
    let (a, b) = (om * (r + T::ONE) * T::HALF, om * (r - T::ONE) * T::HALF);
    let sb = (b * t).sin();
    let u = (T::TWO * (a * t).cos() * sb / (T::ONE - r) + (om * t).sin()) / (T::ONE + r);
    let v = T::TWO * r * om * (a * t).sin() * sb / ((r - T::ONE) * (T::ONE + r));
    Ok([u, v])
}

/// Response `[u, v]` from rest to a half-sine pulse `sin(pi t / td)` on `0 <= t <= td`.
///
/// Per unit static deflection. For `zeta > 0` the steady forced part from
/// [`crate::harmonic_response`] plus the free vibration that cancels its start; for `zeta = 0`
/// a form without cancellation near `r = 1`. After `td` the free vibration from the state at `td`.
///
/// # Usage
///
/// Use it for a shock shaped as one half sine wave. `td` is finite and > 0; `t` is finite and
/// >= 0; both are in the time unit of `sys.omega`. Multiply by `p0 / k` for a peak load `p0`.
///
/// # Errors
///
/// `InvalidInput` `"td"` when `td` is not finite and > 0, then `"t"` when `t` is not finite
/// and >= 0; other names when an internal state is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, pulse::half_sine_pulse_response};
/// let sys = Sdof::new(2.0_f64, 0.05)?;
/// let [u, v] = half_sine_pulse_response(&sys, 1.0, 0.0)?;
/// assert!(u.abs() < 1e-15 && v.abs() < 1e-15);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
///
/// - [`triangular_pulse_response`]: a symmetric triangular pulse.
/// - [`rectangular_pulse_response`]: a constant load that ends.
///
/// # Units and range
/// Units: `td`, `t` time; the result `[u/ust, v/ust]` is dimensionless and 1/time (per unit
/// static deflection `ust`). Range: `td` finite and > 0; `t` finite and >= 0.
pub fn half_sine_pulse_response<T: Float>(sys: &Sdof<T>, td: T, t: T) -> Result<[T; 2], Error<T>> {
    check_positive("td", td)?;
    check_nonnegative("t", t)?;
    let [u1, v1] = half_sine_forced(sys, td, t.min(td))?;
    if t <= td {
        return Ok([u1, v1]);
    }
    let [u, v, _] = free_response(sys, u1, v1, t - td)?;
    Ok([u, v])
}

/// Response `[u, v]` from rest to a symmetric triangular pulse, 0 to 1 at `td / 2`, 0 at `td`.
///
/// Per unit static deflection. Up to `td / 2` it is [`ramp_step_response`] with rise time
/// `td / 2`; then the falling load `1 + b s` (`b = -2 / td`, `s = t - td / 2`) adds the free
/// vibration of the mismatch at the peak; after `td` the free vibration from the state at `td`.
///
/// # Usage
///
/// Use it for a shock shaped as a symmetric triangle. `td` is finite and > 0; `t` is finite and
/// >= 0; both are in the time unit of `sys.omega`. Multiply by `p0 / k` for a peak load `p0`.
///
/// # Errors
///
/// `InvalidInput` `"td"` when `td` is not finite and > 0, then `"t"` when `t` is not finite
/// and >= 0; other names when an internal state is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, pulse::triangular_pulse_response};
/// let sys = Sdof::new(2.0_f64, 0.05)?;
/// let [u, v] = triangular_pulse_response(&sys, 1.0, 0.0)?;
/// assert!(u.abs() < 1e-15 && v.abs() < 1e-15);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
///
/// - [`half_sine_pulse_response`]: a half-sine pulse.
/// - [`ramp_step_response`]: the rising half, held.
///
/// # Units and range
/// Units: `td`, `t` time; the result `[u/ust, v/ust]` is dimensionless and 1/time (per unit
/// static deflection `ust`). Range: `td` finite and > 0; `t` finite and >= 0.
pub fn triangular_pulse_response<T: Float>(sys: &Sdof<T>, td: T, t: T) -> Result<[T; 2], Error<T>> {
    check_positive("td", td)?;
    check_nonnegative("t", t)?;
    let h = td * T::HALF;
    if t <= h {
        return ramp_step_response(sys, h, t);
    }
    let b = -(T::ONE / h);
    let k = T::TWO * sys.zeta * b / sys.omega;
    let [u1, v1] = ramp_step_response(sys, h, h)?;
    let s = t.min(td) - h;
    let [uf, vf, _] = free_response(sys, u1 - (T::ONE - k), v1 - b, s)?;
    let [u2, v2] = [T::ONE + b * s - k + uf, b + vf];
    if t <= td {
        return Ok([u2, v2]);
    }
    let [u, v, _] = free_response(sys, u2, v2, t - td)?;
    Ok([u, v])
}
