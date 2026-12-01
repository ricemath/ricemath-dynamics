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
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"ag"` when the record is empty or a value
/// is not finite; `"dt"` when the step is not finite and greater than 0; `"zeta"` when
/// the damping ratio is not finite and not negative; `"periods"` when the list is empty
/// or a period is not finite and greater than 0; `"out"` when the output has fewer rows
/// than `periods`. A period that makes `omega = 2 pi / T` overflow is `"omega"`, from
/// `Sdof::from_period`.
///
/// # Example
///
/// ```
/// use ricemath_dynamics::spectrum::response_spectrum;
/// let mut out = [[0.0; 3]; 1];
/// response_spectrum(&[0.0_f64, 0.0], 0.01, 0.05, &[1.0], &mut out).unwrap();
/// assert!(out[0][0].abs() < 1e-15);
/// assert!(out[0][1].abs() < 1e-15 && out[0][2].abs() < 1e-15);
/// ```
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
