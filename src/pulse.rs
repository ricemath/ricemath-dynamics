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

use crate::error::{Error, check_nonnegative, check_positive};
use crate::float::Float;
use crate::free::free_response;
use crate::system::Sdof;

/// Response `[u, v]` from rest to a unit step, per unit static deflection.
///
/// With `[uf, vf, _] = free_response(sys, -1, 0, t)`, the response is
/// `[1 + uf, vf]`. Time `t` must be finite and nonnegative.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"t"` for an invalid time, or propagates an
/// error from the free response if its state is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_dynamics::{Sdof, pulse::step_response};
/// let sys = Sdof::new(2.0_f64, 0.0).unwrap();
/// let [u, v] = step_response(&sys, core::f64::consts::PI / 2.0).unwrap();
/// assert!((u - 2.0).abs() < 1e-14 && v.abs() < 1e-14);
/// ```
pub fn step_response<T: Float>(sys: &Sdof<T>, t: T) -> Result<[T; 2], Error<T>> {
    check_nonnegative("t", t)?;
    let [u, v, _] = free_response(sys, -T::ONE, T::ZERO, t)?;
    Ok([T::ONE + u, v])
}

/// Response `[u, v]` from rest to a rectangular pulse of duration `td`.
///
/// The response equals `step_response(sys, t)` for `t <= td`; afterward it is
/// the free vibration from the step state at `td`, evaluated at `t - td`.
/// Displacement is per unit static deflection. Duration `td` must be finite and
/// positive, and time `t` must be finite and nonnegative.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"td"` or `"t"` for invalid inputs, checked
/// in that order. Propagates errors from the step and free responses.
///
/// # Example
///
/// ```
/// use ricemath_dynamics::{Sdof, pulse::rectangular_pulse_response};
/// let sys = Sdof::new(2.0_f64, 0.0).unwrap();
/// // A pulse lasting one undamped period leaves the system at rest.
/// let [u, v] = rectangular_pulse_response(&sys, core::f64::consts::PI, 4.0).unwrap();
/// assert!(u.abs() < 1e-14 && v.abs() < 1e-14);
/// ```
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
///
/// For `t <= tr`, add `[(t - 2 zeta / omega) / tr, 1 / tr]` to the free
/// response from `[2 zeta / (omega tr), -1 / tr]`. After `tr`, use
/// `[1 + uf, vf]`, where the free response starts from `[u(tr) - 1, v(tr)]`
/// and runs for `t - tr`. Displacement is per unit static deflection.
/// Duration `tr` must be finite and positive; time `t` finite and nonnegative.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"tr"` or `"t"` for invalid inputs, checked
/// in that order. Propagates errors from the free response, including when the
/// ramp's initial free state is not finite in the type.
///
/// # Example
///
/// ```
/// use ricemath_dynamics::{Sdof, pulse::ramp_step_response};
/// let sys = Sdof::new(2.0_f64, 0.05).unwrap();
/// let [u, v] = ramp_step_response(&sys, 0.5, 0.0).unwrap();
/// assert!(u.abs() < 1e-14 && v.abs() < 1e-14);
/// ```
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
