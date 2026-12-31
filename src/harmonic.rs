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
///
/// # References
///
/// - Method: `docs/methods/harmonic.md#harmonic_response`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/harmonic.md#resonance_peak`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms (see `crate::uncertain`).

use crate::uncertain::{
    Field, Measured, PropagatedMany, Unavailable, UncertainError, field, first, low, prepare,
    split, to64,
};

/// The result of [`harmonic_response_u`]: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HarmonicResponseU<T> {
    /// The displacement amplification factor.
    pub rd: Field<T>,
    /// The phase angle in radians.
    pub phase: Field<T>,
    /// The velocity amplification factor.
    pub rv: Field<T>,
    /// The acceleration amplification factor.
    pub ra: Field<T>,
    /// The transmissibility.
    pub tr: Field<T>,
}

/// The result of [`resonance_peak_u`]: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResonancePeakU<T> {
    /// The frequency ratio of the peak.
    pub ratio: Field<T>,
    /// The peak amplification.
    pub amplification: Field<T>,
}

/// The five factors of [`harmonic_response`] with the standard deviation of each, and the full
/// gradient of each (the order of the inputs is `[zeta, r]`).
/// When `zeta` is within 2 standard deviations of 0 and `r` within 2 of 1 (the resonance of an
/// undamped system, where the slope is infinite and depends on the direction) every output is
/// unavailable and the call gives an error.
///
/// # Usage
///
/// Use it with a correlation matrix of `zeta` and `r`, or to get the gradient.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`; `Unavailable` at the resonance.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::harmonic::harmonic_response_propagate;
/// let p = harmonic_response_propagate([0.05_f64, 0.5], [0.0; 2], None).unwrap();
/// assert!(p.outputs[0].is_ok());
/// ```
///
/// # How it fits
///
/// Lower-level form of [`harmonic_response_u`].
///
/// # See also
///
/// - [`harmonic_response`]: the plain call.
///
/// # Units and range
/// Units: `zeta` and `r` have no unit; the phase is in radians. Range: as the plain call;
/// `near_limit` when `zeta - 2 std_dev` or `r - 2 std_dev` is below 0.
///
/// # References
///
/// - Same as `harmonic_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn harmonic_response_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<PropagatedMany<T, 2, 5>, UncertainError<T>> {
    let [vz, vr] = values;
    let plain = harmonic_response(vz, vr)?;
    let (u, rm) = prepare(&std_dev, &["zeta", "r"], corr)?;
    let [z, r] = to64(&values);
    let [sz, sr] = u;
    let d = (1.0 - r) * (1.0 + r);
    let q = 2.0 * z * r;
    let h = Float::hypot(d, q);
    let h2 = h * h;
    let (hr, hz) = ((d * (-2.0 * r) + q * 2.0 * z) / h, q * 2.0 * r / h);
    let rd = 1.0 / h;
    let (rd_r, rd_z) = (-hr / h2, -hz / h2);
    let displacement_gradient = [rd_z, rd_r];
    let g_phase = [d * 2.0 * r / h2, (d * 2.0 * z + q * 2.0 * r) / h2];
    let velocity_gradient = [r * rd_z, rd + r * rd_r];
    let acceleration_gradient = [r * r * rd_z, 2.0 * r * rd + r * r * rd_r];
    let gg = Float::hypot(1.0, q);
    let (gg_z, gg_r) = (q * 2.0 * r / gg, q * 2.0 * z / gg);
    let g_tr = [gg_z / h - gg * hz / h2, gg_r / h - gg * hr / h2];
    let warn = first([low("zeta", z, sz, 0.0, false), low("r", r, sr, 0.0, false)]);
    let pole = (sz > 0.0 || sr > 0.0) && z <= 2.0 * sz && (r - 1.0).abs() <= 2.0 * sr;
    let reason = Unavailable {
        reason: "zeta is within 2 std_dev of 0 and r within 2 std_dev of 1: the slope at the resonance has no single value",
    };
    let mut outputs: [Field<T>; 5] = [Err(reason); 5];
    let mut gradients = [[T::ZERO; 2]; 5];
    let items = [
        (plain[0], displacement_gradient),
        (plain[1], g_phase),
        (plain[2], velocity_gradient),
        (plain[3], acceleration_gradient),
        (plain[4], g_tr),
    ];
    for ((out, gr), (v, g)) in outputs.iter_mut().zip(gradients.iter_mut()).zip(items) {
        if pole {
            continue;
        }
        match field(v, &g, &u, rm.as_ref(), warn) {
            Ok((o, gx)) => {
                *out = Ok(o);
                *gr = gx;
            }
            Err(e) => *out = Err(e),
        }
    }
    if pole {
        return Err(UncertainError::Unavailable(reason));
    }
    Ok(PropagatedMany { outputs, gradients })
}

/// [`harmonic_response`] for measured numbers: `zeta` and `r`, each with a standard deviation.
///
/// # Usage
///
/// Use it when the damping ratio or the frequency ratio has an uncertainty. For no
/// uncertainty use [`harmonic_response`].
///
/// # Errors
///
/// As [`harmonic_response_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::harmonic::harmonic_response_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let h = harmonic_response_u(m(0.05_f64, 0.005), m(0.5, 0.01)).unwrap();
/// assert!(h.rd.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`harmonic_response`], each with a standard deviation.
///
/// # See also
///
/// - [`harmonic_response_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `harmonic_response`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn harmonic_response_u<T: Float>(
    zeta: Measured<T>,
    r: Measured<T>,
) -> Result<HarmonicResponseU<T>, UncertainError<T>> {
    let (v, s) = split([zeta, r]);
    let [rd, phase, rv, ra, tr] = harmonic_response_propagate(v, s, None)?.outputs;
    Ok(HarmonicResponseU {
        rd,
        phase,
        rv,
        ra,
        tr,
    })
}

/// The resonance peak with the standard deviation of each output and the gradient.
///
/// The formula changes at `zeta = 1/sqrt(2)`. The amplification is continuous there with a
/// slope of 0 on each side: a corner, so the result has the `near_limit` warning and the
/// standard deviation is `u + s` (the step `s` is calculated at run time). The ratio has an
/// infinite slope on the side below the seam: with a nominal `zeta` below the seam it has the
/// `near_limit` warning when `zeta + 2 std_dev` reaches the seam; with a nominal `zeta` at or
/// above the seam and `zeta - 2 std_dev` below it, the ratio is unavailable.
///
/// # Usage
///
/// Use it to get the gradient, or with the array form of the call.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::harmonic::resonance_peak_propagate;
/// let p = resonance_peak_propagate([0.05_f64], [0.0], None).unwrap();
/// assert!(p.outputs[1].unwrap().std_dev == 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`resonance_peak_u`].
///
/// # See also
///
/// - [`resonance_peak`]: the plain call.
///
/// # Units and range
/// Units: `zeta` has no unit. Range: `zeta > 0`; `near_limit` when `zeta - 2 std_dev <= 0`.
///
/// # References
///
/// - Same as `resonance_peak`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn resonance_peak_propagate<T: Float>(
    values: [T; 1],
    std_dev: [T; 1],
    corr: Option<&[[T; 1]; 1]>,
) -> Result<PropagatedMany<T, 1, 2>, UncertainError<T>> {
    let [vz] = values;
    let [ratio, amp] = resonance_peak(vz)?;
    let (u, rm) = prepare(&std_dev, &["zeta"], corr)?;
    let [z] = to64(&values);
    let [s] = u;
    let seam = Float::sqrt(0.5_f64);
    let x = 1.0 - 2.0 * (z * z);
    let side = |zz: f64| 1.0 - zz * zz;
    let slope =
        |zz: f64| -(1.0 - 2.0 * zz * zz) / (2.0 * zz * zz * side(zz) * Float::sqrt(side(zz)));
    let g_amp_formula = slope(z);
    let amp_formula = |zz: f64| 1.0 / (2.0 * zz * Float::sqrt(side(zz)));
    let near_seam = s > 0.0 && (z - seam).abs() <= 2.0 * s;
    let low_warn = low("zeta", z, s, 0.0, true);
    // Ratio: sqrt(x) has an infinite slope at the seam from below.
    let g_ratio = if x > 0.0 {
        -2.0 * z / Float::sqrt(x)
    } else {
        0.0
    };
    let ratio_warn = if x > 0.0 && s > 0.0 && z + 2.0 * s >= seam {
        first([low_warn, Some(crate::uncertain::near("zeta"))])
    } else {
        low_warn
    };
    let ratio_field: Field<T> = if x == 0.0 || (x < 0.0 && near_seam) {
        Err(Unavailable {
            reason: "the slope of the ratio at zeta = 1/sqrt(2) is infinite on one side and 0 on the other",
        })
    } else {
        field(ratio, &[g_ratio], &u, rm.as_ref(), ratio_warn).map(|(o, _)| o)
    };
    let ratio_grad = if ratio_field.is_ok() {
        [T::from_f64(g_ratio)]
    } else {
        [T::ZERO]
    };
    // Amplification: a corner at the seam.
    let mut g_amp = if x > 0.0 { g_amp_formula } else { 0.0 };
    let amp_field: Field<T> = if near_seam && z < 1.0 {
        // The slope of the formula side, the largest over the 2 std_dev interval: near the
        // seam the slope changes fast and the value at the nominal point alone would understate.
        let big = [z - 2.0 * s, z, z + 2.0 * s]
            .iter()
            .filter(|zz| **zz > 0.0 && **zz < 1.0)
            .fold(0.0_f64, |a, zz| a.max(slope(*zz).abs()));
        let sign = if g_amp_formula < 0.0 { -1.0 } else { 1.0 };
        let ua = big * s;
        let raw_step = (amp_formula(seam) - 1.0).abs();
        // A step of the size of the rounding error of the formula is no step.
        let step = if raw_step <= 1e-14 { 0.0 } else { raw_step };
        if step <= 0.01 * ua || step == 0.0 {
            let warn = first([low_warn, Some(crate::uncertain::near("zeta"))]);
            g_amp = if ua > 0.0 {
                sign * big * (ua + step) / ua
            } else {
                0.0
            };
            if ua == 0.0 && step > 0.0 {
                g_amp = step / s;
            }
            field(amp, &[g_amp], &u, rm.as_ref(), warn).map(|(o, _)| o)
        } else {
            Err(Unavailable {
                reason: "the amplification jumps at zeta = 1/sqrt(2)",
            })
        }
    } else {
        field(amp, &[g_amp], &u, rm.as_ref(), low_warn).map(|(o, _)| o)
    };
    let amp_grad = if amp_field.is_ok() {
        [T::from_f64(g_amp)]
    } else {
        [T::ZERO]
    };
    if ratio_field.is_err() && amp_field.is_err() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no output of the resonance peak is available at this point",
        }));
    }
    Ok(PropagatedMany {
        outputs: [ratio_field, amp_field],
        gradients: [ratio_grad, amp_grad],
    })
}

/// [`resonance_peak`] for a measured damping ratio.
///
/// # Usage
///
/// Use it when `zeta` has an uncertainty. For no uncertainty use [`resonance_peak`].
///
/// # Errors
///
/// As [`resonance_peak_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::harmonic::resonance_peak_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let p = resonance_peak_u(Measured::new(0.05_f64, 0.005).unwrap()).unwrap();
/// assert!(p.amplification.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same input as [`resonance_peak`], with a standard deviation.
///
/// # See also
///
/// - [`resonance_peak_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `resonance_peak`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn resonance_peak_u<T: Float>(
    zeta: Measured<T>,
) -> Result<ResonancePeakU<T>, UncertainError<T>> {
    let (v, s) = split([zeta]);
    let [ratio, amplification] = resonance_peak_propagate(v, s, None)?.outputs;
    Ok(ResonancePeakU {
        ratio,
        amplification,
    })
}
