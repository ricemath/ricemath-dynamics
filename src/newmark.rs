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

use crate::error::{check_finite, check_positive, check_result, check_result_rows, invalid};
use crate::{Error, Float, Sdof};

/// Steps `u'' + 2 zeta omega u' + omega^2 u = p` with the Newmark-beta method.
/// Use it to step a system through time under a sampled load, with your own settings `gamma`
/// and `beta` of the Newmark method.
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
/// an empty or nonfinite `p`, a nonfinite `u0` or `v0`, `out` shorter than `p`, or
/// `"omega"` when `omega^2` overflows, checked in that order, before writing output.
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
/// # How it fits
///
/// Make the system with [`Sdof::new`](crate::Sdof::new) first.
/// [`piecewise_exact`](crate::piecewise_exact) is exact for a load that is a straight line
/// between samples. [`central_difference`](crate::central_difference) is the explicit choice
/// for small steps. See the [Newmark-beta
/// method](https://en.wikipedia.org/wiki/Newmark-beta_method).
///
/// # See also
///
/// - [`central_difference`](crate::central_difference): explicit, stable only for `omega dt < 2`.
/// - [`piecewise_exact`](crate::piecewise_exact): exact for a load linear between samples.
/// - [`response_spectrum`](crate::response_spectrum): peaks over a list of periods.
///
/// # Units and range
/// Units: `gamma`, `beta` dimensionless; `dt` time; `p` force per unit mass (length/time²);
/// `init` `[length, length/time]`; `out` rows `[u, v, a]` in length, length/time,
/// length/time².
/// Range: `gamma`, `beta`, `dt` finite and > 0; `p` nonempty and finite; `u0`, `v0` finite;
/// `out.len() >= p.len()`.
///
/// # References
///
/// - Method: `docs/methods/newmark.md#newmark`
/// - Newmark (1959), A Method of Computation for Structural Dynamics, Journal of the Engineering Mechanics Division 85(3), 67-94, doi:10.1061/jmcea3.0000098; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
    let w2 = sys.omega * sys.omega;
    if !w2.is_finite() {
        return Err(invalid("omega", "omega squared must be finite"));
    }
    let (first, rows) = out
        .split_first_mut()
        .ok_or_else(|| invalid("out", "must have at least p.len() rows"))?;
    let s = sys.zeta * sys.omega;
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
    check_result_rows("result", out.get(..p.len()).unwrap_or_default())
}

/// Steps a bilinear kinematic spring from rest by average-acceleration Newmark.
///
/// The spring has initial stiffness `omega^2`, yield force per unit mass
/// `yield_force`, and post-yield stiffness `hardening * omega^2`. Elastic
/// unloading retains the initial stiffness. Internally, an elastic spring in
/// parallel with a perfectly plastic spring tracks the plastic displacement.
/// Each step solves the elastic branch first, then the appropriate yield branch
/// exactly if needed, without iteration or a yield tolerance.
///
/// Samples of `p` are force per unit mass at `i * dt`. Output rows are
/// `[u, v, a, fs]`; the initial row is `[0, 0, p[0], 0]`. Extra output rows
/// remain unchanged. The function allocates no memory.
///
/// # Usage
///
/// Use it for a bilinear spring with elastic unloading, starting from rest.
/// `yield_force` is force per unit mass; `hardening` is the ratio of post-yield
/// to initial stiffness (`0` for perfect plasticity, `1` for an elastic spring).
/// Supply `p` as force per unit mass (`-ag` for ground motion) and `dt` in the
/// time unit of `omega`. Provide one `[u, v, a, fs]` output row per load sample.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonpositive or nonfinite `yield_force`,
/// nonfinite `hardening` outside `[0, 1]`, nonpositive or nonfinite `dt`, empty
/// or nonfinite `p`, or `out` shorter than `p`, in that order, before writing.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::{Error, Sdof, newmark::newmark_bilinear};
/// let sys = Sdof::new(2.0_f64, 0.05)?;
/// let mut out = [[0.0; 4]; 3];
/// newmark_bilinear(&sys, 0.1, 0.05, 0.01, &[0.0, 1.0, 0.0], &mut out)?;
/// assert!(out[1][0] > 0.0);
/// # Ok::<(), Error<f64>>(())
/// ```
///
/// # See also
///
/// - [`newmark`]: linear response with chosen Newmark parameters and initial state.
/// - [`Sdof`]: natural frequency and viscous damping for the oscillator.
///
/// # Units and range
/// Units: `yield_force` force per unit mass (length/time²); `hardening` dimensionless; `dt`
/// time; `p` length/time²; `out` rows `[u, v, a, fs]` in length, length/time, length/time²
/// and force per unit mass (length/time²).
/// Range: `yield_force`, `dt` finite and > 0; `hardening` finite in `[0, 1]`; `p` nonempty and
/// finite; `out.len() >= p.len()`.
///
/// # References
///
/// - Method: `docs/methods/newmark.md#newmark_bilinear`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn newmark_bilinear<T: Float>(
    sys: &Sdof<T>,
    yield_force: T,
    hardening: T,
    dt: T,
    p: &[T],
    out: &mut [[T; 4]],
) -> Result<(), Error<T>> {
    check_positive("yield_force", yield_force)?;
    check_finite("hardening", hardening)?;
    if hardening < T::ZERO || hardening > T::ONE {
        return Err(invalid("hardening", "must be in [0, 1]"));
    }
    check_positive("dt", dt)?;
    let (&p0, loads) = p
        .split_first()
        .ok_or_else(|| invalid("p", "must not be empty"))?;
    for &load in p {
        check_finite("p", load)?;
    }
    if out.len() < p.len() {
        return Err(invalid("out", "must have at least p.len() rows"));
    }
    let (first, rows) = out
        .split_first_mut()
        .ok_or_else(|| invalid("out", "must have at least p.len() rows"))?;
    let k = sys.omega * sys.omega;
    let c = T::TWO * sys.zeta * sys.omega;
    let c1 = T::from_f64(4.0) / (dt * dt);
    let c2 = T::from_f64(4.0) / dt;
    let c4 = T::TWO / dt;
    let dynamic = c1 + c * c4;
    let (mut u, mut v, mut a, mut plastic) = (T::ZERO, T::ZERO, p0, T::ZERO);
    *first = [u, v, a, T::ZERO];
    for (&load, row) in loads.iter().zip(rows) {
        let ph = load + (c1 * u + c2 * v + a) + c * (c4 * u + v);
        let offset = (T::ONE - hardening) * k * plastic;
        let mut un = (ph + offset) / (dynamic + k);
        let trial = k * (un - plastic);
        let fs = if trial.abs() > yield_force {
            let limit = if trial > T::ZERO {
                yield_force
            } else {
                -yield_force
            };
            un = (ph - (T::ONE - hardening) * limit) / (dynamic + hardening * k);
            plastic = un - limit / k;
            hardening * k * un + (T::ONE - hardening) * limit
        } else {
            k * un - offset
        };
        let an = c1 * (un - u) - c2 * v - a;
        let vn = v + dt * T::HALF * (a + an);
        (u, v, a) = (un, vn, an);
        *row = [u, v, a, fs];
    }
    check_result_rows("result", out.get(..p.len()).unwrap_or_default())
}
/// Borrowed symmetric row-major matrices for [`newmark_mdof`].
///
/// Units: `m` mass, `c` mass/time, `k` mass/time² (force/length) in one consistent system.
/// Range: each slice holds `n*n` finite entries and is symmetric; `m` is positive definite.
///
/// ```
/// use ricemath_dynamics::newmark::MdofMatrices;
/// let s = MdofMatrices { m: &[1.0_f64], c: &[0.1], k: &[4.0] };
/// assert_eq!(s.k.len(), 1);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct MdofMatrices<'a, T> {
    /// Mass matrix (mass), `n*n` finite entries, symmetric and positive definite.
    pub m: &'a [T],
    /// Viscous damping matrix (mass/time), `n*n` finite entries, symmetric.
    pub c: &'a [T],
    /// Stiffness matrix (force/length), `n*n` finite entries, symmetric.
    pub k: &'a [T],
}
/// Work length `2 n n + 2 n`, saturating at `usize::MAX` on overflow.
/// # Usage
/// Size caller memory for [`newmark_mdof`].
/// # Examples
/// ```
/// use ricemath_dynamics::newmark::newmark_mdof_work_len;
/// assert_eq!(newmark_mdof_work_len(2), 12);
/// assert_eq!(newmark_mdof_work_len(usize::MAX), usize::MAX);
/// ```
/// # See also
/// [`MdofMatrices`].
/// # Units and range
/// Units: `n` and the result are element counts. Range: any `usize`; [`newmark_mdof`] accepts
/// `n >= 1` only when the result is below `usize::MAX`.
///
/// # References
///
/// - Method: `docs/methods/newmark.md#newmark_mdof_work_len`
/// - Status: complete (definition; see the method section).
#[must_use]
///
/// Calculation policy: this query uses no floating-point arithmetic.
pub const fn newmark_mdof_work_len(n: usize) -> usize {
    n.saturating_mul(n.saturating_add(1)).saturating_mul(2)
}
/// Average-acceleration Newmark for `M a + C v + K u = p`, without allocation.
/// # Usage
/// Pass symmetric row-major matrices, load rows of `n`, and `init=[u0,v0]`; output is `[u,v,a]`.
/// # Errors
/// Checks `n`, matrix shapes/finiteness/symmetry, `dt`, load rows, `u0,v0`, then buffer lengths.
/// Nonpositive/NaN pivots of M or K+2C/dt+4M/dt² give `NotPositiveDefinite { column }`; output is unchanged.
/// # Examples
/// ```
/// use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof};
/// let s = MdofMatrices { m: &[1.0], c: &[0.0], k: &[4.0] };
/// newmark_mdof(s, 1, 0.01, &[0.0], [&[1.0], &[0.0]], &mut [0.0; 4], &mut [0.0; 3]).unwrap();
/// ```
/// # See also
/// [`newmark`], [`crate::modal::modal_time_history`].
/// # Units and range
/// Units: see [`MdofMatrices`]; `dt` time; `p` force; `u0` length, `v0` length/time; `out`
/// rows hold blocks `[u, v, a]` in length, length/time, length/time².
/// Range: `n >= 1` with `newmark_mdof_work_len(n) < usize::MAX`; matrices `n*n`, finite and
/// symmetric; `dt` finite and > 0; `p` nonempty, finite, a multiple of `n` long; `u0`, `v0`
/// `n` finite values; `work.len() >= newmark_mdof_work_len(n)`; `out.len() >= 3 * p.len()`.
///
/// # References
///
/// - Method: `docs/methods/newmark.md#newmark_mdof`
/// - Newmark (1959), A Method of Computation for Structural Dynamics, Journal of the Engineering Mechanics Division 85(3), 67-94, doi:10.1061/jmcea3.0000098; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn newmark_mdof<T: Float>(
    matrices: MdofMatrices<'_, T>,
    n: usize,
    dt: T,
    p: &[T],
    init: [&[T]; 2],
    work: &mut [T],
    out: &mut [T],
) -> Result<(), Error<T>> {
    if n == 0 || newmark_mdof_work_len(n) == usize::MAX {
        return Err(invalid("n", "invalid matrix order"));
    }
    let nn = n * n;
    let MdofMatrices { m, c, k } = matrices;
    for (name, matrix) in [("m", m), ("c", c), ("k", k)] {
        mdof_input(name, matrix, nn)?;
        for (i, &value) in matrix.iter().enumerate() {
            if value != at(matrix, (i % n) * n + i / n) {
                return Err(invalid(name, "must be symmetric"));
            }
        }
    }
    check_positive("dt", dt)?;
    if p.is_empty() || p.len() % n != 0 {
        return Err(invalid("p", "must contain complete nonempty rows"));
    }
    let [u0, v0] = init;
    for (name, values, len) in [("p", p, p.len()), ("u0", u0, n), ("v0", v0, n)] {
        mdof_input(name, values, len)?;
    }
    let work = work.get_mut(..newmark_mdof_work_len(n));
    let work = work.ok_or_else(|| invalid("work", "too short"))?;
    let out = out.get_mut(..p.len() * 3);
    let out = out.ok_or_else(|| invalid("out", "too short"))?;
    let (matrices, vectors) = work.split_at_mut(2 * nn);
    let (mass, effective) = matrices.split_at_mut(nn);
    let (rhs, acc) = vectors.split_at_mut(n);
    mass.copy_from_slice(m);
    let four = T::from_f64(4.0);
    let (b, d, e) = (four / (dt * dt), four / dt, T::TWO / dt);
    for (((slot, &kv), &cv), &mv) in effective.iter_mut().zip(k).zip(c).zip(m) {
        *slot = kv + e * cv + b * mv;
    }
    mdof_factor(mass, n)?;
    mdof_factor(effective, n)?;
    for (i, slot) in acc.iter_mut().enumerate() {
        let dot = |a: &[T], x: &[T]| (0..n).fold(T::ZERO, |s, j| s + at(a, i * n + j) * at(x, j));
        *slot = at(p, i) - dot(c, v0) - dot(k, u0);
    }
    mdof_solve(mass, n, acc);
    let (first, remaining) = out.split_at_mut(3 * n);
    for (x, y) in first.iter_mut().zip(u0.iter().chain(v0).chain(acc.iter())) {
        *x = *y;
    }
    let mut previous: &[T] = first;
    let loads = p.chunks_exact(n).skip(1);
    for (load, row) in loads.zip(remaining.chunks_exact_mut(3 * n)) {
        let (u, rest) = previous.split_at(n);
        let (v, a) = rest.split_at(n);
        for (i, slot) in rhs.iter_mut().enumerate() {
            *slot = (0..n).fold(at(load, i), |force, j| {
                force
                    + at(m, i * n + j) * (b * at(u, j) + d * at(v, j) + at(a, j))
                    + at(c, i * n + j) * (e * at(u, j) + at(v, j))
            });
        }
        mdof_solve(effective, n, rhs);
        let (un, rest) = row.split_at_mut(n);
        let (vn, an) = rest.split_at_mut(n);
        un.copy_from_slice(rhs);
        for j in 0..n {
            let delta = at(un, j) - at(u, j);
            put(vn, j, e * delta - at(v, j));
            put(an, j, b * delta - d * at(v, j) - at(a, j));
        }
        previous = row;
    }
    check_result("result", out)
}
fn mdof_input<T: Float>(name: &'static str, a: &[T], len: usize) -> Result<(), Error<T>> {
    if a.len() != len {
        return Err(invalid(name, "incorrect length"));
    }
    a.iter().try_for_each(|&v| check_finite(name, v))
}
fn at<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or(T::ZERO)
}
fn put<T: Float>(a: &mut [T], i: usize, value: T) {
    a.get_mut(i).into_iter().for_each(|slot| *slot = value);
}
fn mdof_factor<T: Float>(a: &mut [T], n: usize) -> Result<(), Error<T>> {
    for j in 0..n {
        let sum = (0..j).fold(T::ZERO, |s, r| s + at(a, j * n + r) * at(a, j * n + r));
        let pivot = at(a, j * n + j) - sum;
        if pivot <= T::ZERO || pivot.is_nan() {
            return Err(Error::NotPositiveDefinite { column: j });
        }
        let diagonal = pivot.sqrt();
        put(a, j * n + j, diagonal);
        for i in j + 1..n {
            let sum = (0..j).fold(T::ZERO, |s, r| s + at(a, i * n + r) * at(a, j * n + r));
            let value = (at(a, i * n + j) - sum) / diagonal;
            put(a, i * n + j, value);
        }
    }
    Ok(())
}
fn mdof_solve<T: Float>(a: &[T], n: usize, x: &mut [T]) {
    for backward in [false, true] {
        for r in 0..n {
            let i = if backward { n - 1 - r } else { r };
            let range = if backward { i + 1..n } else { 0..i };
            let sum = range.fold(T::ZERO, |sum, j| {
                let index = if backward { j * n + i } else { i * n + j };
                sum + at(a, index) * at(x, j)
            });
            put(x, i, (at(x, i) - sum) / at(a, i * n + i));
        }
    }
}
