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

use crate::error::{Error, check_finite, check_nonnegative, check_positive, invalid};
use crate::float::Float;
use crate::free::transition;
use crate::piecewise::piecewise_peak;
use crate::system::Sdof;

/// The elastic response spectrum `[SD, PSV, PSA]` of a ground acceleration record.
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
/// than `periods`. A period that makes `omega = 2 pi / T` overflow is `"omega"`, from
/// `Sdof::from_period`.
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
/// # See also
///
/// - [`piecewise_peak`]: `SD` for one system (this function calls it).
/// - [`crate::piecewise_exact`]: every sample `[u, v, a]`, not only the peak.
/// - [`Sdof::from_period`]: how each period becomes a system.
/// - [`crate::srss`] and [`crate::cqc()`]: combine peak modal responses.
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
    }
    Ok(())
}

/// Peak displacement divided by yield displacement `yield_force / omega²`.
///
/// # Usage
/// Pass forces per unit mass, hardening in `[0,1]`, and `ag` sampled every `dt`.
/// `work` needs at least `ag.len()` rows; extra rows remain unchanged. Uses
/// average-acceleration bilinear Newmark from rest; the sign of `ag` is immaterial.
/// # Errors
/// Returns `InvalidInput` for nonpositive or nonfinite `yield_force` or `dt`,
/// hardening outside `[0,1]`, empty/nonfinite `ag`, or insufficient `work`.
/// # Examples
/// ```
/// use ricemath_dynamics::{Sdof, spectrum::ductility_demand};
/// let mut work = [[0.0; 4]; 2];
/// assert_eq!(ductility_demand(&Sdof::new(2.0, 0.05)?, 1.0, 0.0,
///     0.01, &[0.0, 0.0], &mut work)?, 0.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`yield_strength_for_ductility`], [`crate::newmark::newmark_bilinear`].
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
    Ok(peak / (yield_force / (sys.omega * sys.omega)))
}

/// Yield force per unit mass for target ductility `mu >= 1`.
///
/// # Usage
/// `work` is scratch space with at least `ag.len()` rows. Let `f0` be the
/// elastic peak displacement times `omega²`. For `mu=1`, returns `f0`.
/// Otherwise scans `f0*(1-j/200)`, `j=1..199`, and bisects the first crossing
/// for 60 halvings or until width <= `4*eps*f0`. No monotonicity is assumed
/// beyond the selected crossing. Only sample peaks during the record count.
/// # Errors
/// `InvalidInput` for nonfinite `mu` or `mu < 1`, and the same input errors
/// as [`ductility_demand`]. `NotConverged` for zero elastic response or no
/// crossing in the scan. Checks inputs before writing scratch space.
/// # Examples
/// ```
/// use ricemath_dynamics::{Sdof, spectrum::yield_strength_for_ductility};
/// let mut work = [[0.0; 4]; 3];
/// let fy = yield_strength_for_ductility(&Sdof::new(2.0, 0.05)?, 1.0,
///     0.0, 0.01, &[0.0, 1.0, 0.0], &mut work)?;
/// assert!(fy > 0.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`ductility_demand`], [`constant_ductility_spectrum`].
pub fn yield_strength_for_ductility<T: Float>(
    sys: &Sdof<T>,
    mu: T,
    hardening: T,
    dt: T,
    ag: &[T],
    work: &mut [[T; 4]],
) -> Result<T, Error<T>> {
    check_mu(mu)?;
    check_ductility(hardening, dt, ag, work)?;
    let f0 = elastic_strength(sys, dt, ag, work)?;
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

/// Constant-ductility spectrum: `[yield_force, yield_displacement, reduction]`.
///
/// # Usage
/// For each period returns `[fy, fy/omega², f0/fy]` using
/// [`yield_strength_for_ductility`]. Supply `ag.len()` scratch rows and
/// `periods.len()` output rows. Extra rows remain unchanged; no allocation.
/// # Errors
/// `InvalidInput` for empty/nonfinite `ag`, nonpositive/nonfinite `dt`,
/// negative/nonfinite `zeta`, invalid `mu` or hardening, invalid/empty periods,
/// or short `work`/`out`. `NotConverged` when a strength cannot be found.
/// Output may contain completed periods if a later period fails to converge.
/// # Examples
/// ```
/// use ricemath_dynamics::spectrum::constant_ductility_spectrum;
/// let mut work = [[0.0; 4]; 3];
/// let mut out = [[0.0; 3]; 1];
/// constant_ductility_spectrum(&[0.0_f64, 1.0, 0.0], 0.01, 0.05,
///     1.0, 0.0, &[1.0], &mut work, &mut out)?;
/// assert_eq!(out[0][2], 1.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`response_spectrum`], [`ductility_demand`].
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
    check_mu(mu)?;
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
        let f0 = elastic_strength(&sys, dt, ag, work)?;
        *row = [fy, fy / (sys.omega * sys.omega), f0 / fy];
    }
    Ok(())
}

fn check_mu<T: Float>(mu: T) -> Result<(), Error<T>> {
    check_finite("mu", mu)?;
    if mu < T::ONE {
        return Err(invalid("mu", "must be at least 1"));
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

fn elastic_strength<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    ag: &[T],
    work: &mut [[T; 4]],
) -> Result<T, Error<T>> {
    crate::newmark::newmark_bilinear(sys, T::ONE, T::ONE, dt, ag, work)?;
    let peak = work
        .iter()
        .take(ag.len())
        .fold(T::ZERO, |p, &[u, ..]| p.max(u.abs()));
    let f0 = (sys.omega * sys.omega) * peak;
    if f0 > T::ZERO && f0.is_finite() {
        Ok(f0)
    } else {
        Err(Error::NotConverged { sweeps: 0 })
    }
}
