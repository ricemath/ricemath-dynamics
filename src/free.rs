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

use crate::error::{Error, check_finite, check_nonnegative, invalid};
use crate::float::Float;
use crate::system::Sdof;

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
