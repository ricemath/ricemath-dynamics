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
/// Use it to get the two numbers `a0` and `a1` that make damping from the mass and the
/// stiffness, so that two chosen frequencies get the damping ratios that you want.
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
/// # How it fits
///
/// Take the frequencies from [`modes`](fn@crate::modes) (square roots of `omega2`) and the
/// ratios from tests, for example [`zeta_from_decay`].
/// [`rayleigh_ratio`] checks the result. See
/// [damping](https://en.wikipedia.org/wiki/Damping).
///
/// # See also
/// - [`rayleigh_ratio`]: the inverse direction, the ratio at one frequency.
/// - [`zeta_from_decay`]: a modal ratio from a free decay record.
/// - [`zeta_from_half_power`]: a modal ratio from a resonance curve.
///
/// # Units and range
/// Units: `omega_i`, `omega_j` radians/time; `zeta_i`, `zeta_j` dimensionless; the result
/// `[a0, a1]` is 1/time and time.
/// Range: `omega_i`, `omega_j` finite, > 0 and different; `zeta_i`, `zeta_j` finite and >= 0.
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
/// Use it to find the damping ratio that Rayleigh damping gives at one frequency.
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
/// # How it fits
///
/// It checks [`rayleigh_coefficients`]: at one of the two chosen
/// frequencies it returns the wanted ratio. See [damping
/// ratio](https://en.wikipedia.org/wiki/Damping_ratio).
///
/// # See also
/// - [`rayleigh_coefficients`]: the inverse, `[a0, a1]` from two modal ratios.
///
/// # Units and range
/// Units: `a0` 1/time, `a1` time, `omega` radians/time; the result is dimensionless.
/// Range: `a0`, `a1` finite; `omega` finite and > 0.
pub fn rayleigh_ratio<T: Float>(a0: T, a1: T, omega: T) -> Result<T, Error<T>> {
    check_finite("a0", a0)?;
    check_finite("a1", a1)?;
    check_positive("omega", omega)?;
    Ok(a0 / (T::TWO * omega) + a1 * omega / T::TWO)
}

/// Estimates viscous damping from two positive free-decay peaks `cycles` periods apart.
/// Use it to get the damping ratio of a system from two peaks of a free shake.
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
/// # How it fits
///
/// Use the peaks of a test record, or of a shake from [`free_response`](crate::free_response).
/// Give the result to [`Sdof::new`](crate::Sdof::new) or
/// [`rayleigh_coefficients`]. With a resonance curve instead, use
/// [`zeta_from_half_power`]. See the [logarithmic
/// decrement](https://en.wikipedia.org/wiki/Logarithmic_decrement).
///
/// # See also
/// - [`zeta_from_half_power`]: the same ratio from the half-power frequencies.
/// - [`free_response`](crate::free_response): the decay that a given ratio produces.
///
/// # Units and range
/// Units: `u_first`, `u_last` in one unit (only their ratio is used); `cycles` a count; the
/// result is dimensionless.
/// Range: `u_first`, `u_last` finite and > 0 with `u_last <= u_first`; `cycles >= 1`.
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
/// Use it to get the damping ratio of a system from the two half-power frequencies that you
/// read from a measured resonance curve.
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
/// # How it fits
///
/// It is the other way to measure damping, next to [`zeta_from_decay`].
/// The curve is the kind that [`harmonic_response`](crate::harmonic_response) computes. Give
/// the result to [`Sdof::new`](crate::Sdof::new). See the [half-power
/// point](https://en.wikipedia.org/wiki/Half-power_point).
///
/// # See also
/// - [`zeta_from_decay`]: the same ratio from a free decay.
/// - [`resonance_peak`](crate::resonance_peak): the peak that a given ratio produces.
///
/// # Units and range
/// Units: `f1`, `f2` in one frequency unit (only their ratio is used); the result is
/// dimensionless. Range: `f1`, `f2` finite and > 0 with `f2 > f1`.
pub fn zeta_from_half_power<T: Float>(f1: T, f2: T) -> Result<T, Error<T>> {
    check_positive("f1", f1)?;
    check_positive("f2", f2)?;
    if f2 <= f1 {
        return Err(invalid("f2", "must exceed f1"));
    }
    Ok((((f2 - f1) * (f2 + f1)).atan2(f1 * f1 + f2 * f2) / T::TWO).sin())
}
/// Forms the row-major Rayleigh matrix `C = a0 M + a1 K`.
/// # Usage
/// Supply `n*n` finite entries for each input and at least `n*n` output slots.
/// # Errors
/// Invalid `n`, then nonfinite inputs or short slices in argument order; no writes on error.
/// # Examples
/// ```
/// use ricemath_dynamics::damping::rayleigh_damping_matrix; rayleigh_damping_matrix(0.1, 0.02, &[4.0], &[36.0], 1, &mut [0.0]).unwrap();
/// ```
/// # See also
/// - [`modal_damping_matrix`]: related damping helper.
/// # Units and range
/// Units: `a0` 1/time, `a1` time; with `m` in mass and `k` in force/length, `c` is in
/// force·time/length (per unit mass inputs give 1/time).
/// Range: `n >= 1` with `n*n` representable in `usize`; `a0`, `a1` and every used entry finite;
/// `m`, `k` and `c` hold at least `n*n` entries.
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
    input(m, size, ("m", check_finite))?;
    input(k, size, ("k", check_finite))?;
    buffer_len(c, size, "c")?;
    for ((out, &mass), &stiffness) in c.iter_mut().take(size).zip(m).zip(k) {
        *out = a0 * mass + a1 * stiffness;
    }
    Ok(())
}
/// Forms modal damping `C = (M Phi) diag(2 zeta sqrt(omega2)) (M Phi)^T`.
/// # Usage
/// Row-major matrices; mass-normalized modes `phi[j*n+i]`; `work` holds `n*n` entries of `M Phi`.
/// # Errors
/// Invalid `n`, then short/nonfinite inputs, nonpositive `omega2`, or negative `zeta`
/// in argument order. Neither buffer changes on error.
/// # Examples
/// ```
/// use ricemath_dynamics::damping::modal_damping_matrix; modal_damping_matrix(&[4.0], &[0.5], &[9.0], &[0.05], 1, &mut [0.0], &mut [0.0]).unwrap();
/// ```
/// # See also
/// - [`modal_damping_ratios`]: related damping helper.
/// # Units and range
/// Units: `m` mass; `phi` mass-normalized (1/sqrt(mass)); `omega2` 1/time²; `zeta`
/// dimensionless; `work` sqrt(mass); `c` mass/time (force·time/length).
/// Range: `n >= 1` with `n*n` representable in `usize`; `m`, `phi` finite with `n*n` entries;
/// `omega2` finite and > 0, `zeta` finite and >= 0, `n` values each; `work`, `c` `n*n` slots.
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
    input(m, size, ("m", check_finite))?;
    input(phi, size, ("phi", check_finite))?;
    input(omega2, n, ("omega2", check_positive))?;
    input(zeta, n, ("zeta", check_nonnegative))?;
    buffer_len(work, size, "work")?;
    buffer_len(c, size, "c")?;
    for (i, row) in work.chunks_exact_mut(n).take(n).enumerate() {
        for (j, out) in row.iter_mut().enumerate() {
            *out = (0..n).fold(T::ZERO, |s, r| s + cell(m, n, i, r) * cell(phi, n, j, r));
        }
    }
    for (i, row) in c.chunks_exact_mut(n).take(n).enumerate() {
        for (l, out) in row.iter_mut().enumerate() {
            let mut sum = T::ZERO;
            for (j, (&w, &z)) in omega2.iter().zip(zeta).take(n).enumerate() {
                sum = sum + cell(work, n, i, j) * (T::TWO * z * w.sqrt()) * cell(work, n, l, j);
            }
            *out = sum;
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
/// # Usage
/// Row-major `c`; mass-normalized modes `phi[j*n+i]`; `n` positive squared frequencies and outputs.
/// # Errors
/// Invalid `n`, then short/nonfinite inputs or nonpositive `omega2` in argument order.
/// No writes on error; unused tails are preserved.
/// # Examples
/// ```
/// use ricemath_dynamics::damping::modal_damping_ratios; modal_damping_ratios(&[1.2], &[0.5], &[9.0], 1, &mut [0.0]).unwrap();
/// ```
/// # See also
/// - [`rayleigh_ratio`]: related damping helper.
/// # Units and range
/// Units: `c` mass/time (force·time/length); `phi` mass-normalized (1/sqrt(mass)); `omega2`
/// 1/time²; each written `zeta` is dimensionless.
/// Range: `n >= 1` with `n*n` representable in `usize`; `c`, `phi` finite with `n*n` entries;
/// `omega2` finite and > 0 with `n` values; `zeta` has at least `n` slots.
pub fn modal_damping_ratios<T: Float>(
    c: &[T],
    phi: &[T],
    omega2: &[T],
    n: usize,
    zeta: &mut [T],
) -> Result<(), Error<T>> {
    let size = matrix_size(n)?;
    input(c, size, ("c", check_finite))?;
    input(phi, size, ("phi", check_finite))?;
    input(omega2, n, ("omega2", check_positive))?;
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
    let size = n.checked_mul(n).filter(|_| n > 0);
    size.ok_or_else(|| invalid("n", "invalid order"))
}
fn buffer_len<T>(a: &[T], size: usize, name: &'static str) -> Result<(), Error<T>> {
    a.get(..size)
        .ok_or_else(|| invalid(name, "slice is too short"))?;
    Ok(())
}
type Check<T> = fn(&'static str, T) -> Result<(), Error<T>>;
fn input<T: Float>(a: &[T], size: usize, rule: (&'static str, Check<T>)) -> Result<(), Error<T>> {
    buffer_len(a, size, rule.0)?;
    a.iter().take(size).try_for_each(|&v| (rule.1)(rule.0, v))
}
fn cell<T: Float>(a: &[T], n: usize, i: usize, j: usize) -> T {
    a.get(i * n + j).copied().unwrap_or(T::ZERO)
}
