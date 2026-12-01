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

use crate::error::{Error, check_finite, check_positive, invalid};
use crate::float::Float;
use crate::free::transition;
use crate::system::Sdof;

/// Exact samples `[u, v, a]` for a load that is linear between samples.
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
/// [`piecewise_peak`](crate::piecewise_peak).
/// `dt` is in the time unit of `omega` (radians per unit time); `p` is force per unit mass
/// (`-ag` for ground motion). Giving a force, or `ag` without the minus sign, is a common mistake.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"dt"` when the step is not
/// finite and greater than 0; `"p"` when the load is empty or a value is not
/// finite; `"u0"` or `"v0"` when that initial value is not finite; `"out"` when
/// the output has fewer rows than the load.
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
/// # See also
///
/// - [`piecewise_peak`](crate::piecewise_peak): the peak from rest, without an output slice.
/// - [`newmark`](fn@crate::newmark): approximate implicit step.
/// - [`central_difference`](crate::central_difference): approximate explicit step.
/// - [`response_spectrum`](crate::response_spectrum): peaks over a list of periods.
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
    Ok(())
}

/// Largest absolute displacement from rest under a load linear between samples.
///
/// Runs the same steps as [`piecewise_exact`] with `u0 = v0 = 0` and returns
/// `max |u_i|` over every sample (the value the response spectrum asks for).
/// `dt` must be finite and greater than 0. `p` must not be empty, and every
/// value must be finite.
///
/// # Usage
///
/// Use it for only `max |u|` from rest at the samples; for the history or a nonzero start
/// use [`piecewise_exact`](crate::piecewise_exact).
/// `p` is force per unit mass (`-ag` for ground motion); `dt` is in the time unit of `omega`.
/// A common mistake is to stop the record too early: a peak after the last sample is not
/// seen (add zeros for the free vibration), and neither is one between samples.
///
/// # Errors
///
/// `InvalidInput`, checked in argument order: `"dt"` when the step is not
/// finite and greater than 0; `"p"` when the load is empty or a value is not
/// finite.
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
/// # See also
///
/// - [`piecewise_exact`](crate::piecewise_exact): every sample `[u, v, a]`.
/// - [`response_spectrum`](crate::response_spectrum): this peak for a list of periods.
pub fn piecewise_peak<T: Float>(sys: &Sdof<T>, dt: T, p: &[T]) -> Result<T, Error<T>> {
    check_positive("dt", dt)?;
    check_load(p)?;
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
    Ok(peak)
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
