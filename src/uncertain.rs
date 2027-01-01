//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! A [`Measured`] is a value with a standard deviation. A `_u` function takes one `Measured`
//! for each real input, in the order of the plain function, and gives an [`Uncertain`] result
//! (or a result struct whose fields are each a [`Field`]). The value has the same bits as the
//! result of the plain call. The standard deviation comes from the exact partial derivatives:
//! variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, with `r` the correlation
//! matrix (the identity when none is given). The plain functions are not changed.
//!
//! ```
//! use ricemath_dynamics::uncertain::Measured;
//! use ricemath_dynamics::damping::{rayleigh_ratio, rayleigh_ratio_u};
//! let plain = rayleigh_ratio(0.5_f64, 0.002, 10.0).unwrap();
//! let u = rayleigh_ratio_u(
//!     Measured::new(0.5_f64, 0.01).unwrap(),
//!     Measured::exact(0.002),
//!     Measured::exact(10.0),
//! )
//! .unwrap();
//! assert_eq!(u.value.to_bits(), plain.to_bits());
//! assert!((u.std_dev - 0.01 / 20.0).abs() < 1e-15);
//! ```

use core::fmt;

use crate::error::Error;
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError<T> {
    /// A standard deviation is negative, infinite or NaN (`input` is empty for [`Measured::new`]).
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output (or every output) is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave an error.
    Plain(Error<T>),
}

impl<T: fmt::Display> fmt::Display for UncertainError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl<T: fmt::Debug + fmt::Display> core::error::Error for UncertainError<T> {}

impl<T> From<num_core::measured::UncertainError> for UncertainError<T> {
    fn from(e: num_core::measured::UncertainError) -> Self {
        match e {
            num_core::measured::UncertainError::BadStdDev { input } => Self::BadStdDev { input },
            num_core::measured::UncertainError::BadCorrelation { reason } => {
                Self::BadCorrelation { reason }
            }
            num_core::measured::UncertainError::Unavailable(u) => Self::Unavailable(u),
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl<T> From<Error<T>> for UncertainError<T> {
    fn from(e: Error<T>) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The value and its standard deviation.
    pub output: Uncertain<T>,
    /// The partial derivative of the output with respect to each input (also an exact one).
    pub gradient: [T; N],
}

/// The result of a `_propagate` form with `K` outputs. The gradient of an unavailable output
/// is all zeros.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropagatedMany<T, const N: usize, const K: usize> {
    /// Each output.
    pub outputs: [Field<T>; K],
    /// The gradient of each output.
    pub gradients: [[T; N]; K],
}

/// The standard deviations of the inputs as `f64`, checked.
pub(crate) fn std_f64<T: Float, const N: usize>(
    std: &[T; N],
    names: &[&'static str; N],
) -> Result<[f64; N], UncertainError<T>> {
    let mut out = [0.0; N];
    for ((o, s), name) in out.iter_mut().zip(std).zip(names) {
        if !(s.is_finite() && *s >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *o = s.to_f64();
    }
    Ok(out)
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i)
        .and_then(|row| row.get(j))
        .copied()
        .unwrap_or(f64::NAN)
}

/// Checks that `r` is symmetric, has a diagonal of 1 and is positive semidefinite.
pub(crate) fn check_correlation<T: Float, const N: usize>(
    r: &[[T; N]; N],
) -> Result<[[f64; N]; N], UncertainError<T>> {
    let mut m = [[0.0; N]; N];
    for (mrow, rrow) in m.iter_mut().zip(r) {
        for (x, y) in mrow.iter_mut().zip(rrow) {
            *x = y.to_f64();
        }
    }
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let tol = 1e-12 * (f64::from(u32::try_from(N).unwrap_or(0)) + 1.0);
    for i in 0..N {
        if !at(&m, i, i).is_finite() || (at(&m, i, i) - 1.0).abs() > tol {
            return bad("has a diagonal other than 1");
        }
        for j in 0..i {
            let (a, b) = (at(&m, i, j), at(&m, j, i));
            if !(a.is_finite() && b.is_finite()) || (a - b).abs() > tol {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky with a tolerance: a column with a zero pivot must have a zero remainder.
    let mut l = [[0.0; N]; N];
    for j in 0..N {
        let mut d = at(&m, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        let piv = if d > tol { d.sqrt() } else { 0.0 };
        for i in j + 1..N {
            let mut s = at(&m, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if piv == 0.0 {
                if s.abs() > 1e-9 {
                    return bad("is not positive semidefinite");
                }
            } else if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *c = s / piv;
            }
        }
        if let Some(c) = l.get_mut(j).and_then(|row| row.get_mut(j)) {
            *c = piv;
        }
    }
    Ok(m)
}

/// The standard deviation of `sum g_i g_j u_i u_j r_ij` (identity when `r` is `None`).
pub(crate) fn standard_deviation<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    let sum: f64 = match r {
        None => g.iter().zip(u).map(|(a, b)| (a * b) * (a * b)).sum(),
        Some(r) => g
            .iter()
            .zip(u)
            .zip(r)
            .map(|((gi, ui), row)| {
                g.iter()
                    .zip(u)
                    .zip(row)
                    // Keep the historical factor and term order for finite sums.
                    .map(|((gj, uj), rij)| {
                        if *ui == 0.0 || *uj == 0.0 || *rij == 0.0 {
                            0.0
                        } else {
                            (gi * ui) * (gj * uj) * rij
                        }
                    })
                    .sum::<f64>()
            })
            .sum(),
    };
    if sum.is_finite() {
        return sum.max(0.0).sqrt();
    }
    let m = g
        .iter()
        .zip(u)
        .map(|(a, b)| (a * b).abs())
        .fold(0.0, f64::max);
    if !m.is_finite() || m == 0.0 {
        return f64::INFINITY;
    }
    let scaled: f64 = match r {
        None => g
            .iter()
            .zip(u)
            .map(|(a, b)| {
                let q = (a * b) / m;
                q * q
            })
            .sum(),
        Some(r) => g
            .iter()
            .zip(u)
            .zip(r)
            .map(|((gi, ui), row)| {
                g.iter()
                    .zip(u)
                    .zip(row)
                    .map(|((gj, uj), rij)| {
                        if *ui == 0.0 || *uj == 0.0 || *rij == 0.0 {
                            0.0
                        } else {
                            ((gi * ui) / m) * ((gj * uj) / m) * rij
                        }
                    })
                    .sum::<f64>()
            })
            .sum(),
    };
    m * scaled.max(0.0).sqrt()
}

pub(crate) fn variance<const N: usize>(
    g: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
) -> f64 {
    match r {
        None => g.iter().zip(u).map(|(a, b)| (a * b) * (a * b)).sum(),
        Some(r) => g
            .iter()
            .zip(u)
            .zip(r)
            .map(|((gi, ui), row)| {
                g.iter()
                    .zip(u)
                    .zip(row)
                    .map(|((gj, uj), rij)| {
                        if *ui == 0.0 || *uj == 0.0 || *rij == 0.0 {
                            0.0
                        } else {
                            (gi * ui) * (gj * uj) * rij
                        }
                    })
                    .sum::<f64>()
            })
            .sum(),
    }
}

/// One output from its value, gradient, input deviations and warning.
pub(crate) fn field<T: Float, const N: usize>(
    value: T,
    grad: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
) -> Result<(Uncertain<T>, [T; N]), Unavailable> {
    if !grad.iter().all(|g| g.is_finite()) {
        return Err(Unavailable {
            reason: "the slope of the output is not finite at this point",
        });
    }
    let sd = standard_deviation(grad, u, r);
    if !sd.is_finite() {
        return Err(Unavailable {
            reason: "the standard deviation is not finite",
        });
    }
    let mut g = [T::ZERO; N];
    for (o, x) in g.iter_mut().zip(grad) {
        *o = T::from_f64(*x);
    }
    Ok((
        Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        g,
    ))
}

/// Warning when `v - 2 s` leaves the lower bound `lo` (`open`: the bound itself is outside).
pub(crate) fn low(name: &'static str, v: f64, s: f64, lo: f64, open: bool) -> Option<Warning> {
    let x = v - 2.0 * s;
    let out = if open { x <= lo } else { x < lo };
    out.then_some(Warning {
        kind: WarningKind::NearLimit,
        input: name,
    })
}

/// A warning for `input`.
pub(crate) fn near(input: &'static str) -> Warning {
    Warning {
        kind: WarningKind::NearLimit,
        input,
    }
}

/// The first warning of a list.
pub(crate) fn first<const K: usize>(list: [Option<Warning>; K]) -> Option<Warning> {
    list.into_iter().flatten().next()
}

/// A result with one output, as a `Propagated`.
pub(crate) fn single<T: Float, const N: usize>(
    value: T,
    grad: &[f64; N],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warning: Option<Warning>,
) -> Result<Propagated<T, N>, UncertainError<T>> {
    field(value, grad, u, r, warning)
        .map(|(output, gradient)| Propagated { output, gradient })
        .map_err(UncertainError::Unavailable)
}

type Prepared<const N: usize> = ([f64; N], Option<[[f64; N]; N]>);

/// The deviations and the checked correlation matrix of a call.
pub(crate) fn prepare<T: Float, const N: usize>(
    std: &[T; N],
    names: &[&'static str; N],
    corr: Option<&[[T; N]; N]>,
) -> Result<Prepared<N>, UncertainError<T>> {
    let u = std_f64(std, names)?;
    let r = corr.map(check_correlation).transpose()?;
    Ok((u, r))
}

/// The inputs of a `_u` call as two arrays.
pub(crate) fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    for ((a, b), x) in v.iter_mut().zip(s.iter_mut()).zip(m) {
        *a = x.value();
        *b = x.std_dev();
    }
    (v, s)
}

/// Converts the values of a call to `f64`.
pub(crate) fn to64<T: Float, const N: usize>(v: &[T; N]) -> [f64; N] {
    let mut o = [0.0; N];
    for (a, b) in o.iter_mut().zip(v) {
        *a = b.to_f64();
    }
    o
}

#[cfg(test)]
mod overflow_tests {
    use super::standard_deviation;

    #[test]
    fn overflowed_variance_keeps_zero_terms_and_scales_correlated_terms() {
        assert_eq!(standard_deviation(&[1e200, 1.0], &[0.0, 1.0], None), 1.0);
        let corr = [[1.0, -0.5], [-0.5, 1.0]];
        assert_eq!(
            standard_deviation(&[1e200; 2], &[1.0; 2], Some(&corr)),
            1e200
        );
        assert!(
            (standard_deviation(&[3.0, 4.0], &[2.0, 1.0], None) - 52.0_f64.sqrt()).abs() < 1e-14
        );
    }
}
