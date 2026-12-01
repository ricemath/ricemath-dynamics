//! The Newmark-beta time-step method for a linear SDOF system under a sampled load.
//!
//! Row `NEWMARK-BETA`; validation is in `tests/newmark.rs` and `spec/newmark.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn newmark<T: Float>(sys: &Sdof<T>, gamma: T, beta: T, dt: T, p: &[T], init: [T; 2], out: &mut [[T; 3]]) -> Result<(), Error<T>>
//! ```
//!
//! The load `p` (force per unit mass, or `-ag`) is sampled at `t_i = i dt`, `i = 0 .. n`
//! (`n = p.len()`). `init = [u0, v0]`. The function writes `out[i] = [u_i, v_i, a_i]` for
//! `i < n`. `gamma = 1/2, beta = 1/4` is the average acceleration method (unconditionally
//! stable); `gamma = 1/2, beta = 1/6` is the linear acceleration method. Operation order (the
//! fixtures were measured with it; `s = zeta * omega`, `w2 = omega * omega`):
//!
//! ```text
//! a = p[0] - 2 * s * v0 - w2 * u0;  out[0] = [u0, v0, a]
//! c1 = 1 / (beta * dt * dt); c2 = 1 / (beta * dt); c3 = 1 / (2 * beta) - 1
//! c4 = gamma / (beta * dt); c5 = gamma / beta - 1; c6 = dt * (gamma / (2 * beta) - 1)
//! kh = w2 + 2 * s * c4 + c1
//! for i in 1 .. n:
//!     ph = p[i] + (c1 * u + c2 * v + c3 * a) + 2 * s * (c4 * u + c5 * v + c6 * a)
//!     un = ph / kh
//!     an = c1 * (un - u) - c2 * v - c3 * a
//!     vn = v + dt * ((1 - gamma) * a + gamma * an)
//!     (u, v, a) = (un, vn, an);  out[i] = [u, v, a]
//! ```
//!
//! Inputs, in this order: `gamma`, `beta`, `dt` finite and > 0 (`InvalidInput` `"gamma"`,
//! `"beta"`, `"dt"`); `p` not empty and each value finite (`"p"`); `init[0]`, `init[1]` finite
//! (`"u0"`, `"v0"`); `out.len() >= p.len()` (`"out"`). No allocation.
//!
//! Fixture rows: `args` = `omega,zeta,gamma,beta,dt,u0,v0,n`, `record` = the load (the first
//! `n` values); `index` = `3 * i + c` (c: 0 u, 1 v, 2 a); method `average` or `linear`; the case
//! `short_out` passes an `out` of `n - 1` rows.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.

use crate::error::{check_finite, check_positive, invalid};
use crate::{Error, Float, Sdof};

/// Steps `u'' + 2 zeta omega u' + omega^2 u = p` with the Newmark-beta method.
///
/// The defining updates are
/// `u1 = u0 + dt v0 + dt^2 ((1/2 - beta) a0 + beta a1)` and
/// `v1 = v0 + dt ((1 - gamma) a0 + gamma a1)`, with equilibrium at each sample.
/// Average acceleration uses `gamma = 1/2, beta = 1/4`; linear acceleration uses
/// `gamma = 1/2, beta = 1/6`. Stability depends on these parameters and the step.
///
/// `gamma`, `beta`, and `dt` must be finite and positive. The load `p` must be
/// nonempty and finite, and `init = [u0, v0]` must be finite. Each load sample is
/// at `i * dt`; `out` must hold at least `p.len()` rows. The function writes
/// `[u, v, a]` for each sample and leaves any extra rows unchanged. It allocates
/// no memory. Initial acceleration follows equilibrium with the first load.
///
/// # Usage
///
/// Use it for an implicit step with a chosen `gamma`, `beta`. For a load linear between
/// samples [`piecewise_exact`](crate::piecewise_exact) is exact; for an explicit step use
/// [`central_difference`](crate::central_difference).
/// `dt` is in the time unit of `omega` (radians per unit time); `p` is force per unit mass
/// (`-ag` for ground motion), not force. Swapping `gamma` and `beta` is a common mistake.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `gamma`, `beta` or `dt` not finite and positive,
/// an empty or nonfinite `p`, a nonfinite `u0` or `v0`, or `out` shorter than `p`,
/// checked in that order, before writing output.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Error, Sdof, newmark};
/// let sys = Sdof::new(2.0_f64, 0.05)?;
/// let mut out = [[0.0; 3]; 3];
/// newmark(&sys, 0.5, 0.25, 0.01, &[0.0; 3], [1.0, 0.0], &mut out)?;
/// assert_eq!(out[0], [1.0, 0.0, -4.0]);
/// # Ok::<(), Error<f64>>(())
/// ```
///
/// # See also
///
/// - [`central_difference`](crate::central_difference): explicit, stable only for `omega dt < 2`.
/// - [`piecewise_exact`](crate::piecewise_exact): exact for a load linear between samples.
/// - [`response_spectrum`](crate::response_spectrum): peaks over a list of periods.
pub fn newmark<T: Float>(
    sys: &Sdof<T>,
    gamma: T,
    beta: T,
    dt: T,
    p: &[T],
    init: [T; 2],
    out: &mut [[T; 3]],
) -> Result<(), Error<T>> {
    check_positive("gamma", gamma)?;
    check_positive("beta", beta)?;
    check_positive("dt", dt)?;
    let (&p0, loads) = p
        .split_first()
        .ok_or_else(|| invalid("p", "must not be empty"))?;
    for &load in p {
        check_finite("p", load)?;
    }
    let [mut u, mut v] = init;
    check_finite("u0", u)?;
    check_finite("v0", v)?;
    if out.len() < p.len() {
        return Err(invalid("out", "must have at least p.len() rows"));
    }
    let (first, rows) = out
        .split_first_mut()
        .ok_or_else(|| invalid("out", "must have at least p.len() rows"))?;
    let s = sys.zeta * sys.omega;
    let w2 = sys.omega * sys.omega;
    let mut a = p0 - T::TWO * s * v - w2 * u;
    *first = [u, v, a];
    let c1 = T::ONE / (beta * dt * dt);
    let c2 = T::ONE / (beta * dt);
    let c3 = T::ONE / (T::TWO * beta) - T::ONE;
    let c4 = gamma / (beta * dt);
    let c5 = gamma / beta - T::ONE;
    let c6 = dt * (gamma / (T::TWO * beta) - T::ONE);
    let kh = w2 + T::TWO * s * c4 + c1;
    for (&load, row) in loads.iter().zip(rows) {
        let ph = load + (c1 * u + c2 * v + c3 * a) + T::TWO * s * (c4 * u + c5 * v + c6 * a);
        let un = ph / kh;
        let an = c1 * (un - u) - c2 * v - c3 * a;
        let vn = v + dt * ((T::ONE - gamma) * a + gamma * an);
        (u, v, a) = (un, vn, an);
        *row = [u, v, a];
    }
    Ok(())
}
