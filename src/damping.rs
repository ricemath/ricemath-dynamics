//! Damping helpers: Rayleigh damping coefficients and ratios, and the damping ratio from a free
//! decay record or from the half-power frequencies.
//!
//! Implemented by row `DAMPING-ESTIMATES`; tested in `tests/damping.rs` and specified in
//! `spec/damping.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_coefficients<T: Float>(omega_i: T, omega_j: T, zeta_i: T, zeta_j: T) -> Result<[T; 2], Error<T>>
//! pub fn rayleigh_ratio<T: Float>(a0: T, a1: T, omega: T) -> Result<T, Error<T>>
//! pub fn zeta_from_decay<T: Float>(u_first: T, u_last: T, cycles: u32) -> Result<T, Error<T>>
//! pub fn zeta_from_half_power<T: Float>(f1: T, f2: T) -> Result<T, Error<T>>
//! ```
//!
//! Rayleigh damping `c = a0 m + a1 k` gives `zeta(omega) = a0 / (2 omega) + a1 omega / 2`.
//! `rayleigh_coefficients` gives `[a0, a1]` so that the two modes get `zeta_i`, `zeta_j`:
//!
//! ```text
//! d = (omega_j - omega_i) * (omega_j + omega_i)
//! a0 = 2 * omega_i * omega_j * (zeta_i * omega_j - zeta_j * omega_i) / d
//! a1 = 2 * (zeta_j * omega_j - zeta_i * omega_i) / d
//! ```
//!
//! Inputs: `omega_i` finite and > 0 (`"omega_i"`); `omega_j` finite, > 0 and not equal to
//! `omega_i` (`"omega_j"`); `zeta_i`, `zeta_j` finite and >= 0 (`"zeta_i"`, `"zeta_j"`).
//!
//! `rayleigh_ratio`: `a0 / (2 * omega) + a1 * omega / 2`; inputs `a0`, `a1` finite (`"a0"`,
//! `"a1"`), `omega` finite and > 0 (`"omega"`).
//!
//! `zeta_from_decay`: the logarithmic decrement `delta = ln(u_first / u_last) / cycles` of two
//! peaks `cycles` periods apart, and `zeta = delta / hypot(2 pi, delta)` (exact for viscous
//! damping). Inputs: `u_first` finite and > 0 (`"u_first"`); `u_last` finite, > 0 and
//! <= `u_first` (`"u_last"`); `cycles >= 1` (`"cycles"`).
//!
//! `zeta_from_half_power`: the two frequencies where the displacement amplitude is the peak
//! amplitude over `sqrt(2)`; the exact relation is `sin(2 theta) = 2 zeta sqrt(1 - zeta^2)`,
//! `zeta = sin(theta)`, so
//! `zeta = sin(atan2((f2 - f1) * (f2 + f1), f1 * f1 + f2 * f2) / 2)` (any frequency unit).
//! Inputs: `f1` finite and > 0 (`"f1"`); `f2` finite and > `f1` (`"f2"`).
//!
//! Fixture rows: `args` = `omega_i,omega_j,zeta_i,zeta_j` / `a0,a1,omega` /
//! `u_first,u_last,cycles` / `f1,f2`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.

use crate::error::{check_finite, check_nonnegative, check_positive, invalid};
use crate::{Error, Float};

/// Returns Rayleigh coefficients `[a0, a1]` for two modal damping ratios.
///
/// With `d = (omega_j - omega_i) * (omega_j + omega_i)`, the coefficients are
/// `a0 = 2 omega_i omega_j (zeta_i omega_j - zeta_j omega_i) / d` and
/// `a1 = 2 (zeta_j omega_j - zeta_i omega_i) / d`. Coefficients may be negative.
///
/// # Usage
/// Use it to fit `c = a0 m + a1 k` to the damping of two modes; to evaluate the fit at
/// another frequency use [`rayleigh_ratio`].
/// `omega_i`, `omega_j`: finite, > 0, different, in radians per unit time (not Hz).
/// `zeta_i`, `zeta_j`: finite, >= 0, as ratios (0.05, not 5 percent).
///
/// # Errors
/// Returns [`Error::InvalidInput`] if frequencies are not finite, positive and distinct,
/// or if damping ratios are not finite and nonnegative. Checks follow argument order.
///
/// # Examples
/// ```
/// use ricemath_dynamics::{rayleigh_coefficients, rayleigh_ratio};
/// let [a0, a1] = rayleigh_coefficients(2.0_f64, 6.0, 0.05, 0.03)?;
/// assert!((rayleigh_ratio(a0, a1, 2.0)? - 0.05).abs() < 1e-15);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`rayleigh_ratio`]: the inverse direction, the ratio at one frequency.
/// - [`zeta_from_decay`]: a modal ratio from a free decay record.
/// - [`zeta_from_half_power`]: a modal ratio from a resonance curve.
pub fn rayleigh_coefficients<T: Float>(
    omega_i: T,
    omega_j: T,
    zeta_i: T,
    zeta_j: T,
) -> Result<[T; 2], Error<T>> {
    check_positive("omega_i", omega_i)?;
    check_positive("omega_j", omega_j)?;
    if omega_j == omega_i {
        return Err(invalid("omega_j", "must differ from omega_i"));
    }
    check_nonnegative("zeta_i", zeta_i)?;
    check_nonnegative("zeta_j", zeta_j)?;
    let d = (omega_j - omega_i) * (omega_j + omega_i);
    let a0 = T::TWO * omega_i * omega_j * (zeta_i * omega_j - zeta_j * omega_i) / d;
    let a1 = T::TWO * (zeta_j * omega_j - zeta_i * omega_i) / d;
    Ok([a0, a1])
}

/// Returns the Rayleigh damping ratio `a0 / (2 omega) + a1 omega / 2`.
///
/// # Usage
/// Use it for the damping ratio that known `a0`, `a1` give at one frequency; to find the
/// coefficients use [`rayleigh_coefficients`].
/// `a0` (per unit time) and `a1` (time) are finite; `omega` is finite, > 0, in radians per
/// unit time. Giving `omega` in Hz is a common mistake.
///
/// # Errors
/// Returns [`Error::InvalidInput`] if `a0` or `a1` is not finite, or `omega` is not
/// finite and positive. Coefficients may be negative. Checks follow argument order.
///
/// # Examples
/// ```
/// use ricemath_dynamics::rayleigh_ratio;
/// assert!((rayleigh_ratio(0.2_f64, 0.01, 2.0)? - 0.06).abs() < 1e-15);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`rayleigh_coefficients`]: the inverse, `[a0, a1]` from two modal ratios.
pub fn rayleigh_ratio<T: Float>(a0: T, a1: T, omega: T) -> Result<T, Error<T>> {
    check_finite("a0", a0)?;
    check_finite("a1", a1)?;
    check_positive("omega", omega)?;
    Ok(a0 / (T::TWO * omega) + a1 * omega / T::TWO)
}

/// Estimates viscous damping from two positive free-decay peaks `cycles` periods apart.
///
/// The logarithmic decrement is `delta = ln(u_first / u_last) / cycles`;
/// the exact damping ratio is `delta / hypot(2 pi, delta)`.
///
/// # Usage
/// Use it on a measured free decay; for a frequency sweep use [`zeta_from_half_power`].
/// `u_first`, `u_last`: peaks of one sign in the same unit, `0 < u_last <= u_first`.
/// `cycles >= 1` is the number of periods between them, not the number of peaks counted.
///
/// # Errors
/// Returns [`Error::InvalidInput`] unless peaks are finite with `0 < u_last <= u_first`
/// and `cycles >= 1`. Checks follow argument order.
///
/// # Examples
/// ```
/// use ricemath_dynamics::zeta_from_decay;
/// // The amplitude halves in one period.
/// let zeta = zeta_from_decay(1.0_f64, 0.5, 1)?;
/// assert!((zeta - 0.1097).abs() < 1e-4);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`zeta_from_half_power`]: the same ratio from the half-power frequencies.
/// - [`free_response`](crate::free_response): the decay that a given ratio produces.
pub fn zeta_from_decay<T: Float>(u_first: T, u_last: T, cycles: u32) -> Result<T, Error<T>> {
    check_positive("u_first", u_first)?;
    check_positive("u_last", u_last)?;
    if u_last > u_first {
        return Err(invalid("u_last", "must not exceed u_first"));
    }
    if cycles == 0 {
        return Err(invalid("cycles", "must be at least 1"));
    }
    let delta = (u_first / u_last).ln() / T::from_u32(cycles);
    Ok(delta / T::TAU.hypot(delta))
}

/// Estimates damping from displacement half-power frequencies in any consistent unit.
///
/// Returns `sin(atan2((f2 - f1) (f2 + f1), f1^2 + f2^2) / 2)`, the exact
/// relation for amplitudes equal to the peak amplitude divided by `sqrt(2)`.
///
/// # Usage
/// Use it on a measured resonance curve; for a free decay record use [`zeta_from_decay`].
/// `f1 < f2` are the two frequencies at the peak displacement amplitude over `sqrt(2)`,
/// finite and > 0, both in one unit (Hz or radians per unit time).
/// Common mistakes: points at half the peak amplitude, or swapped frequencies.
///
/// # Errors
/// Returns [`Error::InvalidInput`] unless frequencies are finite with `0 < f1 < f2`.
/// Checks follow argument order.
///
/// # Examples
/// ```
/// use ricemath_dynamics::zeta_from_half_power;
/// let zeta = zeta_from_half_power(0.9_f64, 1.1)?;
/// assert!((zeta - 0.0976).abs() < 1e-4);
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`zeta_from_decay`]: the same ratio from a free decay.
/// - [`resonance_peak`](crate::resonance_peak): the peak that a given ratio produces.
pub fn zeta_from_half_power<T: Float>(f1: T, f2: T) -> Result<T, Error<T>> {
    check_positive("f1", f1)?;
    check_positive("f2", f2)?;
    if f2 <= f1 {
        return Err(invalid("f2", "must exceed f1"));
    }
    Ok((((f2 - f1) * (f2 + f1)).atan2(f1 * f1 + f2 * f2) / T::TWO).sin())
}
/// Forms the row-major Rayleigh matrix `C = a0 M + a1 K`.
///
/// # Usage
/// Supply `n*n` finite entries for each input and at least `n*n` output slots.
/// Coefficients may be negative; unused slice tails are preserved.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for zero or overflowing `n`, then checks
/// `a0`, `a1`, `m`, `k`, and `c` in order. No output is written on error.
///
/// # Examples
/// ```
/// use ricemath_dynamics::damping::rayleigh_damping_matrix;
/// let mut c = [0.0];
/// rayleigh_damping_matrix(0.1, 0.02, &[4.0], &[36.0], 1, &mut c)?;
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`modal_damping_matrix`]: related damping helper.
pub fn rayleigh_damping_matrix<T: Float>(
    a0: T,
    a1: T,
    m: &[T],
    k: &[T],
    n: usize,
    c: &mut [T],
) -> Result<(), Error<T>> {
    let size = matrix_size(n)?;
    check_finite("a0", a0)?;
    check_finite("a1", a1)?;
    finite_matrix(m, size, "m")?;
    finite_matrix(k, size, "k")?;
    buffer_len(c, size, "c")?;
    for ((out, &mass), &stiffness) in c.iter_mut().take(size).zip(m).zip(k) {
        *out = a0 * mass + a1 * stiffness;
    }
    Ok(())
}

/// Forms modal damping `C = (M Phi) diag(2 zeta sqrt(omega2)) (M Phi)^T`.
///
/// # Usage
/// `m` and `c` are row-major; `phi[j*n+i]` is component i of mass-normalized
/// mode j. `work` needs `n*n` slots and holds row-major `M Phi` on success.
/// The result is symmetrized by the mean; unused tails are preserved.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for zero or overflowing `n`, then checks
/// `m`, `phi`, positive `omega2`, nonnegative `zeta`, `work`, and `c` in order.
/// Inputs must be finite and slices long enough. Neither buffer changes on error.
///
/// # Examples
/// ```
/// use ricemath_dynamics::damping::modal_damping_matrix;
/// let mut c = [0.0];
/// modal_damping_matrix(&[4.0], &[0.5], &[9.0], &[0.05], 1, &mut [0.0], &mut c)?;
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`modal_damping_ratios`]: related damping helper.
pub fn modal_damping_matrix<T: Float>(
    m: &[T],
    phi: &[T],
    omega2: &[T],
    zeta: &[T],
    n: usize,
    work: &mut [T],
    c: &mut [T],
) -> Result<(), Error<T>> {
    let size = matrix_size(n)?;
    finite_matrix(m, size, "m")?;
    finite_matrix(phi, size, "phi")?;
    buffer_len(omega2, n, "omega2")?;
    for &w in omega2.iter().take(n) {
        check_positive("omega2", w)?;
    }
    buffer_len(zeta, n, "zeta")?;
    for &z in zeta.iter().take(n) {
        check_nonnegative("zeta", z)?;
    }
    buffer_len(work, size, "work")?;
    buffer_len(c, size, "c")?;
    for (i, row) in work.chunks_exact_mut(n).take(n).enumerate() {
        for (j, out) in row.iter_mut().enumerate() {
            *out = (0..n).fold(T::ZERO, |s, r| s + cell(m, n, i, r) * cell(phi, n, j, r));
        }
    }
    for (i, row) in c.chunks_exact_mut(n).take(n).enumerate() {
        for (l, out) in row.iter_mut().enumerate() {
            *out = omega2
                .iter()
                .zip(zeta)
                .take(n)
                .enumerate()
                .fold(T::ZERO, |s, (j, (&w, &z))| {
                    s + cell(work, n, i, j) * (T::TWO * z * w.sqrt()) * cell(work, n, l, j)
                });
        }
    }
    for i in 0..n {
        for l in i + 1..n {
            let mean = (cell(c, n, i, l) + cell(c, n, l, i)) / T::TWO;
            if let Some(v) = c.get_mut(i * n + l) {
                *v = mean;
            }
            if let Some(v) = c.get_mut(l * n + i) {
                *v = mean;
            }
        }
    }
    Ok(())
}

/// Returns each mass-normalized modal ratio `phi_j^T C phi_j / (2 sqrt(omega2_j))`.
///
/// # Usage
/// Supply row-major `c`, modes stored as `phi[j*n+i]`, positive squared
/// frequencies, and at least `n` output slots. Off-diagonal modal coupling is ignored.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for zero or overflowing `n`, then checks
/// finite `c`, finite `phi`, positive finite `omega2`, and output length in order.
/// No output is written on error; unused tails are preserved.
///
/// # Examples
/// ```
/// use ricemath_dynamics::damping::modal_damping_ratios;
/// let mut zeta = [0.0];
/// modal_damping_ratios(&[1.2], &[0.5], &[9.0], 1, &mut zeta)?;
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
///
/// # See also
/// - [`rayleigh_ratio`]: related damping helper.
pub fn modal_damping_ratios<T: Float>(
    c: &[T],
    phi: &[T],
    omega2: &[T],
    n: usize,
    zeta: &mut [T],
) -> Result<(), Error<T>> {
    let size = matrix_size(n)?;
    finite_matrix(c, size, "c")?;
    finite_matrix(phi, size, "phi")?;
    buffer_len(omega2, n, "omega2")?;
    for &w in omega2.iter().take(n) {
        check_positive("omega2", w)?;
    }
    buffer_len(zeta, n, "zeta")?;
    for (j, (out, &w)) in zeta.iter_mut().zip(omega2).take(n).enumerate() {
        let mut sum = T::ZERO;
        for i in 0..n {
            let cp = (0..n).fold(T::ZERO, |s, l| s + cell(c, n, i, l) * cell(phi, n, j, l));
            sum = sum + cell(phi, n, j, i) * cp;
        }
        *out = sum / (T::TWO * w.sqrt());
    }
    Ok(())
}
fn matrix_size<T>(n: usize) -> Result<usize, Error<T>> {
    n.checked_mul(n)
        .filter(|_| n > 0)
        .ok_or_else(|| invalid("n", "order must be positive and fit in usize"))
}
fn buffer_len<T>(a: &[T], size: usize, name: &'static str) -> Result<(), Error<T>> {
    if a.len() < size {
        return Err(invalid(name, "slice is too short"));
    }
    Ok(())
}
fn finite_matrix<T: Float>(a: &[T], size: usize, name: &'static str) -> Result<(), Error<T>> {
    buffer_len(a, size, name)?;
    for &value in a.iter().take(size) {
        check_finite(name, value)?;
    }
    Ok(())
}
fn cell<T: Float>(a: &[T], n: usize, i: usize, j: usize) -> T {
    a.get(i * n + j).copied().unwrap_or(T::ZERO)
}
