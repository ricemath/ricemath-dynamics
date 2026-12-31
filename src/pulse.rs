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

use crate::dual::{
    D, Kind, Seam, Sides, half_sine_d, inputs, ramp_d, rect_d, run, step_d, triangular_d,
};
use crate::error::{Error, check_nonnegative, check_positive, check_result};
use crate::float::Float;
use crate::free::free_response;
use crate::harmonic::harmonic_response;
use crate::system::Sdof;
use crate::uncertain::{
    Field, Measured, PropagatedMany, Unavailable, UncertainError, first, low, prepare, split, to64,
};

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
///
/// # References
///
/// - Method: `docs/methods/pulse.md#step_response`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/pulse.md#rectangular_pulse_response`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/pulse.md#ramp_step_response`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/pulse.md#half_sine_pulse_response`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn half_sine_pulse_response<T: Float>(sys: &Sdof<T>, td: T, t: T) -> Result<[T; 2], Error<T>> {
    check_positive("td", td)?;
    check_nonnegative("t", t)?;
    let [u1, v1] = half_sine_forced(sys, td, t.min(td))?;
    check_result("result", &[u1, v1])?;
    if t <= td {
        return Ok([u1, v1]);
    }
    let [u, v, _] = free_response(sys, u1, v1, t - td)?;
    check_result("result", &[u, v])?;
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
///
/// # References
///
/// - Method: `docs/methods/pulse.md#triangular_pulse_response`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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

/// The result of the `_u` forms of the pulse responses: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PulseResponseU<T> {
    /// The displacement.
    pub u: Field<T>,
    /// The velocity.
    pub v: Field<T>,
}

/// The warning, the seams and the pole of the half-sine pulse of the four-input responses.
fn pulse4<T: Float>(
    kind: Kind,
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError<T>> {
    let [vw, vz, vp, vt] = values;
    let sys = Sdof::new(vw, vz)?;
    let plain = match kind {
        Kind::Rectangular => rectangular_pulse_response(&sys, vp, vt),
        Kind::Ramp => ramp_step_response(&sys, vp, vt),
        Kind::HalfSine => half_sine_pulse_response(&sys, vp, vt),
        Kind::Triangular => triangular_pulse_response(&sys, vp, vt),
    }?;
    let pname = if matches!(kind, Kind::Ramp) {
        "tr"
    } else {
        "td"
    };
    let (u, rm) = prepare(&std_dev, &["omega", "zeta", pname, "t"], corr)?;
    let x = inputs(to64(&values));
    let [w, _, p, t] = x;
    let [xw, xz, xp, xt] = to64(&values);
    let [sw, sz, sp, st] = u;
    let warn = first([
        low("omega", xw, sw, 0.0, true),
        low("zeta", xz, sz, 0.0, false),
        low(pname, xp, sp, 0.0, true),
        low("t", xt, st, 0.0, false),
    ]);
    if matches!(kind, Kind::HalfSine) {
        let r = D::c(core::f64::consts::PI) / p / w;
        let sr = crate::uncertain::variance(&r.g, &u, rm.as_ref())
            .max(0.0)
            .sqrt();
        let at_pole = (r.v - 1.0).abs() <= 2.0 * sr;
        if (xz == 0.0 && (r.v - 1.0).abs() < 1e-12)
            || ((sz > 0.0 || sr > 0.0) && xz <= 2.0 * sz && at_pole)
        {
            return Err(UncertainError::Unavailable(Unavailable {
                reason: "zeta is within 2 std_dev of 0 and the frequency ratio within 2 std_dev of 1: the slope has no single value",
            }));
        }
    }
    let seam = |q: D<4>, thr: f64| Some(Seam { q, thr, name: "t" });
    let half = D::c(0.5);
    let seams = match kind {
        Kind::Triangular => [seam(t - p * half, p.v * 0.5), seam(t - p, p.v)],
        _ => [seam(t - p, p.v), None],
    };
    run(x, plain, (&u, &rm), 3, seams, warn, |x, sd: Sides| {
        let [w, z, p, t] = *x;
        match kind {
            Kind::Rectangular => rect_d(w, z, p, t, sd),
            Kind::Ramp => ramp_d(w, z, p, t, sd.a),
            Kind::HalfSine => half_sine_d(w, z, p, t, sd),
            Kind::Triangular => triangular_d(w, z, p, t, sd),
        }
    })
}

/// The `_propagate` form of [`step_response_u`]: the standard deviation and the gradient of each output.
///
/// The inputs are `omega`, `zeta` and `t` in this order. There is no seam.
///
/// # Usage
///
/// Use it with arrays of values and standard deviations and an optional correlation matrix. The
/// gradient holds the derivative of each output with respect to each input, also of an exact one.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::step_response_propagate;
/// let p = step_response_propagate([6.0_f64, 0.05, 0.5], [0.0; 3], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`step_response_u`].
///
/// # See also
///
/// - [`step_response`]: the plain call.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when an input with a range
/// is within 2 standard deviations of its limit.
///
/// # References
///
/// - Same as `step_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn step_response_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<PropagatedMany<T, 3, 2>, UncertainError<T>> {
    let [vw, vz, vt] = values;
    let plain = step_response(&Sdof::new(vw, vz)?, vt)?;
    let (u, rm) = prepare(&std_dev, &["omega", "zeta", "t"], corr)?;
    let x = inputs(to64(&values));
    let [xw, xz, xt] = to64(&values);
    let [sw, sz, st] = u;
    let warn = first([
        low("omega", xw, sw, 0.0, true),
        low("zeta", xz, sz, 0.0, false),
        low("t", xt, st, 0.0, false),
    ]);
    run(x, plain, (&u, &rm), 2, [None, None], warn, |x, _| {
        let [w, z, t] = *x;
        step_d(w, z, t)
    })
}

/// [`step_response`] for measured numbers: `omega`, `zeta` and `t`, each with a standard deviation.
///
/// # Usage
///
/// Use it when an input has an uncertainty. For no uncertainty use [`step_response`].
///
/// # Errors
///
/// As [`step_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::step_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = step_response_u(m(6.0_f64, 0.1), m(0.05, 0.005), m(0.5, 0.01)).unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`step_response`], each with a standard deviation.
///
/// # See also
///
/// - [`step_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `step_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn step_response_u<T: Float>(
    omega: Measured<T>,
    zeta: Measured<T>,
    t: Measured<T>,
) -> Result<PulseResponseU<T>, UncertainError<T>> {
    let (v, s) = split([omega, zeta, t]);
    let [u, v] = step_response_propagate(v, s, None)?.outputs;
    Ok(PulseResponseU { u, v })
}

/// The `_propagate` form of [`rectangular_pulse_response_u`]: the standard deviation and the gradient of each output.
///
/// The inputs are `omega`, `zeta`, `td` and `t` in this order. A corner at `t = td`.
///
/// # Usage
///
/// Use it with arrays of values and standard deviations and an optional correlation matrix. The
/// gradient holds the derivative of each output with respect to each input, also of an exact one.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`; `Unavailable` when no output is
/// available.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::rectangular_pulse_response_propagate;
/// let p = rectangular_pulse_response_propagate([6.0_f64, 0.05, 1.0, 0.5], [0.0; 4], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`rectangular_pulse_response_u`].
///
/// # See also
///
/// - [`rectangular_pulse_response`]: the plain call.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when an input with a range
/// is within 2 standard deviations of its limit.
///
/// # References
///
/// - Same as `rectangular_pulse_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn rectangular_pulse_response_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError<T>> {
    pulse4(Kind::Rectangular, values, std_dev, corr)
}

/// [`rectangular_pulse_response`] for measured numbers: `omega`, `zeta`, `td` and `t`, each with a standard deviation.
///
/// # Usage
///
/// Use it when an input has an uncertainty. For no uncertainty use [`rectangular_pulse_response`]. A result at a
/// corner has the `near_limit` warning; an output that jumps is unavailable with a reason.
///
/// # Errors
///
/// As [`rectangular_pulse_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::rectangular_pulse_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = rectangular_pulse_response_u(m(6.0_f64, 0.1), m(0.05, 0.005), m(1.0, 0.01), m(0.5, 0.01)).unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`rectangular_pulse_response`], each with a standard deviation.
///
/// # See also
///
/// - [`rectangular_pulse_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `rectangular_pulse_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn rectangular_pulse_response_u<T: Float>(
    omega: Measured<T>,
    zeta: Measured<T>,
    td: Measured<T>,
    t: Measured<T>,
) -> Result<PulseResponseU<T>, UncertainError<T>> {
    let (v, s) = split([omega, zeta, td, t]);
    let [u, v] = rectangular_pulse_response_propagate(v, s, None)?.outputs;
    Ok(PulseResponseU { u, v })
}

/// The `_propagate` form of [`ramp_step_response_u`]: the standard deviation and the gradient of each output.
///
/// The inputs are `omega`, `zeta`, `tr` and `t` in this order. A corner at `t = tr`.
///
/// # Usage
///
/// Use it with arrays of values and standard deviations and an optional correlation matrix. The
/// gradient holds the derivative of each output with respect to each input, also of an exact one.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`; `Unavailable` when no output is
/// available.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::ramp_step_response_propagate;
/// let p = ramp_step_response_propagate([6.0_f64, 0.05, 1.0, 0.5], [0.0; 4], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`ramp_step_response_u`].
///
/// # See also
///
/// - [`ramp_step_response`]: the plain call.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when an input with a range
/// is within 2 standard deviations of its limit.
///
/// # References
///
/// - Same as `ramp_step_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn ramp_step_response_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError<T>> {
    pulse4(Kind::Ramp, values, std_dev, corr)
}

/// [`ramp_step_response`] for measured numbers: `omega`, `zeta`, `tr` and `t`, each with a standard deviation.
///
/// # Usage
///
/// Use it when an input has an uncertainty. For no uncertainty use [`ramp_step_response`]. A result at a
/// corner has the `near_limit` warning; an output that jumps is unavailable with a reason.
///
/// # Errors
///
/// As [`ramp_step_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::ramp_step_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = ramp_step_response_u(m(6.0_f64, 0.1), m(0.05, 0.005), m(1.0, 0.01), m(0.5, 0.01)).unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`ramp_step_response`], each with a standard deviation.
///
/// # See also
///
/// - [`ramp_step_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `ramp_step_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn ramp_step_response_u<T: Float>(
    omega: Measured<T>,
    zeta: Measured<T>,
    tr: Measured<T>,
    t: Measured<T>,
) -> Result<PulseResponseU<T>, UncertainError<T>> {
    let (v, s) = split([omega, zeta, tr, t]);
    let [u, v] = ramp_step_response_propagate(v, s, None)?.outputs;
    Ok(PulseResponseU { u, v })
}

/// The `_propagate` form of [`half_sine_pulse_response_u`]: the standard deviation and the gradient of each output.
///
/// The inputs are `omega`, `zeta`, `td` and `t` in this order. A corner at `t = td`; unavailable near `zeta = 0` and a frequency ratio of 1.
///
/// # Usage
///
/// Use it with arrays of values and standard deviations and an optional correlation matrix. The
/// gradient holds the derivative of each output with respect to each input, also of an exact one.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`; `Unavailable` when no output is
/// available.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::half_sine_pulse_response_propagate;
/// let p = half_sine_pulse_response_propagate([6.0_f64, 0.05, 1.0, 0.5], [0.0; 4], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`half_sine_pulse_response_u`].
///
/// # See also
///
/// - [`half_sine_pulse_response`]: the plain call.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when an input with a range
/// is within 2 standard deviations of its limit.
///
/// # References
///
/// - Same as `half_sine_pulse_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn half_sine_pulse_response_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError<T>> {
    pulse4(Kind::HalfSine, values, std_dev, corr)
}

/// [`half_sine_pulse_response`] for measured numbers: `omega`, `zeta`, `td` and `t`, each with a standard deviation.
///
/// # Usage
///
/// Use it when an input has an uncertainty. For no uncertainty use [`half_sine_pulse_response`]. A result at a
/// corner has the `near_limit` warning; an output that jumps is unavailable with a reason.
///
/// # Errors
///
/// As [`half_sine_pulse_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::half_sine_pulse_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = half_sine_pulse_response_u(m(6.0_f64, 0.1), m(0.05, 0.005), m(1.0, 0.01), m(0.5, 0.01)).unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`half_sine_pulse_response`], each with a standard deviation.
///
/// # See also
///
/// - [`half_sine_pulse_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `half_sine_pulse_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn half_sine_pulse_response_u<T: Float>(
    omega: Measured<T>,
    zeta: Measured<T>,
    td: Measured<T>,
    t: Measured<T>,
) -> Result<PulseResponseU<T>, UncertainError<T>> {
    let (v, s) = split([omega, zeta, td, t]);
    let [u, v] = half_sine_pulse_response_propagate(v, s, None)?.outputs;
    Ok(PulseResponseU { u, v })
}

/// The `_propagate` form of [`triangular_pulse_response_u`]: the standard deviation and the gradient of each output.
///
/// The inputs are `omega`, `zeta`, `td` and `t` in this order. Corners at `t = td / 2` and `t = td`.
///
/// # Usage
///
/// Use it with arrays of values and standard deviations and an optional correlation matrix. The
/// gradient holds the derivative of each output with respect to each input, also of an exact one.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`; `Unavailable` when no output is
/// available.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::triangular_pulse_response_propagate;
/// let p = triangular_pulse_response_propagate([6.0_f64, 0.05, 1.0, 0.5], [0.0; 4], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`triangular_pulse_response_u`].
///
/// # See also
///
/// - [`triangular_pulse_response`]: the plain call.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when an input with a range
/// is within 2 standard deviations of its limit.
///
/// # References
///
/// - Same as `triangular_pulse_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn triangular_pulse_response_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError<T>> {
    pulse4(Kind::Triangular, values, std_dev, corr)
}

/// [`triangular_pulse_response`] for measured numbers: `omega`, `zeta`, `td` and `t`, each with a standard deviation.
///
/// # Usage
///
/// Use it when an input has an uncertainty. For no uncertainty use [`triangular_pulse_response`]. A result at a
/// corner has the `near_limit` warning; an output that jumps is unavailable with a reason.
///
/// # Errors
///
/// As [`triangular_pulse_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::pulse::triangular_pulse_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = triangular_pulse_response_u(m(6.0_f64, 0.1), m(0.05, 0.005), m(1.0, 0.01), m(0.5, 0.01)).unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`triangular_pulse_response`], each with a standard deviation.
///
/// # See also
///
/// - [`triangular_pulse_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `triangular_pulse_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn triangular_pulse_response_u<T: Float>(
    omega: Measured<T>,
    zeta: Measured<T>,
    td: Measured<T>,
    t: Measured<T>,
) -> Result<PulseResponseU<T>, UncertainError<T>> {
    let (v, s) = split([omega, zeta, td, t]);
    let [u, v] = triangular_pulse_response_propagate(v, s, None)?.outputs;
    Ok(PulseResponseU { u, v })
}
