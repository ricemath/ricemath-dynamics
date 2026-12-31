//! The elastic response spectrum of a ground acceleration record: spectral displacement,
//! pseudo-velocity and pseudo-acceleration for each period.
//!
//! [`response_spectrum`] writes one row `[SD, PSV, PSA]` per period. For each period
//! `T_j` the operation order (the fixture bounds were measured with it) is
//!
//! ```text
//! sys = Sdof::from_period(T_j, zeta)
//! sd = piecewise_peak(&sys, dt, ag)
//! w = sys.omega
//! out[j] = [sd, w * sd, w * (w * sd)]
//! ```
//!
//! `sd` is the peak of `|u|` from rest. That peak does not change with the sign of the
//! load, so `ag` is passed as it is (the equation of motion would take `-ag`). `PSV` and
//! `PSA` are in the units of `ag`. Replay and route P tests are in `tests/spectrum.rs`;
//! the formula, the citations and the routes are in `spec/spectrum.yaml`.
//!
//! Inputs, in this order: `ag` not empty, each value finite (`InvalidInput` `"ag"`); `dt`
//! finite and > 0 (`"dt"`); `zeta` finite and >= 0 (`"zeta"`); `periods` not empty, each
//! value finite and > 0 (`"periods"`); `out.len() >= periods.len()` (`"out"`). No allocation.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, check_result, invalid};
use crate::float::Float;
use crate::free::transition;
use crate::piecewise::piecewise_peak;
use crate::system::Sdof;

/// The elastic response spectrum `[SD, PSV, PSA]` of a ground acceleration record.
/// Use it to see how large a movement a ground acceleration record causes in systems of many
/// different periods, for example to find which systems an earthquake hits hardest.
///
/// For each period `T_j`, spectral displacement `SD` is the peak absolute displacement
/// from rest of the SDOF system with that period and damping ratio `zeta`, under the
/// load `ag` sampled every `dt`. With `omega = 2 pi / T_j`,
///
/// ```text
/// SD = max_i |u_i|
/// PSV = omega * SD
/// PSA = omega * PSV = omega * (omega * SD)
/// ```
///
/// `ag` must not be empty, and every value must be finite. `dt` must be finite and
/// greater than 0. `zeta` must be finite and not negative. `periods` must not be empty,
/// and every value must be finite and greater than 0. `out` must have at least one row
/// per period; row `j` is replaced by `[SD, PSV, PSA]`. Rows past the periods are left
/// unchanged. The function allocates nothing.
///
/// # Usage
///
/// Use it for the peak response of many periods to one ground record. For one system use
/// [`piecewise_peak`]; for the whole time history use [`crate::piecewise_exact`].
/// `ag` (an acceleration, for example m/s²) is finite and not empty; `dt` > 0 and the
/// `periods` (each > 0) share one time unit; `zeta` >= 0; `out` holds a row per period.
/// With `ag` in m/s², `SD` is in m, `PSV` in m/s and `PSA` in m/s².
/// Common mistakes: a record in units of g with lengths expected in metres, and
/// frequencies passed as `periods`.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"ag"` when the record is empty or a value
/// is not finite; `"dt"` when the step is not finite and greater than 0; `"zeta"` when
/// the damping ratio is not finite and not negative; `"periods"` when the list is empty
/// or a period is not finite and greater than 0; `"out"` when the output has fewer rows
/// than `periods`. A period that makes `omega = 2 pi / T` or `omega^2` overflow is
/// `"omega"`, from `Sdof::from_period` or [`piecewise_peak`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::response_spectrum;
/// // A constant 1 m/s² for 1 s on an undamped system with a period of 1 s:
/// // the displacement peaks at twice the static value, so PSA = 2 m/s².
/// let ag = [1.0_f64; 101];
/// let mut out = [[0.0; 3]; 1];
/// response_spectrum(&ag, 0.01, 0.0, &[1.0], &mut out)?;
/// let [[sd, psv, psa]] = out;
/// assert!((psa - 2.0).abs() < 1e-11);
/// assert!((psv - core::f64::consts::TAU * sd).abs() < 1e-14);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// It needs no system: it makes one for each period with
/// [`Sdof::from_period`](crate::Sdof::from_period). Its engine is
/// [`piecewise_peak`]. To see the whole history of one system, use
/// [`piecewise_exact`](crate::piecewise_exact) with `-ag`. See the [response
/// spectrum](https://en.wikipedia.org/wiki/Response_spectrum).
///
/// # See also
///
/// - [`piecewise_peak`]: `SD` for one system (this function calls it).
/// - [`crate::piecewise_exact`]: every sample `[u, v, a]`, not only the peak.
/// - [`Sdof::from_period`]: how each period becomes a system.
/// - [`crate::srss`] and [`crate::cqc()`]: combine peak modal responses.
///
/// # Units and range
/// Units: `ag` length/time²; `dt`, `periods` time; `zeta` dimensionless; each row
/// `[SD, PSV, PSA]` is length, length/time, length/time².
/// Range: `ag` nonempty and finite; `dt` finite and > 0; `zeta` finite and >= 0; `periods`
/// nonempty, each finite and > 0; `out.len() >= periods.len()`.
///
/// # References
///
/// - Method: `docs/methods/spectrum.md#response_spectrum`
/// - Nigam and Jennings (1969), Calculation of response spectra from strong-motion earthquake records; see-also; locator: missing; not read.
/// - Status: complete (definition; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn response_spectrum<T: Float>(
    ag: &[T],
    dt: T,
    zeta: T,
    periods: &[T],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>> {
    check_ag(ag)?;
    check_positive("dt", dt)?;
    check_nonnegative("zeta", zeta)?;
    check_periods(periods)?;
    if out.len() < periods.len() {
        return Err(invalid("out", "must have at least one row per period"));
    }
    for (&period, row) in periods.iter().zip(out.iter_mut()) {
        let sys = Sdof::from_period(period, zeta)?;
        let sd = piecewise_peak(&sys, dt, ag)?;
        let w = sys.omega;
        *row = [sd, w * sd, w * (w * sd)];
        check_result("result", row.as_slice())?;
    }
    Ok(())
}

/// `ag` is not empty and every value is finite.
fn check_ag<T: Float>(ag: &[T]) -> Result<(), Error<T>> {
    let Some((first, rest)) = ag.split_first() else {
        return Err(invalid("ag", "must not be empty"));
    };
    check_finite("ag", *first)?;
    for value in rest {
        check_finite("ag", *value)?;
    }
    Ok(())
}

/// `periods` is not empty and every value is finite and greater than 0.
fn check_periods<T: Float>(periods: &[T]) -> Result<(), Error<T>> {
    let Some((first, rest)) = periods.split_first() else {
        return Err(invalid("periods", "must not be empty"));
    };
    check_positive("periods", *first)?;
    for value in rest {
        check_positive("periods", *value)?;
    }
    Ok(())
}

/// Relative velocity and total acceleration response spectrum `[SV, SA]`.
///
/// For each period, the exact sample history is computed from rest under `-ag`.
/// `SV` is `max |v|`; `SA` is `max |a + ag|`, equivalently the restoring
/// acceleration `max |2 zeta omega v + omega^2 u|`.
///
/// # Usage
///
/// Use it for peaks of relative velocity and total acceleration at the record
/// samples. The ground acceleration `ag` is linear between samples spaced by
/// `dt`; `periods` and `dt` share one time unit. With `ag` in m/s², `SV` is in
/// m/s and `SA` is in m/s². These differ from the pseudo quantities returned by
/// [`response_spectrum`]. Pass the ground acceleration itself; the function
/// applies the load `-ag` internally.
///
/// Provide at least `ag.len()` rows in `work` and `periods.len()` rows in `out`.
/// Each output row is `[SV, SA]` for the corresponding period. On success,
/// `work` holds `[u, v, a]` at each sample for the last period, where `a` is
/// relative acceleration. Extra buffer rows remain unchanged. No memory is
/// allocated, and peaks between samples or after the record are not included.
///
/// # Errors
///
/// Returns `InvalidInput` for an empty or non-finite `ag`, invalid `dt`,
/// invalid `zeta`, invalid periods, or insufficient `work` or `out` buffers.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::spectrum::response_spectrum_total;
/// let mut work = [[0.0; 3]; 2];
/// let mut out = [[0.0; 2]; 1];
/// response_spectrum_total(&[0.0_f64, 0.0], 0.01, 0.05, &[1.0], &mut work, &mut out)?;
/// assert_eq!(out[0], [0.0, 0.0]);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
///
/// - [`response_spectrum`]: spectral displacement, pseudo-velocity and pseudo-acceleration.
/// - [`crate::piecewise_exact`]: the relative response history for one system and a sampled load.
/// - [`Sdof::from_period`]: construct a system from its period and damping ratio.
///
/// # Units and range
/// Units: `ag` length/time², `dt` and `periods` time, `zeta` dimensionless; `SV` length/time,
/// `SA` length/time²; `work` rows `[length, length/time, length/time²]`.
/// Range: `ag` nonempty and finite; `dt` finite and > 0; `zeta` finite and >= 0; `periods`
/// nonempty, each finite and > 0; `work.len() >= ag.len()`; `out.len() >= periods.len()`.
///
/// # References
///
/// - Method: `docs/methods/spectrum.md#response_spectrum_total`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn response_spectrum_total<T: Float>(
    ag: &[T],
    dt: T,
    zeta: T,
    periods: &[T],
    work: &mut [[T; 3]],
    out: &mut [[T; 2]],
) -> Result<(), Error<T>> {
    check_ag(ag)?;
    check_positive("dt", dt)?;
    check_nonnegative("zeta", zeta)?;
    check_periods(periods)?;
    if work.len() < ag.len() {
        return Err(invalid("work", "must have at least one row per sample"));
    }
    if out.len() < periods.len() {
        return Err(invalid("out", "must have at least one row per period"));
    }
    for (&period, row) in periods.iter().zip(out.iter_mut()) {
        let sys = Sdof::from_period(period, zeta)?;
        let omega = sys.omega;
        let w2 = omega * omega;
        let damping = T::TWO * zeta * omega;
        let (ec, es) = transition(&sys, dt);
        let mut u = T::ZERO;
        let mut v = T::ZERO;
        let mut sv = T::ZERO;
        let mut sa = T::ZERO;
        let mut prev = ag.iter().next().copied().unwrap_or(T::ZERO);
        for (index, (&ground, sample)) in ag.iter().zip(work.iter_mut()).enumerate() {
            if index > 0 {
                let dp = -ground + prev;
                let up0 = -prev / w2 - T::TWO * (zeta * omega) * dp / (dt * w2 * w2);
                let vp = dp / (dt * w2);
                let x0 = u - up0;
                let y0 = v - vp;
                let un = up0 + dp / w2 + (ec * x0 + es * (y0 + zeta * omega * x0));
                let vn = vp + (ec * y0 - es * (zeta * omega * y0 + w2 * x0));
                u = un;
                v = vn;
            }
            let acceleration = -ground - damping * v - w2 * u;
            *sample = [u, v, acceleration];
            sv = sv.max(v.abs());
            sa = sa.max((acceleration + ground).abs());
            prev = ground;
        }
        *row = [sv, sa];
        check_result("result", &[sv, sa, u, v])?;
    }
    Ok(())
}
/// Peak displacement divided by yield displacement `yield_force / omega²`.
/// # Usage
/// Pass forces per unit mass, hardening in `[0,1]`, and `ag` sampled every `dt`.
/// Supply `ag.len()` scratch rows; starts from rest.
/// # Errors
/// `InvalidInput` for nonpositive/nonfinite yield force or step, invalid hardening,
/// empty/nonfinite `ag`, or short `work`. Checks precede writes.
/// # Examples
/// ```
/// use ricemath_dynamics::{Sdof, spectrum::ductility_demand};
/// let mu = ductility_demand(&Sdof::new(2.0, 0.05)?, 1.0, 0.0, 0.01, &[0.0; 2], &mut [[0.0; 4]; 2])?;
/// assert_eq!(mu, 0.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`yield_strength_for_ductility`], [`crate::newmark::newmark_bilinear`].
/// # Units and range
/// Units: `yield_force` force per unit mass (length/time²), `ag` length/time², `dt` time in
/// the time unit of `sys.omega`, `hardening` dimensionless; the result is dimensionless.
/// Range: `yield_force` finite and > 0; `hardening` finite in `[0, 1]`; `dt` finite and > 0;
/// `ag` nonempty and finite; `work.len() >= ag.len()`.
///
/// # References
///
/// - Method: `docs/methods/spectrum.md#ductility_demand`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn ductility_demand<T: Float>(
    sys: &Sdof<T>,
    yield_force: T,
    hardening: T,
    dt: T,
    ag: &[T],
    work: &mut [[T; 4]],
) -> Result<T, Error<T>> {
    check_positive("yield_force", yield_force)?;
    check_ductility(hardening, dt, ag, work)?;
    crate::newmark::newmark_bilinear(sys, yield_force, hardening, dt, ag, work)?;
    let peak = work
        .iter()
        .take(ag.len())
        .fold(T::ZERO, |p, &[u, ..]| p.max(u.abs()));
    let demand = peak / (yield_force / (sys.omega * sys.omega));
    check_result("result", &[demand])?;
    Ok(demand)
}
/// Yield force per unit mass for target ductility `mu >= 1`.
/// # Usage
/// Let `f0=omega²*elastic_peak`. Returns `f0` for `mu=1`; otherwise scans
/// `f0*(1-j/200)`, `j=1..199`, and bisects the first crossing for 60 halvings
/// or width <= `4*eps*f0`. Supply `ag.len()` scratch rows. Uses sample peaks.
/// # Errors
/// `InvalidInput` for nonfinite `mu` or `mu<1`, or inputs rejected by
/// [`ductility_demand`]. `NotConverged` for zero response or no grid crossing.
/// # Examples
/// ```
/// use ricemath_dynamics::{Sdof, spectrum::yield_strength_for_ductility};
/// let fy = yield_strength_for_ductility(&Sdof::new(2.0, 0.05)?, 1.0, 0.0, 0.01, &[1.0; 3], &mut [[0.0; 4]; 3])?;
/// assert!(fy > 0.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`ductility_demand`], [`constant_ductility_spectrum`].
/// # Units and range
/// Units: result force per unit mass (length/time²); `ag` length/time²; `dt` time in the time
/// unit of `sys.omega`; `mu` and `hardening` dimensionless.
/// Range: `mu` finite and >= 1; `hardening` finite in `[0, 1]`; `dt` finite and > 0; `ag`
/// nonempty and finite; `work.len() >= ag.len()`.
///
/// # References
///
/// - Method: `docs/methods/spectrum.md#yield_strength_for_ductility`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn yield_strength_for_ductility<T: Float>(
    sys: &Sdof<T>,
    mu: T,
    hardening: T,
    dt: T,
    ag: &[T],
    work: &mut [[T; 4]],
) -> Result<T, Error<T>> {
    check_finite("mu", mu)?;
    if mu < T::ONE {
        return Err(invalid("mu", "must be at least 1"));
    }
    check_ductility(hardening, dt, ag, work)?;
    let f0 = ductility_demand(sys, T::ONE, T::ONE, dt, ag, work)?;
    if f0 <= T::ZERO || !f0.is_finite() {
        return Err(Error::NotConverged { sweeps: 0 });
    }
    if mu == T::ONE {
        return Ok(f0);
    }
    let mut high = f0;
    for j in 1..200 {
        let mut low = f0 * (T::ONE - T::from_u32(j) / T::from_f64(200.0));
        if ductility_demand(sys, low, hardening, dt, ag, work)? >= mu {
            for _ in 0..60 {
                if high - low <= T::from_f64(4.0) * T::EPSILON * f0 {
                    break;
                }
                let mid = low + (high - low) * T::HALF;
                if ductility_demand(sys, mid, hardening, dt, ag, work)? >= mu {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            return Ok(low + (high - low) * T::HALF);
        }
        high = low;
    }
    Err(Error::NotConverged { sweeps: 199 })
}
/// Constant-ductility spectrum `[fy, fy/omega², f0/fy]` for each period.
/// # Usage
/// Supply `ag.len()` scratch rows and `periods.len()` output rows; no allocation.
/// # Errors
/// `InvalidInput` for empty/nonfinite `ag`, nonpositive/nonfinite `dt` or
/// periods, negative/nonfinite `zeta`, invalid `mu` or hardening, empty periods,
/// or short buffers. `NotConverged` may leave completed periods in `out`.
/// # Examples
/// ```
/// use ricemath_dynamics::spectrum::constant_ductility_spectrum;
/// let mut out = [[0.0; 3]; 1];
/// constant_ductility_spectrum(&[1.0_f64; 3], 0.01, 0.05, 1.0, 0.0, &[1.0], &mut [[0.0; 4]; 3], &mut out)?;
/// assert_eq!(out[0][2], 1.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`response_spectrum`], [`ductility_demand`].
/// # Units and range
/// Units: each row `[fy, fy/omega², f0/fy]` is force per unit mass (length/time²), length and
/// dimensionless; `ag` length/time²; `dt` and `periods` time; `zeta`, `mu`, `hardening`
/// dimensionless.
/// Range: `ag` nonempty and finite; `dt` finite and > 0; `zeta` finite and >= 0; `mu` finite
/// and >= 1; `hardening` finite in `[0, 1]`; `periods` nonempty, each finite and > 0;
/// `work.len() >= ag.len()`; `out.len() >= periods.len()`.
///
/// # References
///
/// - Method: `docs/methods/spectrum.md#constant_ductility_spectrum`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn constant_ductility_spectrum<T: Float>(
    ag: &[T],
    dt: T,
    zeta: T,
    mu: T,
    hardening: T,
    periods: &[T],
    work: &mut [[T; 4]],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>> {
    check_ag(ag)?;
    check_positive("dt", dt)?;
    check_nonnegative("zeta", zeta)?;
    check_finite("mu", mu)?;
    if mu < T::ONE {
        return Err(invalid("mu", "must be at least 1"));
    }
    check_finite("hardening", hardening)?;
    if hardening < T::ZERO || hardening > T::ONE {
        return Err(invalid("hardening", "must be in [0, 1]"));
    }
    check_periods(periods)?;
    if work.len() < ag.len() {
        return Err(invalid("work", "must have one row per sample"));
    }
    if out.len() < periods.len() {
        return Err(invalid("out", "must have one row per period"));
    }
    for (&period, row) in periods.iter().zip(out.iter_mut()) {
        let sys = Sdof::from_period(period, zeta)?;
        let fy = yield_strength_for_ductility(&sys, mu, hardening, dt, ag, work)?;
        let f0 = ductility_demand(&sys, T::ONE, T::ONE, dt, ag, work)?;
        *row = [fy, fy / (sys.omega * sys.omega), f0 / fy];
    }
    Ok(())
}
fn check_ductility<T: Float>(h: T, dt: T, ag: &[T], work: &[[T; 4]]) -> Result<(), Error<T>> {
    check_finite("hardening", h)?;
    if h < T::ZERO || h > T::ONE {
        return Err(invalid("hardening", "must be in [0, 1]"));
    }
    check_positive("dt", dt)?;
    check_ag(ag)?;
    if work.len() < ag.len() {
        return Err(invalid("work", "must have one row per sample"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_ductility;
    use crate::{Error, Float};

    fn rejects<T: Float>(result: Result<(), Error<T>>, expected: &str) {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected));
    }

    fn ductility_validation<T: Float>() {
        let ag = [T::ZERO, T::ONE];
        let work = [[T::ZERO; 4]; 2];
        // Given each hardening endpoint, valid inputs include both endpoints.
        for hardening in [T::ZERO, T::ONE] {
            assert!(check_ductility(hardening, T::ONE, &ag, &work).is_ok());
        }
        // Given invalid hardening, report it before any later invalid argument.
        for hardening in [
            -T::EPSILON,
            T::ONE + T::EPSILON,
            T::from_f64(f64::NAN),
            T::from_f64(f64::INFINITY),
        ] {
            rejects(check_ductility(hardening, T::ONE, &ag, &work), "hardening");
            rejects(check_ductility(hardening, T::ZERO, &[], &[]), "hardening");
        }
        // When successive arguments are invalid, name the first invalid input.
        rejects(check_ductility(T::ZERO, T::ZERO, &[], &[]), "dt");
        rejects(check_ductility(T::ZERO, T::ONE, &[], &[]), "ag");
        rejects(
            check_ductility(T::ZERO, T::ONE, &[T::from_f64(f64::NAN)], &work),
            "ag",
        );
        rejects(check_ductility(T::ZERO, T::ONE, &ag, &[]), "work");
        assert!(check_ductility(T::ZERO, T::ONE, &ag, &work).is_ok());
    }

    #[test]
    fn check_ductility_limits_and_order() {
        ductility_validation::<f32>();
        ductility_validation::<f64>();
    }
}
