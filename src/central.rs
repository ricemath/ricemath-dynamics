//! The central difference time-step method (explicit) for a linear SDOF system.
//!
//! The load `p` (force per unit mass, or `-ag`) is sampled at `t_i = i dt`. [`central_difference`]
//! writes `out[i] = [u_i, v_i, a_i]` for `i < n` (`n = p.len()`). The method is stable only for
//! `omega * dt < 2`. With `s = zeta * omega` and `w2 = omega * omega`, the operation order (the
//! fixture bounds were measured with it) is
//!
//! ```text
//! a = p[0] - 2 * s * v0 - w2 * u0;  out[0] = [u0, v0, a]
//! um = u0 - dt * v0 + dt * dt / 2 * a          (u at t = -dt)
//! kh = 1 / (dt * dt) + s / dt;  ca = 1 / (dt * dt) - s / dt;  cb = w2 - 2 / (dt * dt)
//! u = u0
//! for i in 0 .. n:
//!     un = (p[i] - ca * um - cb * u) / kh      (u at t_(i+1))
//!     i >= 1: out[i] = [u, (un - um) / (2 * dt), (un - 2 * u + um) / (dt * dt)]
//!     (um, u) = (u, un)
//! ```
//!
//! `out[0]` is the start state. Each later sample uses central differences, so the last sample
//! needs the displacement one step past `t_(n-1)`.

use crate::error::{Error, check_finite, check_positive, check_result_rows, invalid};
use crate::float::Float;
use crate::system::Sdof;

/// Central-difference samples of a linear SDOF system under the load `p`.
/// Use it for a fast step-by-step solution when the time step is small; it refuses a step that
/// would give wrong answers.
///
/// `sys` is the system, `dt` the time step, `p` the load per unit mass at `t_i = i dt`,
/// `init` the start state `[u0, v0]`, and `out` the rows `[u_i, v_i, a_i]`. The method is
/// explicit and stable only for `omega * dt < 2`. With `s = zeta * omega` and
/// `w2 = omega * omega`:
///
/// ```text
/// a = p[0] - 2 * s * v0 - w2 * u0;  out[0] = [u0, v0, a]
/// um = u0 - dt * v0 + dt * dt / 2 * a
/// kh = 1 / (dt * dt) + s / dt;  ca = 1 / (dt * dt) - s / dt;  cb = w2 - 2 / (dt * dt)
/// u = u0
/// for i in 0 .. n:
///     un = (p[i] - ca * um - cb * u) / kh
///     i >= 1: out[i] = [u, (un - um) / (2 * dt), (un - 2 * u + um) / (dt * dt)]
///     (um, u) = (u, un)
/// ```
///
/// `dt` must be finite and > 0, `p` must be non-empty with every value finite, `u0` and `v0`
/// must be finite, and `out` must hold at least `p.len()` rows. Rows past `p.len()` are left
/// unchanged. The function allocates nothing.
///
/// # Usage
///
/// Use it for an explicit step with `omega * dt < 2`. For a larger step use
/// [`newmark`](fn@crate::newmark) (average acceleration); for the exact response to a
/// piecewise linear load use [`piecewise_exact`](crate::piecewise_exact).
/// Give `omega` in radians per unit time, `dt` in the same time unit, and `p` as force per
/// unit mass (`-ag` for ground motion), not as force. A common mistake is to give `omega`
/// as a frequency in cycles per unit time.
///
/// # Errors
///
/// Inputs are checked in this order: `InvalidInput` `"dt"` when `dt` is not finite and > 0;
/// `"p"` when `p` is empty or a value is not finite; `"u0"` or `"v0"` when that value is not
/// finite; `"out"` when `out.len() < p.len()`. Then `omega * dt >= 2` gives
/// [`Error::Unstable`] with `limit` equal to `2 / omega`, and `omega^2` overflow gives
/// `InvalidInput` `"omega"`, before writing output.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Sdof, central_difference};
/// let sys = Sdof::new(1.0_f64, 0.0).unwrap();
/// let mut out = [[0.0; 3]; 2];
/// // omega * dt = 0.5, inside the stable range.
/// central_difference(&sys, 0.5, &[0.0, 0.0], [1.0, 0.0], &mut out).unwrap();
/// assert_eq!(out[0][0].to_bits(), 1.0_f64.to_bits());
/// assert_eq!(out[1][0].to_bits(), 0.875_f64.to_bits());
/// ```
///
/// # How it fits
///
/// Make the system with [`Sdof::new`](crate::Sdof::new) first. For a step that is too large for
/// it, use [`newmark`](fn@crate::newmark) or [`piecewise_exact`](crate::piecewise_exact). See
/// [explicit methods](https://en.wikipedia.org/wiki/Explicit_and_implicit_methods) and [finite
/// differences](https://en.wikipedia.org/wiki/Finite_difference).
///
/// # See also
///
/// - [`newmark`](fn@crate::newmark): implicit step, unconditionally stable for average acceleration.
/// - [`piecewise_exact`](crate::piecewise_exact): exact for a load linear between samples.
/// - [`free_response`](crate::free_response): closed form without a load.
///
/// # Units and range
/// Units: `dt` time; `p` force per unit mass (length/time²); `init` `[length, length/time]`;
/// `out` rows `[u, v, a]` in length, length/time, length/time².
/// Range: `dt` finite, > 0 and below the stability limit of `Error::Unstable`; `p` nonempty
/// and finite; `u0`, `v0` finite; `out.len() >= p.len()`.
///
/// # References
///
/// - Method: `docs/methods/central.md#central_difference`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn central_difference<T: Float>(
    sys: &Sdof<T>,
    dt: T,
    p: &[T],
    init: [T; 2],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>> {
    check_positive("dt", dt)?;
    if p.is_empty() {
        return Err(invalid("p", "must not be empty"));
    }
    for &sample in p {
        check_finite("p", sample)?;
    }
    let [u0, v0] = init;
    check_finite("u0", u0)?;
    check_finite("v0", v0)?;
    if out.len() < p.len() {
        return Err(invalid("out", "must hold one row per load sample"));
    }
    let omega = sys.omega;
    if omega * dt >= T::TWO {
        return Err(Error::Unstable {
            limit: T::TWO / omega,
        });
    }
    if !(omega * omega).is_finite() {
        return Err(invalid("omega", "omega squared must be finite"));
    }
    march(sys, dt, p, u0, v0, out);
    check_result_rows("result", out.get(..p.len()).unwrap_or_default())
}

/// Writes the samples. `p` is non-empty, every input is finite, and `out` is long enough.
fn march<T: Float>(sys: &Sdof<T>, dt: T, p: &[T], u0: T, v0: T, out: &mut [[T; 3]]) {
    let Some(&load0) = p.first() else {
        return;
    };
    let Some((slot0, later)) = out.split_first_mut() else {
        return;
    };
    let sigma = sys.zeta * sys.omega;
    let omega2 = sys.omega * sys.omega;
    // Same association as the module doc: `dt * dt / 2 * a` and `2 / (dt * dt)`.
    let accel0 = load0 - T::TWO * sigma * v0 - omega2 * u0;
    *slot0 = [u0, v0, accel0];
    let step2 = dt * dt;
    let mut prior = u0 - dt * v0 + step2 / T::TWO * accel0;
    let kh = T::ONE / step2 + sigma / dt;
    let ca = T::ONE / step2 - sigma / dt;
    let cb = omega2 - T::TWO / step2;
    let mut current = u0;
    let ahead = (load0 - ca * prior - cb * current) / kh;
    prior = current;
    current = ahead;
    for (&load, slot) in p.iter().skip(1).zip(later.iter_mut()) {
        let ahead = (load - ca * prior - cb * current) / kh;
        let velocity = (ahead - prior) / (T::TWO * dt);
        let accel = (ahead - T::TWO * current + prior) / step2;
        *slot = [current, velocity, accel];
        prior = current;
        current = ahead;
    }
}
