//! The exact solution of a linear SDOF system for a load that is linear between samples
//! (piecewise exact method), and the peak displacement from rest.
//!
//! [`piecewise_exact`] writes every sample `[u, v, a]`; [`piecewise_peak`] returns the largest
//! absolute displacement from rest. Replay and route P tests are in `tests/piecewise.rs`; the
//! formulas and validation routes are in `spec/piecewise.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn piecewise_exact<T: Float>(sys: &Sdof<T>, dt: T, p: &[T], init: [T; 2], out: &mut [[T; 3]]) -> Result<(), Error<T>>
//! pub fn piecewise_peak<T: Float>(sys: &Sdof<T>, dt: T, p: &[T]) -> Result<T, Error<T>>
//! ```
//!
//! Between two samples the load is `p_i + (p_(i+1) - p_i) tau / dt`. The particular solution is
//! `(p_i + dp tau / dt) / w2 - 2 s dp / (dt w2^2)`; the rest is a free vibration. Get
//! `(ec, es) = crate::free::transition(sys, dt)` once (seed, crate-internal: `E C` and `E S`
//! at `dt`), then (`s = zeta * omega`, `w2 = omega * omega`):
//!
//! ```text
//! out[0] = [u0, v0, p[0] - 2 * s * v0 - w2 * u0]
//! for i in 0 .. n - 1:
//!     dp = p[i+1] - p[i]
//!     up0 = p[i] / w2 - 2 * s * dp / (dt * w2 * w2);  vp = dp / (dt * w2)
//!     x0 = u - up0;  y0 = v - vp
//!     u = up0 + dp / w2 + (ec * x0 + es * (y0 + s * x0))
//!     v = vp + (ec * y0 - es * (s * y0 + w2 * x0))
//!     out[i+1] = [u, v, p[i+1] - 2 * s * v - w2 * u]
//! ```
//!
//! `piecewise_peak` runs the same steps from rest (`u0 = v0 = 0`) without an output slice and
//! gives `max |u_i|` over every sample (the response spectrum row calls it).
//!
//! Inputs, in this order: `dt` finite and > 0 (`InvalidInput` `"dt"`); `p` not empty, each
//! value finite (`"p"`); `init` finite (`"u0"`, `"v0"`); `out.len() >= p.len()` (`"out"`).
//!
//! Fixture rows: `piecewise_exact` (`args` = `omega,zeta,dt,u0,v0,n`, `record`, `index` =
//! `3 * i + c`, the case `short_out` passes `n - 1` rows) and `piecewise_peak` (`args` =
//! `omega,zeta,dt,n`, `index` 0).
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.

use crate::error::{
    Error, check_finite, check_nonnegative, check_positive, check_result, check_result_rows,
    invalid,
};
use crate::float::Float;
use crate::free::transition;
use crate::system::Sdof;

/// Exact samples `[u, v, a]` for a load that is linear between samples.
/// Use it to get the whole motion of a system at every time step under a load that you give as
/// a list of numbers, for example a measured force or a ground record.
///
/// On each step the load goes from `p_i` to `p_{i+1}` with slope `dp / dt`
/// (`dp = p_{i+1} - p_i`). The particular solution is
/// `up = (p_i + dp tau / dt) / omega^2 - 2 sigma dp / (dt omega^4)`
/// (`sigma = zeta omega`), and the rest of the step is the free vibration from
/// `u - up(0)`, `v - up'(0)`. With `(ec, es)` the free-vibration factors at `dt`
/// and `w2 = omega^2`, one step is
///
/// ```text
/// up0 = p_i / w2 - 2 sigma dp / (dt w2^2);  vp = dp / (dt w2)
/// u = up0 + dp / w2 + ec (u - up0) + es (v - vp + sigma (u - up0))
/// v = vp + ec (v - vp) - es (sigma (v - vp) + w2 (u - up0))
/// a = p - 2 sigma v - w2 u
/// ```
///
/// `dt` must be finite and greater than 0. `p` must not be empty, and every
/// value must be finite. `init` is `[u0, v0]`, both finite. `out` must have at
/// least `p.len()` rows; row `i` is replaced by `[u_i, v_i, a_i]`. Rows past
/// the load are left unchanged.
///
/// # Usage
///
/// Use it for a sampled load that is linear between samples, for every `zeta` and step
/// size. If only the peak displacement from rest is needed, use
/// [`piecewise_peak`].
/// `dt` is in the time unit of `omega` (radians per unit time); `p` is force per unit mass
/// (`-ag` for ground motion). Giving a force, or `ag` without the minus sign, is a common mistake.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"dt"` when the step is not
/// finite and greater than 0; `"p"` when the load is empty or a value is not
/// finite; `"u0"` or `"v0"` when that initial value is not finite; `"out"` when
/// the output has fewer rows than the load; `"omega"` when `omega^2` overflows,
/// before writing output.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, piecewise_exact};
/// let sys = Sdof::new(2.0_f64, 0.0).unwrap();
/// let mut out = [[0.0; 3]; 3];
/// // A constant load from rest: u = (p / omega^2) (1 - cos(omega t)).
/// piecewise_exact(&sys, 0.1, &[4.0; 3], [0.0, 0.0], &mut out).unwrap();
/// assert!((out[2][0] - (1.0 - 0.4_f64.cos())).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Make the system with [`Sdof::new`](crate::Sdof::new) first.
/// [`piecewise_peak`] gives only the largest displacement.
/// [`newmark`](fn@crate::newmark) and [`central_difference`](crate::central_difference) are
/// other step-by-step methods. [`response_spectrum`](crate::response_spectrum) repeats the peak
/// for many periods. The load is a [piecewise linear
/// function](https://en.wikipedia.org/wiki/Piecewise_linear_function) of time.
///
/// # See also
///
/// - [`piecewise_peak`]: the peak from rest, without an output slice.
/// - [`newmark`](fn@crate::newmark): approximate implicit step.
/// - [`central_difference`](crate::central_difference): approximate explicit step.
/// - [`response_spectrum`](crate::response_spectrum): peaks over a list of periods.
///
/// # Units and range
/// Units: `dt` time; `p` force per unit mass (length/time²); `init` `[length, length/time]`;
/// `out` rows `[u, v, a]` in length, length/time, length/time².
/// Range: `dt` finite and > 0; `p` nonempty and finite; `u0`, `v0` finite;
/// `out.len() >= p.len()`.
///
/// # References
///
/// - Method: `docs/methods/piecewise.md#piecewise_exact`
/// - Nigam and Jennings (1969), Calculation of response spectra from strong-motion earthquake records; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn piecewise_exact<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    p: &[T],
    init: [T; 2],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>> {
    check_positive("dt", dt)?;
    check_load(p)?;
    let [u0, v0] = init;
    check_finite("u0", u0)?;
    check_finite("v0", v0)?;
    if out.len() < p.len() {
        return Err(invalid("out", "must have at least one row per sample"));
    }
    if !(sys.omega * sys.omega).is_finite() {
        return Err(invalid("omega", "omega squared must be finite"));
    }
    let Some((&p0, rest)) = p.split_first() else {
        return Err(invalid("p", "must not be empty"));
    };
    let Some((head, tail)) = out.split_first_mut() else {
        return Err(invalid("out", "must have at least one row per sample"));
    };
    let step = Step::new(sys, dt);
    let mut u = u0;
    let mut v = v0;
    *head = [u, v, step.acceleration(p0, u, v)];
    let mut prev = p0;
    for (&next, row) in rest.iter().zip(tail.iter_mut()) {
        let (un, vn) = step.advance(prev, next, u, v);
        let an = step.acceleration(next, un, vn);
        u = un;
        v = vn;
        *row = [un, vn, an];
        prev = next;
    }
    check_result_rows("result", out.get(..p.len()).unwrap_or_default())
}

/// Largest absolute displacement from rest under a load linear between samples.
/// Use it to get the largest displacement of a system that starts at rest under a load that you
/// give as a list, when you do not need the whole history.
///
/// Runs the same steps as [`piecewise_exact`] with `u0 = v0 = 0` and returns
/// `max |u_i|` over every sample (the value the response spectrum asks for).
/// `dt` must be finite and greater than 0. `p` must not be empty, and every
/// value must be finite.
///
/// # Usage
///
/// Use it for only `max |u|` from rest at the samples; for the history or a nonzero start
/// use [`piecewise_exact`].
/// `p` is force per unit mass (`-ag` for ground motion); `dt` is in the time unit of `omega`.
/// A common mistake is to stop the record too early: a peak after the last sample is not
/// seen (add zeros for the free vibration), and neither is one between samples.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"dt"` when the step is not
/// finite and greater than 0; `"p"` when the load is empty or a value is not
/// finite; `"omega"` when `omega^2` overflows.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, piecewise_peak};
/// let sys = Sdof::new(2.0_f64, 0.0).unwrap();
/// // A constant load from rest: the displacement still rises at t = 0.2.
/// let peak = piecewise_peak(&sys, 0.1, &[4.0; 3]).unwrap();
/// assert!((peak - (1.0 - 0.4_f64.cos())).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It runs the same steps as [`piecewise_exact`] and needs no output
/// list. [`response_spectrum`](crate::response_spectrum) calls it once for each period.
///
/// # See also
///
/// - [`piecewise_exact`]: every sample `[u, v, a]`.
/// - [`response_spectrum`](crate::response_spectrum): this peak for a list of periods.
///
/// # Units and range
/// Units: `dt` time; `p` force per unit mass (length/time²); the result is length.
/// Range: `dt` finite and > 0; `p` nonempty and finite; the result is >= 0.
///
/// # References
///
/// - Method: `docs/methods/piecewise.md#piecewise_peak`
/// - Nigam and Jennings (1969), Calculation of response spectra from strong-motion earthquake records; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn piecewise_peak<T: Float>(sys: &Sdof<T>, dt: T, p: &[T]) -> Result<T, Error<T>> {
    check_positive("dt", dt)?;
    check_load(p)?;
    if !(sys.omega * sys.omega).is_finite() {
        return Err(invalid("omega", "omega squared must be finite"));
    }
    let Some((&p0, rest)) = p.split_first() else {
        return Err(invalid("p", "must not be empty"));
    };
    let step = Step::new(sys, dt);
    let mut u = T::ZERO;
    let mut v = T::ZERO;
    // The sample at rest is `u = 0`, so the peak starts at 0.
    let mut peak = T::ZERO;
    let mut prev = p0;
    for &next in rest {
        let (un, vn) = step.advance(prev, next, u, v);
        u = un;
        v = vn;
        peak = peak.max(u.abs());
        prev = next;
    }
    check_result("result", &[peak, u, v])?;
    Ok(peak)
}

/// Energy balance per unit mass at every sample, from rest, for the ground record `ag`.
///
/// The relative response to the load `-ag` is the piecewise exact step of this module. Row `i`
/// of `out` is `[E_K, E_D, E_S, E_I]` at sample `i`: `E_K = v^2 / 2`, `E_S = omega^2 u^2 / 2`,
/// `E_D` and `E_I` are trapezoid sums, `E_D(i) = E_D(i-1) + dt (d_(i-1) + d_i) / 2` with
/// `d = 2 zeta omega v^2`, and `E_I(i) = E_I(i-1) - dt (ag_(i-1) v_(i-1) + ag_i v_i) / 2`. Row 0
/// is all zero. The balance `E_I - (E_K + E_D + E_S)` is the trapezoid error, of order `dt^2`.
///
/// # Usage
///
/// Use it for the energy balance history of a system under a ground record. `ag` is the ground
/// acceleration (not its negative); `dt` is in the time unit of `omega`. Energies are per unit
/// mass. The input energy is relative (it uses the relative velocity). A common mistake is to
/// read the balance as exact: it closes to the trapezoid error only.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"dt"` when the step is not finite and greater
/// than 0; `"ag"` when the record is empty or a value is not finite; `"out"` when the output
/// has fewer rows than the record. `out` is unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::Sdof;
/// use ricemath_dynamics::piecewise::energy_history;
/// let sys = Sdof::new(2.0_f64, 0.0).unwrap();
/// let mut out = [[0.0; 4]; 3];
/// energy_history(&sys, 0.1, &[1.0; 3], &mut out).unwrap();
/// assert_eq!(out[0], [0.0; 4]);
/// assert!(out[2][3] > 0.0);
/// ```
///
/// # See also
///
/// - [`input_energy_spectrum`]: the peak input energy over a list of periods.
/// - [`piecewise_exact`]: the displacement and velocity history.
///
/// # Units and range
/// Units: `dt` time; the load or `ag` length/time²; each energy per unit mass is
/// length²/time².
/// Range: `dt` finite and > 0; the record nonempty and finite; `out` one row per sample.
///
/// # References
///
/// - Method: `docs/methods/piecewise.md#energy_history`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn energy_history<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    ag: &[T],
    out: &mut [[T; 4]],
) -> Result<(), Error<T>> {
    check_positive("dt", dt)?;
    check_record(ag)?;
    if out.len() < ag.len() {
        return Err(invalid("out", "must have at least one row per sample"));
    }
    let mut rows = out.iter_mut();
    energy_walk(sys, dt, ag, |row| {
        if let Some(slot) = rows.next() {
            *slot = row;
        }
    });
    check_result_rows("result", out.get(..ag.len()).unwrap_or_default())
}

/// Peak input energy and equivalent velocity of a ground record, for a list of periods.
///
/// Row `j` of `out` is `[max_i E_I, sqrt(2 max_i E_I)]` of [`energy_history`] for the period
/// `periods[j]` and the damping ratio `zeta`; the second value is the equivalent velocity. The
/// peak starts at 0 (row 0 of the history).
///
/// # Usage
///
/// Use it for the input energy spectrum of a record. `ag` is the ground acceleration; `dt` and
/// the periods are in one time unit. Energies are per unit mass. A common mistake is to pass
/// frequencies instead of periods.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"ag"` when the record is empty or a value is not
/// finite; `"dt"` when the step is not finite and greater than 0; `"zeta"` when the damping
/// ratio is not finite or is negative; `"periods"` when the list is empty or a period is not
/// finite and greater than 0; `"out"` when the output has fewer rows than `periods`. A period
/// that makes `omega = 2 pi / T` overflow is `"omega"`. `out` is unchanged on an error from the
/// checks.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::piecewise::input_energy_spectrum;
/// let mut out = [[0.0; 2]; 1];
/// input_energy_spectrum(&[0.0, 1.0, 0.0, -1.0, 0.0], 0.1, 0.05, &[0.5], &mut out).unwrap();
/// assert!(out[0][0] > 0.0 && out[0][1] > 0.0);
/// ```
///
/// # See also
///
/// - [`energy_history`]: the energy history of one system.
/// - [`response_spectrum`](crate::response_spectrum): displacement, velocity and acceleration peaks.
///
/// # Units and range
/// Units: `ag` length/time²; `dt`, `periods` time; `zeta` dimensionless; input energy per
/// unit mass length²/time², its equivalent velocity length/time.
/// Range: `dt` finite and > 0; `zeta` finite and >= 0; `periods` nonempty, each finite and
/// > 0; `ag` nonempty and finite; `out.len() >= periods.len()`.
///
/// # References
///
/// - Method: `docs/methods/piecewise.md#input_energy_spectrum`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn input_energy_spectrum<T: Float>(
    ag: &[T],
    dt: T,
    zeta: T,
    periods: &[T],
    out: &mut [[T; 2]],
) -> Result<(), Error<T>> {
    check_record(ag)?;
    check_positive("dt", dt)?;
    check_nonnegative("zeta", zeta)?;
    let Some((first, rest)) = periods.split_first() else {
        return Err(invalid("periods", "must not be empty"));
    };
    check_positive("periods", *first)?;
    for period in rest {
        check_positive("periods", *period)?;
    }
    if out.len() < periods.len() {
        return Err(invalid("out", "must have at least one row per period"));
    }
    for (&period, row) in periods.iter().zip(out.iter_mut()) {
        let sys = Sdof::from_period(period, zeta)?;
        let mut peak = T::ZERO;
        energy_walk(&sys, dt, ag, |energy| peak = peak.max(energy[3]));
        *row = [peak, (T::TWO * peak).sqrt()];
    }
    check_result_rows("result", out.get(..periods.len()).unwrap_or_default())
}

/// Calls `emit` with `[E_K, E_D, E_S, E_I]` of every sample of `ag` (at least one value).
fn energy_walk<T: Float>(sys: &Sdof<T>, dt: T, ag: &[T], mut emit: impl FnMut([T; 4])) {
    let step = Step::new(sys, dt);
    let damping = T::TWO * step.s;
    let mut u = T::ZERO;
    let mut v = T::ZERO;
    let (mut ed, mut ei) = (T::ZERO, T::ZERO);
    let mut prev: Option<(T, T)> = None;
    for &ground in ag {
        if let Some((pg, pv)) = prev {
            let (un, vn) = step.advance(-pg, -ground, u, v);
            u = un;
            v = vn;
            let d_old = damping * pv * pv;
            let d_new = damping * v * v;
            ed = ed + dt * (d_old + d_new) / T::TWO;
            ei = ei - dt * (pg * pv + ground * v) / T::TWO;
        }
        let ek = v * v / T::TWO;
        let es = step.w2 * u * u / T::TWO;
        emit([ek, ed, es, ei]);
        prev = Some((ground, v));
    }
}

/// `ag` is not empty and every value is finite.
fn check_record<T: Float>(ag: &[T]) -> Result<(), Error<T>> {
    let Some((first, rest)) = ag.split_first() else {
        return Err(invalid("ag", "must not be empty"));
    };
    check_finite("ag", *first)?;
    for value in rest {
        check_finite("ag", *value)?;
    }
    Ok(())
}

/// `p` is not empty and every value is finite.
fn check_load<T: Float>(p: &[T]) -> Result<(), Error<T>> {
    let Some((first, rest)) = p.split_first() else {
        return Err(invalid("p", "must not be empty"));
    };
    check_finite("p", *first)?;
    for value in rest {
        check_finite("p", *value)?;
    }
    Ok(())
}

/// Coefficients of one exact step. The arithmetic is the module-doc order; the
/// fixture bounds were measured with it, so it is not rearranged.
struct Step<T> {
    /// `(E C, E S)` at `dt`.
    factors: (T, T),
    /// `zeta * omega`.
    s: T,
    /// `omega * omega`.
    w2: T,
    dt: T,
}

impl<T: Float> Step<T> {
    fn new(sys: &Sdof<T>, dt: T) -> Self {
        Self {
            factors: transition(sys, dt),
            s: sys.zeta * sys.omega,
            w2: sys.omega * sys.omega,
            dt,
        }
    }

    fn acceleration(&self, load: T, u: T, v: T) -> T {
        load - T::TWO * self.s * v - self.w2 * u
    }

    /// The state `(u, v)` at the end of the step from `prev` to `next`.
    fn advance(&self, prev: T, next: T, u: T, v: T) -> (T, T) {
        let (ec, es) = self.factors;
        let dp = next - prev;
        let up0 = prev / self.w2 - T::TWO * self.s * dp / (self.dt * self.w2 * self.w2);
        let vp = dp / (self.dt * self.w2);
        let x0 = u - up0;
        let y0 = v - vp;
        let un = up0 + dp / self.w2 + (ec * x0 + es * (y0 + self.s * x0));
        let vn = vp + (ec * y0 - es * (self.s * y0 + self.w2 * x0));
        (un, vn)
    }
}
