//! Steady-state response of a damped SDOF system to a harmonic force: the dynamic
//! amplification factors, the phase angle, the transmissibility and the resonance peak.
//!
//! `r` is the frequency ratio (forcing frequency / natural frequency). [`harmonic_response`]
//! gives the factors in this operation order (the fixture bounds were measured with it):
//!
//! ```text
//! d = (1 - r) * (1 + r);  q = 2 * zeta * r
//! rd = 1 / hypot(d, q);   phase = atan2(q, d)          (radians, in [0, pi])
//! rv = r * rd;  ra = r * (r * rd);  tr = rd * hypot(1, q)
//! ```
//!
//! `zeta` is finite and >= 0 and `r` is finite and >= 0. `zeta` = 0 with `r` = 1 (resonance
//! without damping) has no finite steady state. [`resonance_peak`] gives the frequency ratio
//! at which the displacement amplification is largest, and that peak value. With
//! `x = 1 - 2 * (zeta * zeta)`: when `x > 0`, `r_peak = sqrt(x)` and
//! `rd_peak = 1 / (2 * zeta * sqrt((1 - zeta) * (1 + zeta)))`; otherwise there is no peak
//! above `r = 0` and the result is `[0, 1]`. The peak requires `zeta` finite and greater
//! than 0.

use crate::error::{Error, check_nonnegative, check_positive, invalid};
use crate::float::Float;

/// The steady-state factors `[rd, phase, rv, ra, tr]` of a harmonic force.
/// Use it to find how many times larger than the still (static) movement a system shakes when a
/// push goes up and down at a steady rate, and how much of the push reaches the support.
///
/// `zeta` is the damping ratio and `r` the frequency ratio (both finite and >= 0).
/// The operation order, which the fixture bounds were measured with, is
///
/// ```text
/// d = (1 - r) * (1 + r);  q = 2 * zeta * r
/// rd = 1 / hypot(d, q);   phase = atan2(q, d)          (radians, in [0, pi])
/// rv = r * rd;  ra = r * (r * rd);  tr = rd * hypot(1, q)
/// ```
///
/// `rd`, `rv` and `ra` are the displacement, velocity and acceleration amplifications,
/// `phase` is the phase lag of the displacement behind the force (radians, in `[0, pi]`),
/// and `tr` is the transmissibility.
///
/// # Usage
///
/// Use it for the steady state at one frequency ratio; for the largest amplification use
/// [`resonance_peak`]. It gives no transient.
/// `zeta` and `r` are dimensionless, finite and >= 0. `r` is forcing over natural frequency,
/// both in one unit; do not give the forcing frequency itself. `zeta = 0` with `r = 1` fails.
///
/// # Errors
///
/// `InvalidInput` `"zeta"` when `zeta` is not finite and >= 0; `"r"` when `r` is not
/// finite and >= 0, and when `zeta` is 0 and `r` is 1 (undamped resonance has no finite
/// steady state). Inputs are checked in that order.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::harmonic_response;
/// // A static force (r = 0) has displacement amplification 1 and phase 0.
/// let [rd, phase, rv, ra, tr] = harmonic_response(0.05_f64, 0.0).unwrap();
/// assert!((rd - 1.0).abs() < 1e-15 && phase.abs() < 1e-15);
/// assert!(rv.abs() < 1e-15 && ra.abs() < 1e-15 && (tr - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It needs no system, only `zeta` and the frequency ratio `r`.
/// [`resonance_peak`] finds the worst `r`. For the whole motion in time
/// use [`piecewise_exact`](crate::piecewise_exact). See [steady
/// state](https://en.wikipedia.org/wiki/Steady_state) and
/// [transmissibility](https://en.wikipedia.org/wiki/Transmissibility_(vibration)).
///
/// # See also
///
/// - [`resonance_peak`]: where the displacement amplification is largest.
/// - [`step_response`](crate::step_response): response from rest to a constant load.
///
/// # Units and range
/// Units: `zeta`, `r` and the amplification factors are dimensionless; phase angles are
/// radians.
/// Range: `zeta` and `r` finite and >= 0; the factors must be representable in the type.
pub fn harmonic_response<T: Float>(zeta: T, r: T) -> Result<[T; 5], Error<T>> {
    check_nonnegative("zeta", zeta)?;
    check_nonnegative("r", r)?;
    // Exact undamped resonance: hypot(d, q) would be 0.
    if zeta == T::ZERO && r == T::ONE {
        return Err(invalid(
            "r",
            "undamped resonance has no finite steady state",
        ));
    }
    let d = (T::ONE - r) * (T::ONE + r);
    let mut q = T::TWO * zeta * r;
    if !q.is_finite() {
        // 2 * zeta overflowed: scale r first, which is exact.
        q = zeta * (T::TWO * r);
    }
    let rd = T::ONE / d.hypot(q);
    let phase = q.atan2(d);
    let rv = r * rd;
    let ra = r * (r * rd);
    let mut tr = rd * T::ONE.hypot(q);
    if rd < T::MIN_POSITIVE || !tr.is_finite() {
        // rd lost its precision or the product overflowed: use the ratio.
        tr = T::ONE.hypot(q) / d.hypot(q);
    }
    if !(rd.is_finite() && rv.is_finite() && ra.is_finite() && tr.is_finite()) {
        return Err(invalid("r", "response is not representable"));
    }
    Ok([rd, phase, rv, ra, tr])
}

/// The resonance peak `[r_peak, rd_peak]` of the displacement amplification.
/// Use it for a quick check of the worst case of a steady up and down push: the frequency ratio
/// where the shaking is largest, and how large it is.
///
/// `zeta` is the damping ratio and must be finite and greater than 0. With
/// `x = 1 - 2 * (zeta * zeta)`: when `x > 0`, `r_peak = sqrt(x)` and
/// `rd_peak = 1 / (2 * zeta * sqrt((1 - zeta) * (1 + zeta)))`; otherwise the
/// amplification is largest at `r = 0` and the result is `[0, 1]`.
///
/// # Usage
///
/// Use it for the worst frequency ratio of a harmonic force; for all factors at a chosen
/// ratio use [`harmonic_response`].
/// `zeta` is dimensionless, finite and > 0 (0.05, not 5 percent). `r_peak` is a ratio to
/// the natural frequency, not a frequency.
///
/// # Errors
///
/// `InvalidInput` `"zeta"` when `zeta` is not finite and greater than 0.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::resonance_peak;
/// // Light damping: the peak is just below r = 1 and Rd is about 1 / (2 zeta).
/// let [r_peak, rd_peak] = resonance_peak(0.05_f64).unwrap();
/// assert!(r_peak > 0.99 && r_peak < 1.0 && rd_peak > 10.0);
/// // Above 1/sqrt(2) there is no peak for r > 0.
/// let [r0, rd0] = resonance_peak(0.8_f64).unwrap();
/// assert!(r0.abs() < 1e-15 && (rd0 - 1.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// It finds the maximum of the curve that [`harmonic_response`] gives
/// for each `r`. A measured resonance curve gives the damping with
/// [`zeta_from_half_power`](crate::zeta_from_half_power). See
/// [resonance](https://en.wikipedia.org/wiki/Resonance).
///
/// # See also
///
/// - [`harmonic_response`]: the factors at any frequency ratio.
/// - [`zeta_from_half_power`](crate::zeta_from_half_power): the damping ratio from the curve.
///
/// # Units and range
/// Units: `zeta` and both returned values are dimensionless.
/// Range: `zeta` finite and > 0.
pub fn resonance_peak<T: Float>(zeta: T) -> Result<[T; 2], Error<T>> {
    check_positive("zeta", zeta)?;
    let x = T::ONE - T::TWO * (zeta * zeta);
    if x > T::ZERO {
        let ratio = x.sqrt();
        let amplification = T::ONE / (T::TWO * zeta * ((T::ONE - zeta) * (T::ONE + zeta)).sqrt());
        Ok([ratio, amplification])
    } else {
        Ok([T::ZERO, T::ONE])
    }
}
