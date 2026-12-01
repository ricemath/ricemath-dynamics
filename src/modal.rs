//! Modal combination helpers: participation factors and effective modal masses, and the SRSS
//! and CQC combination of peak modal responses.
//!
//! Row `MODAL-COMBINATION`; validation is in `tests/modal.rs` and `spec/modal.yaml`.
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

use crate::error::{check_finite, check_positive, invalid};
use crate::{Error, Float};

/// Returns `[gamma, m_eff]`, where `gamma = phi^T M iota / phi^T M phi`
/// and `m_eff = gamma * phi^T M iota`. The matrix is stored row by row.
/// Only the first `n*n` matrix entries and first `n` vector entries are used.
///
/// # Errors
/// Returns `InvalidInput` for `n == 0`, short or nonfinite inputs, or
/// nonpositive modal mass `phi^T M phi`.
///
/// # Example
/// ```
/// use ricemath_dynamics::modal::participation;
/// let result = participation(&[2.0_f64], 1, &[1.0], &[1.0])?;
/// assert_eq!(result, [1.0, 2.0]);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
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
///
/// # Errors
/// Returns `InvalidInput` named `r` for empty or nonfinite responses.
///
/// # Example
/// ```
/// use ricemath_dynamics::modal::srss;
/// assert_eq!(srss(&[3.0_f64, 4.0])?, 5.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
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
///
/// # Errors
/// Returns `InvalidInput` named `beta` or `zeta` for an invalid input, in that order.
///
/// # Example
/// ```
/// use ricemath_dynamics::modal::cqc_correlation;
/// assert_eq!(cqc_correlation(1.0_f64, 0.05)?, 1.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
pub fn cqc_correlation<T: Float>(beta: T, zeta: T) -> Result<T, Error<T>> {
    check_positive("beta", beta)?;
    check_positive("zeta", zeta)?;
    Ok(correlation(beta, zeta))
}

fn correlation<T: Float>(beta: T, zeta: T) -> T {
    let d = (T::ONE - beta) * (T::ONE + beta);
    let num = T::from_f64(8.0) * zeta * zeta * (T::ONE + beta) * (beta * beta.sqrt());
    num / (d * d + T::from_f64(4.0) * zeta * zeta * beta * ((T::ONE + beta) * (T::ONE + beta)))
}

/// Returns `sqrt(max(sum_ij rho_ij r_i r_j, 0))`, scaling responses before squaring.
/// Responses must be nonempty and finite. Frequencies must have the same length,
/// be finite and strictly positive; damping `zeta` must be finite and positive.
///
/// # Errors
/// Returns `InvalidInput` named `r`, `omega` or `zeta` for invalid inputs, in that order.
///
/// # Example
/// ```
/// use ricemath_dynamics::modal::cqc;
/// assert_eq!(cqc(&[3.0_f64], &[2.0], 0.05)?, 3.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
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

/// Relative displacement at one degree of freedom under ground acceleration.
///
/// Uses all `n` modes, stored as `phi[j * n + i]`, from rest. Each mode is
/// integrated exactly for acceleration linear between samples, then accumulated
/// in ascending mode order as `-phi[j * n + dof] * gamma[j] * D_j`.
/// Only the first `n` modal values, `n*n` shape values and `ag.len()` output
/// and work rows are used. Entries after these prefixes are untouched.
///
/// # Errors
/// Returns `InvalidInput` for short slices (their argument name), nonpositive
/// or nonfinite `omega2`, nonfinite `phi`, `gamma` or `ag`, negative or nonfinite
/// `zeta`, empty `ag`, nonpositive or nonfinite `dt`, `n == 0`, or `dof >= n`.
/// All inputs are checked before either mutable slice is written.
///
/// # Examples
/// ```
/// use ricemath_dynamics::modal::modal_time_history;
/// let mut work = [[0.0_f64; 3]; 2];
/// let mut out = [0.0; 2];
/// modal_time_history(&[4.0], &[1.0], 1, &[1.0], 0.05,
///     &[0.0, 1.0], 0.1, 0, &mut work, &mut out)?;
/// assert!(out[1] < 0.0);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
pub fn modal_time_history<T: Float>(
    omega2: &[T],
    phi: &[T],
    n: usize,
    gamma: &[T],
    zeta: T,
    ag: &[T],
    dt: T,
    dof: usize,
    work: &mut [[T; 3]],
    out: &mut [T],
) -> Result<(), Error<T>> {
    if n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    let frequencies = omega2
        .get(..n)
        .ok_or_else(|| invalid("omega2", "too short"))?;
    for &value in frequencies {
        check_positive("omega2", value)?;
    }
    let nn = n
        .checked_mul(n)
        .ok_or_else(|| invalid("phi", "size overflow"))?;
    let shapes = phi.get(..nn).ok_or_else(|| invalid("phi", "too short"))?;
    for &value in shapes {
        check_finite("phi", value)?;
    }
    let factors = gamma
        .get(..n)
        .ok_or_else(|| invalid("gamma", "too short"))?;
    for &value in factors {
        check_finite("gamma", value)?;
    }
    crate::error::check_nonnegative("zeta", zeta)?;
    if ag.is_empty() {
        return Err(invalid("ag", "must not be empty"));
    }
    for &value in ag {
        check_finite("ag", value)?;
    }
    check_positive("dt", dt)?;
    if dof >= n {
        return Err(invalid("dof", "must be less than n"));
    }
    if work.len() < ag.len() {
        return Err(invalid("work", "too short"));
    }
    if out.len() < ag.len() {
        return Err(invalid("out", "too short"));
    }
    for y in out.iter_mut().take(ag.len()) {
        *y = T::ZERO;
    }
    for ((&w2, shape), &factor) in frequencies.iter().zip(shapes.chunks_exact(n)).zip(factors) {
        let sys = crate::Sdof::new(w2.sqrt(), zeta)?;
        crate::piecewise::piecewise_exact(&sys, dt, ag, [T::ZERO; 2], work)?;
        let component = shape
            .get(dof)
            .ok_or_else(|| invalid("dof", "missing component"))?;
        let weight = *component * factor;
        for (y, row) in out.iter_mut().zip(work.iter()).take(ag.len()) {
            *y = *y - weight * row.first().copied().unwrap_or(T::ZERO);
        }
    }
    Ok(())
}
