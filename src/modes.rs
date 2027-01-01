//! Natural frequencies and mass-normalized mode shapes of a small linear MDOF system: the
//! generalized symmetric eigenproblem `K phi = omega^2 M phi`.
//!
//! Cholesky reduction and cyclic Jacobi use caller-provided work memory.
//! Replay and modal-identity tests are in `tests/modes.rs`; the public contract is
//! recorded in `spec/modes.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const fn modes_work_len(n: usize) -> usize
//! pub fn modes<T: Float>(k: &[T], m: &[T], n: usize, omega2: &mut [T], phi: &mut [T], work: &mut [T]) -> Result<(), Error<T>>
//! ```
//!
//! `k` and `m` hold symmetric `n` by `n` matrices row by row (`k[i * n + j]`); `m` must be
//! positive definite. `modes_work_len(n) = 3 * n * n`. Results: `omega2[j]` rising, and
//! `phi[j * n + i]` = component `i` of mode `j`, with `phi_j^T M phi_j = 1`. Method (this
//! order; the fixtures were measured with it):
//!
//! ```text
//! 1. Cholesky M = L L^T, column by column: for j: d = m[j][j] - sum_(r<j) L[j][r]^2 (r rising);
//!    d > 0 else Err(NotPositiveDefinite { column: j }); L[j][j] = sqrt(d);
//!    for i > j: L[i][j] = (m[i][j] - sum_(r<j) L[i][r] L[j][r]) / L[j][j]
//! 2. X = L^-1 K (forward solve of each column), A = X L^-T (forward solve of each row of X),
//!    then A[i][j] = A[j][i] = (A[i][j] + A[j][i]) / 2 for i < j
//! 3. cyclic Jacobi on A with V = I: norm2 = sum of all A[i][j]^2 (once, before the sweeps);
//!    at the start of each sweep: off = sum_(p<q) A[p][q]^2; off <= (EPSILON^2) norm2: stop;
//!    else for p in 0 .. n, q in p+1 .. n (A[p][q] == 0: skip):
//!      th = (A[q][q] - A[p][p]) / (2 A[p][q]); t = 1 / (|th| + sqrt(th^2 + 1)), t = -t if th < 0
//!      c = 1 / sqrt(t^2 + 1); s = t c
//!      columns p, q of A: (c A[r][p] - s A[r][q], s A[r][p] + c A[r][q]); then rows p, q the
//!      same; A[p][q] = A[q][p] = 0; columns p, q of V as for A
//!    at most 30 sweeps, else Err(NotConverged { sweeps: 30 })
//! 4. omega2 = diag(A); phi_j = L^-T (column j of V) (back substitution)
//! 5. sort the modes by rising omega2 (equal values keep their order); in each mode the first
//!    component with 2 |x| >= max |x| is made positive (the sign rule)
//! ```
//!
//! Work layout: `work[0 .. n n]` holds `L`, `work[n n .. 2 n n]` holds `A`, the last `n n`
//! hold `V`. Inputs, in this order: `n >= 1` (`InvalidInput` `"n"`); `k` at least `n n`
//! values, each finite (`"k"`); `m` the same (`"m"`); `omega2` at least `n` (`"omega2"`);
//! `phi` at least `n n` (`"phi"`); `work` at least `modes_work_len(n)` (`"work"`).
//!
//! Fixture rows: `args` = `n, k row by row, m row by row`; `index` `j < n`: `omega2[j]`; `index`
//! `n + j * n + i`: component `i` of mode `j` (the case `close`, with two near-equal
//! frequencies, has value rows only); the case `short_work` passes `modes_work_len(n) - 1`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.

use crate::error::{check_finite, invalid};
use crate::{Error, Float};

/// Work length `3 * n * n` for [`modes`], for a matrix order `n >= 1`.
/// Use it to find how long the work list for the function `modes` must be.
///
/// # Usage
/// Use it to size the `work` slice of [`modes`]; it is `const`, so it can size an array.
/// `n` is the matrix order (not `n*n`); the length must fit in `usize`.
/// It is not the length of `phi` (`n*n`) or of `omega2` (`n`).
///
/// # Examples
/// ```
/// use ricemath_dynamics::modes_work_len;
/// assert_eq!(modes_work_len(3), 27);
/// let work = [0.0_f64; modes_work_len(2)];
/// assert_eq!(work.len(), 12);
/// ```
///
/// # How it fits
///
/// Call it before [`modes`](fn@crate::modes) and make the work list with this length.
///
/// # See also
/// - [`modes`]: the eigen solution that uses the work memory.
///
/// # Units and range
/// Units: `n` and the result are element counts. Range: `n >= 1` with `3 n n` representable
/// in `usize`; a larger `n` gives `usize::MAX`.
///
/// # References
///
/// - Method: `docs/methods/modes.md#modes_work_len`
/// - Status: complete (definition; see the method section).
#[must_use]
///
/// Calculation policy: this query uses no floating-point arithmetic.
///
/// # References
///
/// - Method: `docs/methods/modes.md#modes_work_len`
/// - Status: complete (definition; see the method section).
pub const fn modes_work_len(n: usize) -> usize {
    3_usize.saturating_mul(n).saturating_mul(n)
}

fn entry<T: Float>(a: &[T], n: usize, i: usize, j: usize) -> T {
    a.get(i * n + j).copied().unwrap_or(T::ZERO)
}

fn put<T: Float>(a: &mut [T], n: usize, i: usize, j: usize, value: T) {
    if let Some(slot) = a.get_mut(i * n + j) {
        *slot = value;
    }
}

fn matrix_check<T: Float>(a: &[T], size: usize, name: &'static str) -> Result<(), Error<T>> {
    if a.len() < size {
        return Err(invalid(name, "slice is too short"));
    }
    for &value in a.iter().take(size) {
        check_finite(name, value)?;
    }
    Ok(())
}

fn cholesky<T: Float>(m: &[T], l: &mut [T], n: usize) -> Result<(), Error<T>> {
    l.fill(T::ZERO);
    for j in 0..n {
        let mut d = entry(m, n, j, j);
        let mut sum = T::ZERO;
        for r in 0..j {
            let v = entry(l, n, j, r);
            sum = sum + v * v;
        }
        d = d - sum;
        if d <= T::ZERO || d.is_nan() {
            return Err(Error::NotPositiveDefinite { column: j });
        }
        let pivot = d.sqrt();
        put(l, n, j, j, pivot);
        for i in j + 1..n {
            let mut sum = T::ZERO;
            for r in 0..j {
                sum = sum + entry(l, n, i, r) * entry(l, n, j, r);
            }
            put(l, n, i, j, (entry(m, n, i, j) - sum) / pivot);
        }
    }
    Ok(())
}

fn transform<T: Float>(l: &[T], a: &mut [T], n: usize) {
    for j in 0..n {
        for i in 0..n {
            let mut sum = T::ZERO;
            for r in 0..i {
                sum = sum + entry(l, n, i, r) * entry(a, n, r, j);
            }
            put(a, n, i, j, (entry(a, n, i, j) - sum) / entry(l, n, i, i));
        }
    }
    for i in 0..n {
        for j in 0..n {
            let mut sum = T::ZERO;
            for r in 0..j {
                sum = sum + entry(a, n, i, r) * entry(l, n, j, r);
            }
            put(a, n, i, j, (entry(a, n, i, j) - sum) / entry(l, n, j, j));
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            let value = (entry(a, n, i, j) + entry(a, n, j, i)) / T::TWO;
            put(a, n, i, j, value);
            put(a, n, j, i, value);
        }
    }
}

fn columns<T: Float>(a: &mut [T], n: usize, p: usize, q: usize, c: T, s: T) {
    for r in 0..n {
        let x = entry(a, n, r, p);
        let y = entry(a, n, r, q);
        put(a, n, r, p, c * x - s * y);
        put(a, n, r, q, s * x + c * y);
    }
}

fn jacobi<T: Float>(a: &mut [T], v: &mut [T], n: usize) -> Result<(), Error<T>> {
    v.fill(T::ZERO);
    for i in 0..n {
        put(v, n, i, i, T::ONE);
    }
    let norm2 = a.iter().fold(T::ZERO, |sum, &x| sum + x * x);
    for _ in 0..30 {
        let mut off = T::ZERO;
        for p in 0..n {
            for q in p + 1..n {
                let x = entry(a, n, p, q);
                off = off + x * x;
            }
        }
        if off <= (T::EPSILON * T::EPSILON) * norm2 {
            return Ok(());
        }
        for p in 0..n {
            for q in p + 1..n {
                let x = entry(a, n, p, q);
                if x == T::ZERO {
                    continue;
                }
                let th = (entry(a, n, q, q) - entry(a, n, p, p)) / (T::TWO * x);
                let mut t = T::ONE / (th.abs() + (th * th + T::ONE).sqrt());
                if th < T::ZERO {
                    t = -t;
                }
                let c = T::ONE / (t * t + T::ONE).sqrt();
                let s = t * c;
                columns(a, n, p, q, c, s);
                for r in 0..n {
                    let x = entry(a, n, p, r);
                    let y = entry(a, n, q, r);
                    put(a, n, p, r, c * x - s * y);
                    put(a, n, q, r, s * x + c * y);
                }
                put(a, n, p, q, T::ZERO);
                put(a, n, q, p, T::ZERO);
                columns(v, n, p, q, c, s);
            }
        }
    }
    Err(Error::NotConverged { sweeps: 30 })
}

fn finish<T: Float>(l: &[T], v: &[T], n: usize, omega2: &mut [T], phi: &mut [T]) {
    for j in 0..n {
        for i in (0..n).rev() {
            let mut sum = T::ZERO;
            for r in i + 1..n {
                sum = sum + entry(l, n, r, i) * entry(phi, n, j, r);
            }
            put(phi, n, j, i, (entry(v, n, i, j) - sum) / entry(l, n, i, i));
        }
    }
    for j in 1..n {
        let mut i = j;
        while i > 0 && entry(omega2, 1, i, 0) < entry(omega2, 1, i - 1, 0) {
            omega2.swap(i, i - 1);
            for r in 0..n {
                phi.swap(i * n + r, (i - 1) * n + r);
            }
            i -= 1;
        }
    }
    for mode in phi.chunks_exact_mut(n) {
        let max = mode.iter().fold(T::ZERO, |m, x| m.max(x.abs()));
        if mode
            .iter()
            .find(|x| T::TWO * x.abs() >= max)
            .is_some_and(|x| *x < T::ZERO)
        {
            for x in mode {
                *x = -*x;
            }
        }
    }
}

/// Solves `K phi = omega2 M phi` with `phi_j^T M phi_j = 1`.
/// Use it to find the natural frequencies and the shake patterns (the modes) of a system with
/// many masses, from its mass matrix and stiffness matrix.
///
/// Symmetric finite `k` and positive definite `m` contain at least `n*n` row-major
/// entries, with `n >= 1`. Outputs have at least `n` and `n*n` entries;
/// `phi[j*n+i]` is component `i` of mode `j`, ordered by rising `omega2`.
/// Work contains at least `modes_work_len(n)` entries (see [`modes_work_len`]). Each mode follows the
/// sign rule: its first component at least half the maximum magnitude is positive.
///
/// # Usage
/// Use it for all modes of a small dense MDOF system; one SDOF system needs only
/// [`Sdof::from_mass_stiffness`](crate::Sdof::from_mass_stiffness).
/// Give `k` and `m` in one consistent unit system; both symmetric, `m` positive definite.
/// `omega2` is `omega^2` in (radians per unit time)^2: take the square root for `omega`.
/// A common mistake is to give weights where `m` needs masses.
///
/// # Errors
/// Returns `InvalidInput` for zero or unrepresentable order (`"n"`), nonfinite matrix
/// entries (`"k"`, `"m"`) or short slices (`"k"`, `"m"`, `"omega2"`, `"phi"`, `"work"`);
/// `NotPositiveDefinite` for a nonpositive Cholesky pivot of `m`; `NotConverged` if cyclic
/// Jacobi does not converge within 30 sweeps.
///
/// # Examples
/// ```
/// use ricemath_dynamics::modes;
/// let (mut omega2, mut phi, mut work) = ([0.0_f64], [0.0], [0.0; 3]);
/// modes(&[8.0], &[2.0], 1, &mut omega2, &mut phi, &mut work)?;
/// assert!((omega2[0] - 4.0).abs() < 1e-14);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # How it fits
///
/// Call [`modes_work_len`] first for the work list. Then call
/// [`participation`](crate::participation) for each mode and add the peaks with
/// [`srss`](crate::srss) or [`cqc`](crate::cqc). The square roots of `omega2` are the
/// frequencies for [`rayleigh_coefficients`](crate::rayleigh_coefficients). The method uses the
/// [Cholesky decomposition](https://en.wikipedia.org/wiki/Cholesky_decomposition) and the
/// [Jacobi eigenvalue algorithm](https://en.wikipedia.org/wiki/Jacobi_eigenvalue_algorithm);
/// see also [normal modes](https://en.wikipedia.org/wiki/Normal_mode).
///
/// # See also
/// - [`modes_work_len`]: the length of `work`.
/// - [`participation`](crate::participation): the factor and effective mass of a mode.
/// - [`cqc`](crate::cqc): combines peak modal responses.
///
/// # Units and range
/// Units: `k` force/length, `m` mass; `omega2` radians²/time²; `phi` mass-normalized
/// (1/sqrt(mass)).
/// Range: `n >= 1` with `n*n` representable; `k` and `m` `n*n` finite symmetric values, `m`
/// positive definite; buffers as listed under # Errors.
///
/// # References
///
/// - Method: `docs/methods/modes.md#modes`
/// - Golub and Van Loan (unknown), Matrix Computations; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: general arithmetic and constants use the caller type (`f32` or `f64`).
pub fn modes<T: Float>(
    k: &[T],
    m: &[T],
    n: usize,
    omega2: &mut [T],
    phi: &mut [T],
    work: &mut [T],
) -> Result<(), Error<T>> {
    let size = n
        .checked_mul(n)
        .filter(|&s| s <= usize::MAX / 3)
        .filter(|_| n > 0)
        .ok_or_else(|| invalid("n", "order must be positive and fit in usize"))?;
    matrix_check(k, size, "k")?;
    matrix_check(m, size, "m")?;
    for (length, required, name) in [
        (omega2.len(), n, "omega2"),
        (phi.len(), size, "phi"),
        (work.len(), modes_work_len(n), "work"),
    ] {
        if length < required {
            return Err(invalid(name, "slice is too short"));
        }
    }
    let (l, rest) = work.split_at_mut(size);
    let (a, rest) = rest.split_at_mut(size);
    let (v, _) = rest.split_at_mut(size);
    cholesky(m, l, n)?;
    for (to, &from) in a.iter_mut().zip(k) {
        *to = from;
    }
    transform(l, a, n);
    jacobi(a, v, n)?;
    for (j, value) in omega2.iter_mut().take(n).enumerate() {
        *value = entry(a, n, j, j);
    }
    let (phi, _) = phi.split_at_mut(size);
    finish(l, v, n, omega2, phi);
    Ok(())
}

#[cfg(test)]
mod mutation_tests {
    use super::{finish, jacobi};
    #[test]
    fn jacobi_stops_at_relative_squared_norm_boundary() {
        // An off-diagonal epsilon has squared norm below 2 epsilon^2;
        // twice epsilon is above it. Rotating equal diagonals changes V.
        for (scale, rotates) in [(1.0_f64, false), (2.0, true)] {
            let x = scale * f64::EPSILON;
            let mut a = [1.0, x, x, 1.0];
            let mut v = [0.0; 4];
            jacobi(&mut a, &mut v, 2).unwrap();
            let diagonal = v.first().copied().unwrap();
            if rotates {
                assert!(diagonal < 0.75);
            } else {
                assert_eq!(diagonal.to_bits(), 1.0_f64.to_bits());
            }
        }
    }

    #[test]
    fn sign_rule_skips_components_smaller_than_half_the_maximum() {
        let l = [1.0_f64, 0.0, 0.0, 1.0];
        let v = [-0.25, 1.0, 1.0, 0.0];
        let mut values = [1.0, 2.0];
        let mut phi = [0.0; 4];
        finish(&l, &v, 2, &mut values, &mut phi);
        for (got, want) in phi.iter().zip([-0.25_f64, 1.0, 1.0, 0.0]) {
            assert_eq!(got.to_bits(), want.to_bits());
        }
    }

    #[test]
    fn zero_shape_components_keep_their_sign_bits() {
        // Back substitution of a zero column through the identity is zero;
        // zero is not negative and must not trigger a sign reversal.
        let mut values = [0.0_f64];
        let mut phi = [1.0];
        finish(&[1.0], &[0.0], 1, &mut values, &mut phi);
        assert_eq!(phi.first().copied().unwrap().to_bits(), 0);
    }
}
