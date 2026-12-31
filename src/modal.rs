//! Modal combination helpers: participation factors and effective modal masses, and the SRSS
//! and CQC combination of peak modal responses; and the modal time-history superposition of a
//! classically damped system under a ground record.
//!
//! Row `MODAL-COMBINATION`; validation is in `tests/modal.rs` and `spec/modal.yaml`.
//! Row `MODAL-TIME-HISTORY` ([`ModalBasis`], [`modal_time_history`]); validation is in
//! `tests/modal_history.rs` and `spec/modal_history.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn participation<T: Float>(m: &[T], n: usize, phi: &[T], iota: &[T]) -> Result<[T; 2], Error<T>>
//! pub fn srss<T: Float>(r: &[T]) -> Result<T, Error<T>>
//! pub fn cqc_correlation<T: Float>(beta: T, zeta: T) -> Result<T, Error<T>>
//! pub fn cqc<T: Float>(r: &[T], omega: &[T], zeta: T) -> Result<T, Error<T>>
//! ```
//!
//! `participation` gives `[gamma, m_eff]` of one mode `phi` (n values) for the influence vector
//! `iota` (n values) and the mass matrix `m` (n by n, row by row):
//!
//! ```text
//! ln = 0; mn = 0
//! for i: mi = sum_j m[i n + j] iota[j]; mf = sum_j m[i n + j] phi[j]   (j rising, from 0)
//!        ln = ln + phi[i] mi;  mn = mn + phi[i] mf
//! gamma = ln / mn;  m_eff = gamma * ln
//! ```
//!
//! Inputs: `n >= 1` (`"n"`); `m` at least `n n` finite values (`"m"`); `phi` at least `n`
//! finite values (`"phi"`); `iota` the same (`"iota"`); `mn <= 0` gives `"phi"`.
//!
//! `srss`: `big = max |r_i|`; `big == 0`: 0; else `sqrt(sum (r_i / big)^2) * big` (no overflow
//! or underflow of the squares). Input: `r` not empty, each value finite (`"r"`).
//!
//! `cqc_correlation`: the correlation coefficient of two modes with frequency ratio
//! `beta = omega_j / omega_i` and the same damping ratio (white-noise input):
//!
//! ```text
//! d = (1 - beta) * (1 + beta)
//! num = 8 * zeta * zeta * (1 + beta) * (beta * sqrt(beta))
//! rho = num / (d * d + 4 * zeta * zeta * beta * ((1 + beta) * (1 + beta)))
//! ```
//!
//! Inputs: `beta` finite and > 0 (`"beta"`); `zeta` finite and > 0 (`"zeta"`).
//!
//! `cqc`: `big = max |r_i|` (`big == 0`: 0), `q_i = r_i / big`,
//! `acc = sum_i sum_j rho(omega_j / omega_i, zeta) q_i q_j` (i outer, j inner, as
//! `acc + rho * q_i * q_j`), result `sqrt(max(acc, 0)) * big`. Inputs: `r` not empty, finite
//! (`"r"`); `omega` the same length as `r`, each finite and > 0 (`"omega"`); `zeta` finite and
//! > 0 (`"zeta"`).
//!
//! Fixture rows: `args` = `n, m row by row, phi, iota` / the list `r` / `beta,zeta` /
//! `zeta, n, r (n values), omega (n values)`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.

use crate::error::{
    check_finite, check_nonnegative, check_positive, check_result, check_result_rows, invalid,
};
use crate::{Error, Float, Sdof, piecewise_exact};

/// Returns `[gamma, m_eff]`, where `gamma = phi^T M iota / phi^T M phi`
/// and `m_eff = gamma * phi^T M iota`. The matrix is stored row by row.
/// Only the first `n*n` matrix entries and first `n` vector entries are used.
/// Use it to see how strongly one mode takes part in a ground movement, and how much mass that
/// mode moves.
///
/// # Usage
/// Use it for one mode, for example one from [`modes`](fn@crate::modes); combine peak
/// responses with [`srss`] or [`cqc`].
/// `n >= 1`; `m` is `n*n` finite masses; `phi`, `iota` are `n` finite values; `phi^T M phi > 0`.
/// Common mistakes: all of a [`modes`](fn@crate::modes) output as `phi` (only mode 0 is
/// read), or an `iota` that does not match the direction of the ground motion.
///
/// # Errors
/// Returns `InvalidInput`: `"n"` for `n == 0`; `"m"` for an `n*n` that overflows; `"m"`,
/// `"phi"` or `"iota"` for a short or nonfinite slice; `"phi"` for a modal mass
/// `phi^T M phi` that is not positive.
///
/// # Examples
/// ```
/// use ricemath_dynamics::participation;
/// let result = participation(&[2.0_f64], 1, &[1.0], &[1.0])?;
/// assert_eq!(result, [1.0, 2.0]);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Take one mode shape from [`modes`](fn@crate::modes): mode `j` is `phi[j * n .. j * n + n]`.
/// Then add the modal peaks with [`srss`] or [`cqc`]. See [modal
/// analysis](https://en.wikipedia.org/wiki/Modal_analysis).
///
/// # See also
/// - [`modes`](fn@crate::modes): the mode shapes to give as `phi`.
/// - [`srss`]: combines peak modal responses of well separated modes.
/// - [`cqc`]: the combination with correlation between modes.
///
/// # Units and range
/// Units: `m` mass; `iota` dimensionless; `gamma` is 1/(unit of `phi`); `m_eff` is mass.
/// With mass-normalized `phi` (1/sqrt(mass)), `gamma` is sqrt(mass).
/// Range: `n >= 1` with `n*n` representable; `m` `n*n` finite values; `phi`, `iota` `n` finite
/// values; `phi^T M phi > 0`.
///
/// # References
///
/// - Method: `docs/methods/modal.md#participation`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (definition; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn participation<T: Float>(
    m: &[T],
    n: usize,
    phi: &[T],
    iota: &[T],
) -> Result<[T; 2], Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    let nn = n
        .checked_mul(n)
        .ok_or_else(|| invalid("m", "matrix too large"))?;
    let m = finite_prefix("m", m, nn)?;
    let phi = finite_prefix("phi", phi, n)?;
    let iota = finite_prefix("iota", iota, n)?;
    let (mut ln, mut mn) = (T::ZERO, T::ZERO);
    for (row, &pi) in m.chunks_exact(n).zip(phi) {
        let (mut mi, mut mf) = (T::ZERO, T::ZERO);
        for ((&mass, &influence), &pj) in row.iter().zip(iota).zip(phi) {
            mi = mi + mass * influence;
            mf = mf + mass * pj;
        }
        ln = ln + pi * mi;
        mn = mn + pi * mf;
    }
    if mn <= T::ZERO {
        return Err(invalid("phi", "modal mass must be positive"));
    }
    let gamma = ln / mn;
    check_result("result", &[gamma, gamma * ln])?;
    Ok([gamma, gamma * ln])
}

fn finite_prefix<'a, T: Float>(
    name: &'static str,
    values: &'a [T],
    n: usize,
) -> Result<&'a [T], Error<T>> {
    let values = values
        .get(..n)
        .ok_or_else(|| invalid(name, "slice too short"))?;
    for &value in values {
        check_finite(name, value)?;
    }
    Ok(values)
}

fn response_scale<T: Float>(r: &[T]) -> Result<T, Error<T>> {
    if r.is_empty() {
        return Err(invalid("r", "must not be empty"));
    }
    let mut big = T::ZERO;
    for &value in r {
        check_finite("r", value)?;
        big = big.max(value.abs());
    }
    Ok(big)
}

/// Returns `sqrt(sum r_i^2)`, scaling by the largest magnitude before squaring.
/// Responses must be nonempty and finite; signed responses are accepted.
/// Use it to add the peak values of several modes into one value, quickly, when the mode
/// frequencies are far apart.
///
/// # Usage
/// Use it for peak modal responses of well separated frequencies; for close frequencies
/// use [`cqc`]. `r` holds one finite peak per mode, all of one quantity in one unit.
/// The scaling avoids overflow and underflow of the squares, also in `f32`.
/// A common mistake is to combine modal displacements and then derive forces from the sum;
/// combine each quantity itself.
///
/// # Errors
/// Returns `InvalidInput` named `r` for empty or nonfinite responses.
///
/// # Examples
/// ```
/// use ricemath_dynamics::srss;
/// assert_eq!(srss(&[3.0_f64, 4.0])?, 5.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// If some frequencies are close, use [`cqc`]. The modes come from
/// [`modes`](fn@crate::modes), and their weights from [`participation`].
///
/// # See also
/// - [`cqc`]: includes the correlation between modes.
/// - [`participation`]: the factor and effective mass of each mode.
///
/// # Units and range
/// Units: the result has the unit of `r` (one quantity in one unit).
/// Range: `r` nonempty, each value finite and of either sign; the result is finite and >= 0
/// unless the true sum overflows the type.
///
/// # References
///
/// - Method: `docs/methods/modal.md#srss`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (definition; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn srss<T: Float>(r: &[T]) -> Result<T, Error<T>> {
    let big = response_scale(r)?;
    if big == T::ZERO {
        return Ok(T::ZERO);
    }
    let mut acc = T::ZERO;
    for &value in r {
        let q = value / big;
        acc = acc + q * q;
    }
    Ok(acc.sqrt() * big)
}

/// Returns the equal-damping CQC coefficient for `beta = omega_j / omega_i`:
/// `8 zeta^2 (1+beta) beta^1.5 / ((1-beta^2)^2 + 4 zeta^2 beta (1+beta)^2)`.
/// Both inputs must be finite and strictly positive.
/// Use it to see how strongly two modes with a given frequency ratio act together, for example
/// to decide if SRSS is good enough.
///
/// # Usage
/// Use it to see how strongly two modes couple; for the combined response use [`cqc`].
/// `beta` is a frequency ratio (> 0, dimensionless) and `zeta` the one damping ratio of
/// both modes (> 0). Do not give a frequency difference as `beta`, or percent as `zeta`.
///
/// # Errors
/// Returns `InvalidInput` named `beta` or `zeta` for an invalid input, in that order.
///
/// # Examples
/// ```
/// use ricemath_dynamics::cqc_correlation;
/// assert_eq!(cqc_correlation(1.0_f64, 0.05)?, 1.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// [`cqc`] calls this for every pair of modes. For modes far apart,
/// [`srss`] is close to [`cqc`].
///
/// # See also
/// - [`cqc`]: applies this coefficient to every pair of modes.
/// - [`srss`]: the combination that takes the modes as uncorrelated.
///
/// # Units and range
/// Units: `beta`, `zeta` and the returned coefficient are dimensionless.
/// Range: `beta` and `zeta` finite and > 0; the coefficient is finite, > 0 and equals 1 at
/// `beta = 1`.
///
/// # References
///
/// - Method: `docs/methods/modal.md#cqc_correlation`
/// - Der Kiureghian (1981), A response spectrum method for random vibration analysis of MDF systems; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn cqc_correlation<T: Float>(beta: T, zeta: T) -> Result<T, Error<T>> {
    check_positive("beta", beta)?;
    check_positive("zeta", zeta)?;
    let rho = correlation(beta, zeta);
    if rho.is_finite() {
        return Ok(rho);
    }
    // An intermediate overflowed: divide numerator and denominator by (1 + beta)^2 * beta.
    let one_b = T::ONE + beta;
    let w = T::ONE - beta;
    let z2 = zeta * zeta;
    let den = (w * w) * (one_b / beta) + T::from_f64(4.0) * z2;
    let num = T::from_f64(8.0) * z2 * (beta.sqrt() / one_b);
    let rho = num / den;
    if rho.is_finite() {
        Ok(rho)
    } else {
        Err(invalid("zeta", "correlation is not representable"))
    }
}

fn correlation<T: Float>(beta: T, zeta: T) -> T {
    let d = (T::ONE - beta) * (T::ONE + beta);
    let num = T::from_f64(8.0) * zeta * zeta * (T::ONE + beta) * (beta * beta.sqrt());
    num / (d * d + T::from_f64(4.0) * zeta * zeta * beta * ((T::ONE + beta) * (T::ONE + beta)))
}

/// Returns `sqrt(max(sum_ij rho_ij r_i r_j, 0))`, scaling responses before squaring.
/// Responses must be nonempty and finite. Frequencies must have the same length,
/// be finite and strictly positive; damping `zeta` must be finite and positive.
/// Use it to add the peak values of several modes into one value, also when some mode
/// frequencies are close.
///
/// # Usage
/// Use it for peak modal responses with close frequencies; [`srss`] is enough for well
/// separated ones. Keep the signs of `r`: they change the cross terms.
/// `r`: finite peaks in one unit; `omega`: > 0, same length and order (all in one unit);
/// `zeta`: one ratio > 0 for all modes. The scaling avoids overflow, also in `f32`.
/// A common mistake is to give `omega^2` from [`modes`](fn@crate::modes) as `omega`.
///
/// # Errors
/// Returns `InvalidInput` named `r`, `omega` or `zeta` for invalid inputs, in that order.
///
/// # Examples
/// ```
/// use ricemath_dynamics::cqc;
/// assert_eq!(cqc(&[3.0_f64], &[2.0], 0.05)?, 3.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// It is the alternative to [`srss`]. Give it the frequencies from
/// [`modes`](fn@crate::modes) as `omega` and not as `omega2`.
/// [`cqc_correlation`] is the weight of one pair.
///
/// # See also
/// - [`srss`]: the combination without correlation.
/// - [`cqc_correlation`]: the coefficient of one pair of modes.
/// - [`participation`]: the factor and effective mass of each mode.
///
/// # Units and range
/// Units: the result has the unit of `r`; `omega` radians/time (only ratios are used);
/// `zeta` dimensionless.
/// Range: `r` nonempty and finite; `omega` the length of `r`, each finite and > 0; `zeta`
/// finite and > 0; the result is >= 0.
///
/// # References
///
/// - Method: `docs/methods/modal.md#cqc`
/// - Der Kiureghian (1981), A response spectrum method for random vibration analysis of MDF systems; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn cqc<T: Float>(r: &[T], omega: &[T], zeta: T) -> Result<T, Error<T>> {
    let big = response_scale(r)?;
    if omega.len() != r.len() {
        return Err(invalid("omega", "length must equal r length"));
    }
    for &w in omega {
        check_positive("omega", w)?;
    }
    check_positive("zeta", zeta)?;
    if big == T::ZERO {
        return Ok(T::ZERO);
    }
    let mut acc = T::ZERO;
    for (&ri, &wi) in r.iter().zip(omega) {
        let qi = ri / big;
        for (&rj, &wj) in r.iter().zip(omega) {
            let qj = rj / big;
            acc = acc + correlation(wj / wi, zeta) * qi * qj;
        }
    }
    Ok(acc.max(T::ZERO).sqrt() * big)
}

/// The modes of a system of `n` degrees of freedom, as [`modal_time_history`] reads them.
///
/// ```
/// use ricemath_dynamics::modal::ModalBasis;
/// let basis = ModalBasis { omega2: &[4.0_f64], phi: &[1.0], n: 1, gamma: &[1.0] };
/// assert_eq!(basis.n, 1);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ModalBasis<'a, T> {
    /// The squared circular frequencies of the modes (radians²/time²), `n` values, each finite
    /// and greater than 0.
    pub omega2: &'a [T],
    /// The mass-normalized mode shapes (1/sqrt(mass)), `n` by `n` finite values:
    /// `phi[j * n + i]` is degree of freedom `i` of mode `j`, as [`modes`](fn@crate::modes)
    /// gives them.
    pub phi: &'a [T],
    /// The number of degrees of freedom, and of modes; at least 1.
    pub n: usize,
    /// The participation factors of the modes for the ground motion (sqrt(mass) for
    /// mass-normalized shapes), `n` finite values.
    pub gamma: &'a [T],
}

/// Writes the displacement history, relative to the ground, of degree of freedom `dof` of a
/// classically damped system under the ground acceleration `ag`, from rest.
///
/// Mode `j` is the oscillator `omega_j = sqrt(omega2[j])` with damping ratio `zeta`. Its
/// response `D_j` to the load `ag` is [`piecewise_exact`] from rest (`ag` linear between
/// samples), and the result is the superposition, `j` rising:
///
/// ```text
/// out[k] = -sum_j phi[j n + dof] gamma[j] D_j(t_k)
/// ```
///
/// `work` holds one mode history and `out` the result; both need at least `ag.len()` places.
/// Places past the record are left unchanged. Only the first `n` values of `omega2` and
/// `gamma` and the first `n n` values of `phi` are used.
///
/// # Usage
/// Take `omega2` and `phi` from [`modes`](fn@crate::modes) and each `gamma` from
/// [`participation`]. `dt` is in the time unit of `omega`. Give `ag` itself: the minus sign of
/// the ground load is in the sum.
///
/// # Errors
/// Returns `InvalidInput`, checked in this order: `"n"` for `n == 0`; `"omega2"`, `"phi"` (also
/// for an `n n` that overflows) or `"gamma"` for a short slice; `"ag"` for an empty record;
/// `"work"` or `"out"` for a short slice; `"omega2"` for a value that is not finite and greater
/// than 0; `"dof"` for `dof >= n`; then `"phi"` or `"gamma"` for a nonfinite value, `"zeta"` for
/// a value that is negative or not finite, `"ag"` for a nonfinite value, and `"dt"` for a step
/// that is not finite and greater than 0. Nothing is written when an error is returned.
///
/// # Examples
/// ```
/// use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
/// let basis = ModalBasis { omega2: &[4.0_f64], phi: &[1.0], n: 1, gamma: &[1.0] };
/// let mut work = [[0.0; 3]; 3];
/// let mut out = [0.0; 3];
/// modal_time_history(basis, 0.0, &[-4.0; 3], 0.1, 0, &mut work, &mut out)?;
/// // A constant ground acceleration from rest, one mode: u = 1 - cos(2 t).
/// assert!((out[2] - (1.0 - 0.4_f64.cos())).abs() < 1e-14);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`participation`]: the factor `gamma` of one mode.
/// - [`piecewise_exact`]: the history of one oscillator.
/// - [`cqc`]: combines peak modal responses when the history is not needed.
///
/// # Units and range
/// Units: `ag` length/time²; `dt` time; `zeta` dimensionless; `out` length (relative
/// displacement); `work` rows `[length, length/time, length/time²]` of one mode.
/// Range: see [`ModalBasis`]; `zeta` finite and >= 0; `ag` nonempty and finite; `dt` finite and
/// > 0; `dof < n`; `work` and `out` at least `ag.len()` long.
///
/// # References
///
/// - Method: `docs/methods/modal.md#modal_time_history`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn modal_time_history<T: Float>(
    basis: ModalBasis<'_, T>,
    zeta: T,
    ag: &[T],
    dt: T,
    dof: usize,
    work: &mut [[T; 3]],
    out: &mut [T],
) -> Result<(), Error<T>> {
    let n = basis.n;
    if n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    let omega2 = prefix("omega2", basis.omega2, n)?;
    let nn = n
        .checked_mul(n)
        .ok_or_else(|| invalid("phi", "matrix too large"))?;
    let phi = prefix("phi", basis.phi, nn)?;
    let gamma = prefix("gamma", basis.gamma, n)?;
    if ag.is_empty() {
        return Err(invalid("ag", "must not be empty"));
    }
    let work = work
        .get_mut(..ag.len())
        .ok_or_else(|| invalid("work", "must have at least one row per sample"))?;
    let out = out
        .get_mut(..ag.len())
        .ok_or_else(|| invalid("out", "must have at least one value per sample"))?;
    for &w2 in omega2 {
        check_positive("omega2", w2)?;
    }
    if dof >= n {
        return Err(invalid("dof", "must be less than n"));
    }
    for &v in phi {
        check_finite("phi", v)?;
    }
    for &v in gamma {
        check_finite("gamma", v)?;
    }
    check_nonnegative("zeta", zeta)?;
    for &v in ag {
        check_finite("ag", v)?;
    }
    check_positive("dt", dt)?;
    out.fill(T::ZERO);
    for ((shape, &g), &w2) in phi.chunks_exact(n).zip(gamma).zip(omega2) {
        let sys = Sdof::new(w2.sqrt(), zeta)?;
        piecewise_exact(&sys, dt, ag, [T::ZERO, T::ZERO], work)?;
        // `dof < n` was checked, so each mode has this value.
        let factor = shape.get(dof).copied().unwrap_or(T::ZERO) * g;
        for (sum, row) in out.iter_mut().zip(work.iter()) {
            let [d, _, _] = *row;
            *sum = *sum - factor * d;
        }
    }
    check_result("result", out)
}

/// The first `len` values of the slice `name`.
fn prefix<'a, T: Float>(
    name: &'static str,
    values: &'a [T],
    len: usize,
) -> Result<&'a [T], Error<T>> {
    values.get(..len).ok_or_else(|| invalid(name, "too short"))
}

/// Writes complex displacement amplitudes for a force proportional to `exp(i w t)`.
/// # Usage
/// Supply mass-normalized modes as `phi[j*n+i]`; sums use increasing mode order.
/// # Errors
/// Returns `InvalidInput`: `n` for zero; short slices; nonpositive or nonfinite `omega2`;
/// nonfinite `phi` or `force`; negative or nonfinite `zeta` or `w`; `w` at undamped resonance.
/// Checks follow this order; errors leave output unchanged; only `n` pairs are written.
/// # Examples
/// ```
/// use ricemath_dynamics::modal::modal_force_frf;
/// modal_force_frf(&[4.0_f64], &[1.0], 1, 0.05, &[1.0], 0.0, &mut [[0.0; 2]])?;
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`modal_ground_frf`], [`crate::harmonic_response`].
/// # Units and range
/// Units: `w` radians/time; `omega2` radians²/time²; `phi` 1/sqrt(mass); `force` force;
/// `zeta` dimensionless; each `out` pair `[re, im]` is displacement (length).
/// Range: `n >= 1`; `omega2` `n` finite values > 0; `phi` `n*n` finite values; `force` `n`
/// finite values; `zeta`, `w` finite and >= 0, not at an undamped resonance; `out` `n` pairs.
///
/// # References
///
/// - Method: `docs/methods/modal.md#modal_force_frf`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn modal_force_frf<T: Float>(
    omega2: &[T],
    phi: &[T],
    n: usize,
    zeta: T,
    force: &[T],
    w: T,
    out: &mut [[T; 2]],
) -> Result<(), Error<T>> {
    let basis = ModalBasis {
        omega2,
        phi,
        n,
        gamma: force,
    };
    run_frf(basis, zeta, w, out, false)
}
/// Writes displacement relative to the ground per unit harmonic ground acceleration.
/// # Usage
/// For `exp(i w t)`, gives `-sum_j phi_j gamma_j H_j` from mass-normalized [`ModalBasis`].
/// # Errors
/// Returns `InvalidInput` in the order of [`modal_force_frf`], with `gamma` replacing `force`.
/// Errors leave output unchanged; only `basis.n` pairs are written.
/// # Examples
/// ```
/// use ricemath_dynamics::modal::{ModalBasis, modal_ground_frf};
/// let basis = ModalBasis { n: 1, omega2: &[4.0_f64], phi: &[1.0], gamma: &[1.0] };
/// modal_ground_frf(basis, 0.05, 0.0, &mut [[0.0; 2]])?;
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
/// # See also
/// [`modal_force_frf`], [`modal_time_history`].
/// # Units and range
/// Units: `w` radians/time; `zeta` dimensionless; each `out` pair `[re, im]` is relative
/// displacement per unit ground acceleration (time²). Basis units: see [`ModalBasis`].
/// Range: `basis.n >= 1`; `omega2` finite and > 0; `phi`, `gamma` finite; `zeta`, `w` finite
/// and >= 0, not at an undamped resonance; `out` has `basis.n` pairs.
///
/// # References
///
/// - Method: `docs/methods/modal.md#modal_ground_frf`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
pub fn modal_ground_frf<T: Float>(
    basis: ModalBasis<'_, T>,
    zeta: T,
    w: T,
    out: &mut [[T; 2]],
) -> Result<(), Error<T>> {
    run_frf(basis, zeta, w, out, true)
}
fn run_frf<T: Float>(
    b: ModalBasis<'_, T>,
    z: T,
    w: T,
    out: &mut [[T; 2]],
    ground: bool,
) -> Result<(), Error<T>> {
    let load = if ground { "gamma" } else { "force" };
    if b.n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    let nn =
        b.n.checked_mul(b.n)
            .ok_or_else(|| invalid("phi", "matrix too large"))?;
    let e = prefix("omega2", b.omega2, b.n)?;
    let phi = prefix("phi", b.phi, nn)?;
    let gamma = prefix(load, b.gamma, b.n)?;
    if out.len() < b.n {
        return Err(invalid("out", "slice too short"));
    }
    e.iter().try_for_each(|&v| check_positive("omega2", v))?;
    phi.iter().try_for_each(|&v| check_finite("phi", v))?;
    gamma.iter().try_for_each(|&v| check_finite(load, v))?;
    check_nonnegative("zeta", z)?;
    check_nonnegative("w", w)?;
    if z == T::ZERO
        && e.iter()
            .any(|&v| (v.sqrt() - w) * (v.sqrt() + w) == T::ZERO)
    {
        return Err(invalid("w", "undamped resonance"));
    }
    out.iter_mut().take(b.n).for_each(|v| *v = [T::ZERO; 2]);
    for ((&eigenvalue, shape), &gamma) in e.iter().zip(phi.chunks_exact(b.n)).zip(gamma) {
        let load = if ground {
            -gamma
        } else {
            shape
                .iter()
                .zip(b.gamma)
                .fold(T::ZERO, |s, (&p, &f)| s + p * f)
        };
        let wj = eigenvalue.sqrt();
        let d = (wj - w) * (wj + w);
        let q = T::TWO * z * wj * w;
        let s = T::ONE / d.hypot(q);
        let (re, im) = (d * s * s, -q * s * s);
        for (&p, [real, imag]) in shape.iter().zip(out.iter_mut()) {
            *real = *real + p * load * re;
            *imag = *imag + p * load * im;
        }
    }
    check_result_rows("result", out.get(..b.n).unwrap_or_default())
}

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms (see `crate::uncertain`).

use crate::uncertain::{
    Measured, Propagated, Uncertain, UncertainError, first, low, prepare, single, split, to64,
};

/// The CQC correlation with its standard deviation and gradient `[d/d beta, d/d zeta]`.
///
/// # Usage
///
/// Use it with a correlation matrix of `beta` and `zeta`, or to get the gradient.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`; `Unavailable` when the gradient
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::modal::cqc_correlation_propagate;
/// let p = cqc_correlation_propagate([1.2_f64, 0.05], [0.0; 2], None).unwrap();
/// assert!(p.gradient[1] > 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`cqc_correlation_u`].
///
/// # See also
///
/// - [`cqc_correlation`]: the plain call.
///
/// # Units and range
/// Units: no unit. Range: as the plain call; `near_limit` when `beta - 2 std_dev <= 0` or
/// `zeta - 2 std_dev <= 0`.
///
/// # References
///
/// - Same as `cqc_correlation`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn cqc_correlation_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError<T>> {
    let [vb, vz] = values;
    let value = cqc_correlation(vb, vz)?;
    let (u, r) = prepare(&std_dev, &["beta", "zeta"], corr)?;
    let [b, z] = to64(&values);
    let [sb, sz] = u;
    let rb = Float::sqrt(b);
    let k = b * rb;
    let w = 1.0 - b * b;
    let num = 8.0 * z * z * (1.0 + b) * k;
    let den = w * w + 4.0 * z * z * b * ((1.0 + b) * (1.0 + b));
    let rho = num / den;
    let dnum_z = 16.0 * z * (1.0 + b) * k;
    let dnum_b = 8.0 * z * z * (k + 1.5 * (1.0 + b) * rb);
    let dden_z = 8.0 * z * b * ((1.0 + b) * (1.0 + b));
    let dden_b = -4.0 * b * w + 4.0 * z * z * (1.0 + b) * (1.0 + 3.0 * b);
    let g = [(dnum_b - rho * dden_b) / den, (dnum_z - rho * dden_z) / den];
    let warn = first([low("beta", b, sb, 0.0, true), low("zeta", z, sz, 0.0, true)]);
    single(value, &g, &u, r.as_ref(), warn)
}

/// [`cqc_correlation`] for measured numbers.
///
/// # Usage
///
/// Use it when the frequency ratio or the damping ratio has an uncertainty. For no uncertainty
/// use [`cqc_correlation`].
///
/// # Errors
///
/// As [`cqc_correlation_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::modal::cqc_correlation_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let c = cqc_correlation_u(m(1.2_f64, 0.01), m(0.05, 0.005)).unwrap();
/// assert!(c.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`cqc_correlation`], each with a standard deviation.
///
/// # See also
///
/// - [`cqc_correlation_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `cqc_correlation`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn cqc_correlation_u<T: Float>(
    beta: Measured<T>,
    zeta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError<T>> {
    let (v, s) = split([beta, zeta]);
    Ok(cqc_correlation_propagate(v, s, None)?.output)
}
