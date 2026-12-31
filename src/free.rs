//! Free vibration of a damped SDOF system from an initial state (closed form), and the
//! transition functions that the time-step rows use.
//!
//! Design point D5 (`PLAN.md`). With `sigma = zeta omega` and
//! `b2 = omega^2 (1 - zeta) (1 + zeta)`, the free vibration from `u(0) = u0`, `u'(0) = v0` is
//!
//! ```text
//! u(t) = E C u0 + E S (v0 + sigma u0)
//! v(t) = E C v0 - E S (sigma v0 + omega^2 u0)
//! a(t) = -(2 sigma v(t)) - omega^2 u(t)
//! ```
//!
//! with `E = exp(-sigma t)`, `C = cos(b t)`, `S = sin(b t) / b` for `b2 > 0`, the hyperbolic
//! forms for `b2 < 0` and `C = 1`, `S = t` for `b2 = 0`. One formula covers the underdamped,
//! critically damped and overdamped systems. `transition` gives `E C` and `E S` with stable
//! forms: the power series of `C` and `S` in `y = -b2 t^2` when `|b2| t^2 < 1/16` (no division
//! by a small `b`, no cancellation near `zeta = 1`), and for `b2 < 0` the two exponentials
//! `exp(-(sigma - b) t)` and `exp(-(sigma + b) t)` with `sigma - b = omega^2 / (sigma + b)`
//! (no cancellation for a large `zeta`, no overflow of `cosh`).

use crate::dual::{D, Seam, free_d, inputs, run};
use crate::error::{Error, check_finite, check_nonnegative, invalid};
use crate::float::Float;
use crate::system::Sdof;
use crate::uncertain::{
    Field, Measured, PropagatedMany, UncertainError, first, low, prepare, split, to64,
};

/// The Horner divisors of `C = sum y^k / (2k)!` (`(2k + 1) (2k + 2)`, k = 0 to 6).
const C_SERIES: [f64; 7] = [2.0, 12.0, 30.0, 56.0, 90.0, 132.0, 182.0];
/// The Horner divisors of `S / t = sum y^k / (2k + 1)!` (`(2k + 2) (2k + 3)`, k = 0 to 6).
const S_SERIES: [f64; 7] = [6.0, 20.0, 42.0, 72.0, 110.0, 156.0, 210.0];

/// `E C` and `E S` of the free vibration of `sys` at time `t >= 0` (crate-internal; the
/// time-step rows call it with `t = dt`).
///
/// Operation order (the fixtures were measured with it):
///
/// ```text
/// s = zeta * omega
/// b2 = omega * omega * ((1 - zeta) * (1 + zeta))
/// |b2| * t * t < 1/16:  e = exp(-(s * t)); y = -(b2 * t * t)
///     cs = 1; for d in [182, 132, 90, 56, 30, 12, 2]:  cs = 1 + y / d * cs
///     ss = 1; for d in [210, 156, 110, 72, 42, 20, 6]: ss = 1 + y / d * ss
///     return (e * cs, e * (t * ss))
/// b2 > 0:  b = sqrt(b2); e = exp(-(s * t)); return (e * cos(b t), e * (sin(b t) / b))
/// b2 < 0:  b = omega * sqrt((zeta - 1) * (zeta + 1)); slow = omega * omega / (s + b)
///     es = exp(-(slow * t)); ef = exp(-((s + b) * t))
///     return ((es + ef) / 2, (es - ef) / (2 b))
/// ```
pub(crate) fn transition<T: Float>(sys: &Sdof<T>, t: T) -> (T, T) {
    let (w, z) = (sys.omega, sys.zeta);
    let s = z * w;
    let b2 = w * w * ((T::ONE - z) * (T::ONE + z));
    if b2.abs() * t * t < T::from_f64(0.0625) {
        let e = (-(s * t)).exp();
        let y = -(b2 * t * t);
        let cs = C_SERIES
            .iter()
            .rev()
            .fold(T::ONE, |acc, d| T::ONE + y / T::from_f64(*d) * acc);
        let ss = S_SERIES
            .iter()
            .rev()
            .fold(T::ONE, |acc, d| T::ONE + y / T::from_f64(*d) * acc);
        return (e * cs, e * (t * ss));
    }
    if b2 > T::ZERO {
        let b = b2.sqrt();
        let e = (-(s * t)).exp();
        return (e * (b * t).cos(), e * ((b * t).sin() / b));
    }
    let b = w * ((z - T::ONE) * (z + T::ONE)).sqrt();
    let slow = w * w / (s + b);
    let es = (-(slow * t)).exp();
    let ef = (-((s + b) * t)).exp();
    ((es + ef) / T::TWO, (es - ef) / (T::TWO * b))
}

/// The free vibration `[u, v, a]` of `sys` at time `t` from `u(0) = u0`, `u'(0) = v0`.
/// Use it to find where a system is, how fast it moves and how hard it speeds up at one time,
/// after you pull it away or hit it and let it go.
///
/// The formula and the stable forms are in the module doc. `a` follows from the equation of
/// motion: `a = -(2 zeta omega v) - omega^2 u`.
///
/// # Usage
///
/// Use it for the state at any one time without a load, for every damping ratio. With a
/// sampled load use [`piecewise_exact`](crate::piecewise_exact).
/// `u0`, `v0` are finite (length, length per time); `t` is finite and >= 0, in the time unit
/// of `omega` (radians per unit time). A common mistake is to give `omega` in Hz.
///
/// # Errors
///
/// `InvalidInput` `"u0"` or `"v0"` when the value is not finite; `"t"` when `t` is not finite
/// and >= 0, or when the response is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, free_response};
/// let sys = Sdof::new(2.0 * core::f64::consts::PI, 0.0).unwrap();
/// // One full period of an undamped system brings the state back.
/// let [u, v, _a] = free_response(&sys, 1.0, 0.0, 1.0).unwrap();
/// assert!((u - 1.0).abs() < 1e-14 && v.abs() < 1e-13);
/// ```
///
/// # How it fits
///
/// Give it a system from [`Sdof::new`](crate::Sdof::new). For a load that starts from rest use
/// [`step_response`](crate::step_response); for a load given as a list use
/// [`piecewise_exact`](crate::piecewise_exact). [`zeta_from_decay`](crate::zeta_from_decay)
/// turns the peaks of such a shake into a damping ratio. The method is the closed-form solution
/// of the [damped harmonic oscillator](https://en.wikipedia.org/wiki/Harmonic_oscillator).
///
/// # See also
///
/// - [`step_response`](crate::step_response): response from rest to a step load.
/// - [`piecewise_exact`](crate::piecewise_exact): exact samples with a load.
/// - [`zeta_from_decay`](crate::zeta_from_decay): the damping ratio from the decay of the peaks.
///
/// # Units and range
/// Units: `u0` length, `v0` length/time, `t` time; the result `[u, v, a]` is length,
/// length/time, length/time².
/// Range: `u0`, `v0` finite; `t` finite and >= 0; the response must be finite in the type.
///
/// # References
///
/// - Method: `docs/methods/free.md#free_response`
/// - Clough and Penzien (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn free_response<T: Float>(sys: &Sdof<T>, u0: T, v0: T, t: T) -> Result<[T; 3], Error<T>> {
    check_finite("u0", u0)?;
    check_finite("v0", v0)?;
    check_nonnegative("t", t)?;
    let (w, s) = (sys.omega, sys.zeta * sys.omega);
    let (ec, es) = transition(sys, t);
    let u = ec * u0 + es * (v0 + s * u0);
    let v = ec * v0 - es * (s * v0 + w * w * u0);
    let a = -(T::TWO * s * v) - w * w * u;
    if u.is_finite() && v.is_finite() && a.is_finite() {
        Ok([u, v, a])
    } else {
        Err(invalid("t", "the response is not finite in the type"))
    }
}

/// The result of [`free_response_u`]: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreeResponseU<T> {
    /// The displacement.
    pub u: Field<T>,
    /// The velocity.
    pub v: Field<T>,
    /// The acceleration.
    pub a: Field<T>,
}

/// The free vibration `[u, v, a]` with the standard deviation and the gradient of each output.
///
/// The inputs are `omega`, `zeta`, `u0`, `v0`, `t` in this order. The formula changes where
/// `|b2| t^2 = 1/16` (series and closed form): a corner with a step far below the limit, so
/// the result near it has the `near_limit` warning and the standard deviation `u + s`.
///
/// # Usage
///
/// Use it with the array form of the call, an optional correlation matrix and the gradient.
/// The gradient holds the derivative of each output with respect to each input, also of an
/// exact input (standard deviation 0).
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev` for a bad standard deviation; `BadCorrelation` for
/// a matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::free::free_response_propagate;
/// let p = free_response_propagate([6.0_f64, 0.05, 1.0, 0.0, 0.5], [0.0; 5], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`free_response_u`].
///
/// # See also
///
/// - [`free_response`]: the plain call.
/// - [`free_response_u`]: one measured number for each input.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when `omega - 2 std_dev`
/// reaches 0 or `zeta - 2 std_dev` or `t - 2 std_dev` is below 0.
///
/// # References
///
/// - Same as `free_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn free_response_propagate<T: Float>(
    values: [T; 5],
    std_dev: [T; 5],
    corr: Option<&[[T; 5]; 5]>,
) -> Result<PropagatedMany<T, 5, 3>, UncertainError<T>> {
    let [vw, vz, vu0, vv0, vt] = values;
    let plain = free_response(&Sdof::new(vw, vz)?, vu0, vv0, vt)?;
    let (u, rm) = prepare(&std_dev, &["omega", "zeta", "u0", "v0", "t"], corr)?;
    let x = inputs(to64(&values));
    let [w, z, ..] = x;
    let [sw, sz, _, _, st] = u;
    let [xw, xz, _, _, xt] = to64(&values);
    let b2 = (w * w * ((D::c(1.0) - z) * (D::c(1.0) + z))).abs();
    let seam = Seam {
        q: b2 * x[4] * x[4] - D::c(0.0625),
        thr: if b2.v > 0.0 {
            0.25 / Float::sqrt(b2.v)
        } else {
            f64::INFINITY
        },
        name: "t",
    };
    let warn = first([
        low("omega", xw, sw, 0.0, true),
        low("zeta", xz, sz, 0.0, false),
        low("t", xt, st, 0.0, false),
    ]);
    let seams = [if b2.v > 0.0 { Some(seam) } else { None }, None];
    run(x, plain, (&u, &rm), 4, seams, warn, |x, sd| {
        let [w, z, u0, v0, t] = *x;
        free_d(w, z, u0, v0, t, sd.a)
    })
}

/// [`free_response`] for measured numbers: `omega`, `zeta`, `u0`, `v0` and `t`.
///
/// # Usage
///
/// Use it when an input has an uncertainty. For no uncertainty use [`free_response`]. A
/// result with a corner has the `near_limit` warning.
///
/// # Errors
///
/// As [`free_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::free::free_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = free_response_u(m(6.0_f64, 0.1), m(0.05, 0.005), m(1.0, 0.0), m(0.0, 0.0), m(0.5, 0.01))
///     .unwrap();
/// assert!(r.u.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`free_response`], each with a standard deviation.
///
/// # See also
///
/// - [`free_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `free_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn free_response_u<T: Float>(
    omega: Measured<T>,
    zeta: Measured<T>,
    u0: Measured<T>,
    v0: Measured<T>,
    t: Measured<T>,
) -> Result<FreeResponseU<T>, UncertainError<T>> {
    let (v, s) = split([omega, zeta, u0, v0, t]);
    let [u, v, a] = free_response_propagate(v, s, None)?.outputs;
    Ok(FreeResponseU { u, v, a })
}

#[cfg(test)]
mod tests {
    use super::{free_response, transition};
    use crate::system::Sdof;

    #[test]
    fn series_and_closed_forms_meet() {
        // Near the branch limit |b2| t^2 = 1/16 the series and the closed form agree.
        for z in [0.0_f64, 0.5, 2.0] {
            let sys = Sdof::new(1.0, z).unwrap();
            let b = (1.0 - z * z).abs().sqrt();
            let t_edge = 0.25 / b;
            let (c1, s1) = transition(&sys, t_edge * (1.0 - 1e-12));
            let (c2, s2) = transition(&sys, t_edge * (1.0 + 1e-12));
            assert!((c1 - c2).abs() < 1e-12 && (s1 - s2).abs() < 1e-12, "{z}");
        }
    }

    #[test]
    fn critical_damping_is_exact_at_zero() {
        let sys = Sdof::new(3.0_f32, 1.0).unwrap();
        let [u, v, a] = free_response(&sys, 2.0, 0.0, 0.0).unwrap();
        assert_eq!(
            (u.to_bits(), v.to_bits(), a.to_bits()),
            (2.0_f32.to_bits(), 0, (-18.0_f32).to_bits())
        );
    }

    #[test]
    fn inputs_are_checked() {
        let sys = Sdof::new(1.0_f64, 0.1).unwrap();
        assert!(free_response(&sys, f64::NAN, 0.0, 1.0).is_err());
        assert!(free_response(&sys, 0.0, 0.0, -1.0).is_err());
        assert!(free_response(&sys, 0.0, f64::INFINITY, 1.0).is_err());
    }
}
