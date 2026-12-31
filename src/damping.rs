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

use crate::error::{check_finite, check_nonnegative, check_positive, check_result, invalid};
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#rayleigh_coefficients`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
    check_result("result", &[a0, a1])?;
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#rayleigh_ratio`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#zeta_from_decay`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
    check_result("result", &[delta])?;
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#zeta_from_half_power`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#rayleigh_damping_matrix`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (definition; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#modal_damping_matrix`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (derived; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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
    check_result("result", c.get(..size).unwrap_or_default())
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
///
/// # References
///
/// - Method: `docs/methods/damping.md#modal_damping_ratios`
/// - Chopra (unknown), Dynamics of Structures; see-also; locator: missing; not read.
/// - Status: complete (definition; see the method section).
///
/// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
/// Constants are converted to that type before evaluation.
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

// ---------------------------------------------------------------------------------------------
// Numbers with an uncertainty: the `_u` and `_propagate` forms (see `crate::uncertain`).

use crate::uncertain::{
    Field, Measured, Propagated, PropagatedMany, Unavailable, Uncertain, UncertainError, field,
    first, low, near, prepare, single, split, to64,
};

/// The result of [`rayleigh_coefficients_u`]: each field is available or has a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayleighCoefficientsU<T> {
    /// The mass-proportional coefficient `a0`.
    pub a0: Field<T>,
    /// The stiffness-proportional coefficient `a1`.
    pub a1: Field<T>,
}

const RC_NAMES: [&str; 4] = ["omega_i", "omega_j", "zeta_i", "zeta_j"];

/// The Rayleigh coefficients `[a0, a1]` with the standard deviation of each, from the four
/// inputs in the order of [`rayleigh_coefficients`], and the full gradient of each.
/// Both outputs are unavailable when `omega_i` and `omega_j` are within 2 standard deviations
/// of each other (the formula has a pole at `omega_i = omega_j`) and an input has a deviation.
///
/// # Usage
///
/// Use it with a correlation matrix, or to get the gradient (also of an exact input).
/// `corr` is a symmetric positive semidefinite matrix with a diagonal of 1, or `None`.
///
/// # Errors
///
/// The error of the plain call as `Plain`; `BadStdDev` naming the input; `BadCorrelation`;
/// `Unavailable` when both outputs are unavailable.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::rayleigh_coefficients_propagate;
/// let p = rayleigh_coefficients_propagate([6.0_f64, 20.0, 0.05, 0.05], [0.0; 4], None).unwrap();
/// assert_eq!(p.outputs[0].unwrap().std_dev, 0.0);
/// ```
///
/// # How it fits
///
/// The array form of [`rayleigh_coefficients_u`].
///
/// # See also
///
/// - [`rayleigh_coefficients`]: the plain call.
///
/// # Units and range
/// Units: as the plain call; the standard deviation has the unit of its input.
/// Range: as the plain call; `near_limit` when `omega +/- 2 std_dev` or `zeta - 2 std_dev`
/// leaves its range.
///
/// # References
///
/// - Same as `rayleigh_coefficients`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn rayleigh_coefficients_propagate<T: Float>(
    values: [T; 4],
    std_dev: [T; 4],
    corr: Option<&[[T; 4]; 4]>,
) -> Result<PropagatedMany<T, 4, 2>, UncertainError<T>> {
    let [wi, wj, zi, zj] = values;
    let [a0, a1] = rayleigh_coefficients(wi, wj, zi, zj)?;
    let (u, r) = prepare(&std_dev, &RC_NAMES, corr)?;
    let [wi, wj, zi, zj] = to64(&values);
    let [swi, swj, szi, szj] = u;
    let d = (wj - wi) * (wj + wi);
    let (v0, v1) = (
        2.0 * wi * wj * (zi * wj - zj * wi) / d,
        2.0 * (zj * wj - zi * wi) / d,
    );
    let dd = [-2.0 * wi, 2.0 * wj, 0.0, 0.0];
    let n0 = [
        2.0 * wj * (zi * wj - zj * wi) - 2.0 * wi * wj * zj,
        2.0 * wi * (zi * wj - zj * wi) + 2.0 * wi * wj * zi,
        2.0 * wi * wj * wj,
        -2.0 * wi * wi * wj,
    ];
    let n1 = [-2.0 * zi, 2.0 * zj, -2.0 * wi, 2.0 * wj];
    let (mut g0, mut g1) = ([0.0; 4], [0.0; 4]);
    for (((o0, o1), (a, b)), c) in g0
        .iter_mut()
        .zip(g1.iter_mut())
        .zip(n0.iter().zip(&n1))
        .zip(&dd)
    {
        *o0 = (a - v0 * c) / d;
        *o1 = (b - v1 * c) / d;
    }
    let warn = first([
        low("omega_i", wi, swi, 0.0, true),
        low("omega_j", wj, swj, 0.0, true),
        low("zeta_i", zi, szi, 0.0, false),
        low("zeta_j", zj, szj, 0.0, false),
    ]);
    // Pole: the standard deviation of omega_j - omega_i against the distance of the two.
    let rho = r
        .as_ref()
        .and_then(|m| m.first())
        .and_then(|row| row.get(1))
        .copied()
        .unwrap_or(0.0);
    let var_diff = swi * swi + swj * swj - 2.0 * rho * swi * swj;
    let pole = (swi > 0.0 || swj > 0.0) && (wj - wi).abs() <= 2.0 * var_diff.max(0.0).sqrt();
    let reason = Unavailable {
        reason: "omega_i and omega_j are within 2 std_dev of each other: the formula has a pole",
    };
    let make = |value: T, g: &[f64; 4]| -> (Field<T>, [T; 4]) {
        if pole {
            return (Err(reason), [T::ZERO; 4]);
        }
        match field(value, g, &u, r.as_ref(), warn) {
            Ok((o, gr)) => (Ok(o), gr),
            Err(e) => (Err(e), [T::ZERO; 4]),
        }
    };
    let (f0, gr0) = make(a0, &g0);
    let (f1, gr1) = make(a1, &g1);
    if let (Err(e), Err(_)) = (&f0, &f1) {
        return Err(UncertainError::Unavailable(*e));
    }
    Ok(PropagatedMany {
        outputs: [f0, f1],
        gradients: [gr0, gr1],
    })
}

/// [`rayleigh_coefficients`] for measured numbers: one [`Measured`] for each input, in the
/// order of the plain function. The values have the bits of the plain result.
///
/// # Usage
///
/// Use it when the frequencies or damping ratios of the two modes have an uncertainty. For no
/// uncertainty use [`rayleigh_coefficients`].
///
/// # Errors
///
/// As [`rayleigh_coefficients_propagate`] (without a correlation matrix).
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::rayleigh_coefficients_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let r = rayleigh_coefficients_u(m(6.0_f64, 0.1), m(20.0, 0.1), m(0.05, 0.005), m(0.05, 0.005)).unwrap();
/// assert!(r.a0.unwrap().std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`rayleigh_coefficients`], each with a standard deviation.
///
/// # See also
///
/// - [`rayleigh_coefficients_propagate`]: the array form with a correlation matrix.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `rayleigh_coefficients`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn rayleigh_coefficients_u<T: Float>(
    omega_i: Measured<T>,
    omega_j: Measured<T>,
    zeta_i: Measured<T>,
    zeta_j: Measured<T>,
) -> Result<RayleighCoefficientsU<T>, UncertainError<T>> {
    let (v, s) = split([omega_i, omega_j, zeta_i, zeta_j]);
    let p = rayleigh_coefficients_propagate(v, s, None)?;
    let [a0, a1] = p.outputs;
    Ok(RayleighCoefficientsU { a0, a1 })
}

/// The Rayleigh damping ratio with its standard deviation and gradient: the array form of
/// [`rayleigh_ratio_u`], with an optional correlation matrix.
///
/// # Usage
///
/// Use it with a correlation matrix, or to get the gradient (also of an exact input).
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::rayleigh_ratio_propagate;
/// let p = rayleigh_ratio_propagate([0.5_f64, 0.002, 10.0], [0.0; 3], None).unwrap();
/// assert!((p.gradient[0] - 0.05).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`rayleigh_ratio_u`].
///
/// # See also
///
/// - [`rayleigh_ratio`]: the plain call.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call; `near_limit` when `omega - 2 std_dev <= 0`.
///
/// # References
///
/// - Same as `rayleigh_ratio`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn rayleigh_ratio_propagate<T: Float>(
    values: [T; 3],
    std_dev: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError<T>> {
    let [va, vb, vw] = values;
    let value = rayleigh_ratio(va, vb, vw)?;
    let (u, r) = prepare(&std_dev, &["a0", "a1", "omega"], corr)?;
    let [a0, a1, w] = to64(&values);
    let g = [1.0 / (2.0 * w), w / 2.0, -a0 / (2.0 * w * w) + a1 / 2.0];
    let sw = u.get(2).copied().unwrap_or(0.0);
    let warn = low("omega", w, sw, 0.0, true);
    single(value, &g, &u, r.as_ref(), warn)
}

/// [`rayleigh_ratio`] for measured numbers.
///
/// # Usage
///
/// Use it when `a0`, `a1` or `omega` has an uncertainty. For no uncertainty use
/// [`rayleigh_ratio`].
///
/// # Errors
///
/// As [`rayleigh_ratio_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::rayleigh_ratio_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let z = rayleigh_ratio_u(Measured::exact(0.5_f64), Measured::exact(0.002), Measured::new(10.0, 0.1).unwrap()).unwrap();
/// assert!(z.std_dev > 0.0 && z.warning.is_none());
/// ```
///
/// # How it fits
///
/// Same inputs as [`rayleigh_ratio`], each with a standard deviation.
///
/// # See also
///
/// - [`rayleigh_ratio_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `rayleigh_ratio`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn rayleigh_ratio_u<T: Float>(
    a0: Measured<T>,
    a1: Measured<T>,
    omega: Measured<T>,
) -> Result<Uncertain<T>, UncertainError<T>> {
    let (v, s) = split([a0, a1, omega]);
    Ok(rayleigh_ratio_propagate(v, s, None)?.output)
}

/// The damping ratio of a decay with its standard deviation and gradient: the array form of
/// [`zeta_from_decay_u`]. `cycles` stays an integer.
///
/// # Usage
///
/// Use it with a correlation matrix of `u_first` and `u_last`, or to get the gradient.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::zeta_from_decay_propagate;
/// let p = zeta_from_decay_propagate([1.0_f64, 0.5], [0.0; 2], 3, None).unwrap();
/// assert!(p.gradient[0] > 0.0 && p.gradient[1] < 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`zeta_from_decay_u`].
///
/// # See also
///
/// - [`zeta_from_decay`]: the plain call.
///
/// # Units and range
/// Units: the amplitudes in one unit. Range: as the plain call; `near_limit` when
/// `u_last + 2 std_dev` passes `u_first` or an amplitude minus 2 `std_dev` reaches 0.
///
/// # References
///
/// - Same as `zeta_from_decay`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn zeta_from_decay_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    cycles: u32,
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError<T>> {
    let [vf, vl] = values;
    let value = zeta_from_decay(vf, vl, cycles)?;
    let (u, r) = prepare(&std_dev, &["u_first", "u_last"], corr)?;
    let [uf, ul] = to64(&values);
    let n = f64::from(cycles);
    let delta = Float::ln(uf / ul) / n;
    let h = Float::hypot(core::f64::consts::TAU, delta);
    let dz = core::f64::consts::TAU * core::f64::consts::TAU / (h * h * h);
    let g = [dz / (n * uf), -dz / (n * ul)];
    let [sf, sl] = u;
    let warn = first([
        low("u_first", uf, sf, 0.0, true),
        low("u_last", ul, sl, 0.0, true),
        (ul + 2.0 * sl > uf - 2.0 * sf && (sf > 0.0 || sl > 0.0)).then_some(near("u_last")),
    ]);
    single(value, &g, &u, r.as_ref(), warn)
}

/// [`zeta_from_decay`] for measured peaks.
///
/// # Usage
///
/// Use it when the two peak amplitudes have an uncertainty. `cycles` stays plain.
///
/// # Errors
///
/// As [`zeta_from_decay_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::zeta_from_decay_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let z = zeta_from_decay_u(m(1.0_f64, 0.01), m(0.5, 0.01), 3).unwrap();
/// assert!(z.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`zeta_from_decay`], each peak with a standard deviation.
///
/// # See also
///
/// - [`zeta_from_decay_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `zeta_from_decay`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn zeta_from_decay_u<T: Float>(
    u_first: Measured<T>,
    u_last: Measured<T>,
    cycles: u32,
) -> Result<Uncertain<T>, UncertainError<T>> {
    let (v, s) = split([u_first, u_last]);
    Ok(zeta_from_decay_propagate(v, s, cycles, None)?.output)
}

/// The damping ratio from the half-power frequencies with its standard deviation and
/// gradient: the array form of [`zeta_from_half_power_u`].
///
/// # Usage
///
/// Use it with a correlation matrix of `f1` and `f2`, or to get the gradient.
///
/// # Errors
///
/// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::zeta_from_half_power_propagate;
/// let p = zeta_from_half_power_propagate([9.0_f64, 11.0], [0.0; 2], None).unwrap();
/// assert!(p.gradient[0] < 0.0 && p.gradient[1] > 0.0);
/// ```
///
/// # How it fits
///
/// Lower-level form of [`zeta_from_half_power_u`].
///
/// # See also
///
/// - [`zeta_from_half_power`]: the plain call.
///
/// # Units and range
/// Units: any frequency unit. Range: as the plain call; `near_limit` when `f1 - 2 std_dev`
/// reaches 0 or `f2 - 2 std_dev` reaches `f1 + 2 std_dev`.
///
/// # References
///
/// - Same as `zeta_from_half_power`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn zeta_from_half_power_propagate<T: Float>(
    values: [T; 2],
    std_dev: [T; 2],
    corr: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError<T>> {
    let [v1, v2] = values;
    let value = zeta_from_half_power(v1, v2)?;
    let (u, r) = prepare(&std_dev, &["f1", "f2"], corr)?;
    let [f1, f2] = to64(&values);
    let theta = Float::atan2((f2 - f1) * (f2 + f1), f1 * f1 + f2 * f2);
    let c = Float::cos(theta / 2.0) / 2.0;
    let q = (f1 * f1) * (f1 * f1) + (f2 * f2) * (f2 * f2);
    let g = [c * (-2.0 * f1 * f2 * f2 / q), c * (2.0 * f2 * f1 * f1 / q)];
    let [s1, s2] = u;
    let warn = first([
        low("f1", f1, s1, 0.0, true),
        (f2 - 2.0 * s2 <= f1 + 2.0 * s1 && (s1 > 0.0 || s2 > 0.0)).then_some(near("f2")),
    ]);
    single(value, &g, &u, r.as_ref(), warn)
}

/// [`zeta_from_half_power`] for measured frequencies.
///
/// # Usage
///
/// Use it when `f1` or `f2` has an uncertainty.
///
/// # Errors
///
/// As [`zeta_from_half_power_propagate`].
///
/// # Examples
///
/// ```
/// use ricemath_dynamics::damping::zeta_from_half_power_u;
/// use ricemath_dynamics::uncertain::Measured;
/// let m = |v, s| Measured::new(v, s).unwrap();
/// let z = zeta_from_half_power_u(m(9.0_f64, 0.05), m(11.0, 0.05)).unwrap();
/// assert!(z.std_dev > 0.0);
/// ```
///
/// # How it fits
///
/// Same inputs as [`zeta_from_half_power`], each with a standard deviation.
///
/// # See also
///
/// - [`zeta_from_half_power_propagate`]: the array form.
///
/// # Units and range
/// Units: as the plain call. Range: as the plain call.
///
/// # References
///
/// - Same as `zeta_from_half_power`; its sources and method apply.
///
/// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
/// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
/// First-order sigma is a local linear approximation. A `near_limit` warning marks
/// a nearby domain boundary or corner; an unavailable field has no usable sigma.
/// See [`crate::uncertain`] for warnings and unavailable output semantics.
pub fn zeta_from_half_power_u<T: Float>(
    f1: Measured<T>,
    f2: Measured<T>,
) -> Result<Uncertain<T>, UncertainError<T>> {
    let (v, s) = split([f1, f2]);
    Ok(zeta_from_half_power_propagate(v, s, None)?.output)
}
