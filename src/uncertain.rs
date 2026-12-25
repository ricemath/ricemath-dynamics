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

/// A value with its standard deviation (same unit as the value; for a temperature a difference).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The standard deviation must not be negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Pass the nominal value and its standard deviation in the same units. The function
    /// that receives the measured number checks the nominal value against its input range.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] with an empty `input` for a bad standard deviation. The
    /// value is not checked here: the function that receives it checks its range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::uncertain::Measured;
    /// let input = Measured::new(10.0_f64, 0.5)?;
    /// assert_eq!(input.value(), 10.0);
    /// assert_eq!(input.std_dev(), 0.5);
    /// assert!(Measured::new(10.0_f64, -0.5).is_err());
    /// # Ok::<(), ricemath_dynamics::uncertain::UncertainError<f64>>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::exact`]: an input with zero standard deviation.
    /// - [`Self::value`] and [`Self::std_dev`]: read the stored numbers.
    ///
    /// # Units and range
    ///
    /// Units: the unit of the measured quantity. Range: any value; the receiving function checks it.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`
    /// - Status: complete (definition; see the method section).
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError<T>> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Use an exact input when its uncertainty does not contribute to the result. The
    /// function that receives the input still checks the nominal value against its range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::uncertain::Measured;
    /// let input = Measured::exact(10.0_f64);
    /// assert_eq!(input.value(), 10.0);
    /// assert_eq!(input.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::new`]: an input with a checked standard deviation.
    ///
    /// # Units and range
    ///
    /// Units: the unit of the measured quantity. Range: any value; the receiving function checks it.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`
    /// - Status: complete (definition; see the method section).
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Read the value supplied to [`Self::new`] or [`Self::exact`]. This accessor does
    /// not validate the value against a function's input range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::uncertain::Measured;
    /// let input = Measured::exact(10.0_f32);
    /// assert_eq!(input.value(), 10.0);
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::std_dev`]: the standard deviation paired with this value.
    ///
    /// # Units and range
    ///
    /// Units: the unit of the measured quantity. Range: any value; the receiving function checks it.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`
    /// - Status: complete (definition; see the method section).
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the nonnegative, finite standard deviation in the same units as the nominal
    /// value. An input made with [`Self::exact`] has standard deviation zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::uncertain::Measured;
    /// let input = Measured::new(10.0_f32, 0.5)?;
    /// assert_eq!(input.std_dev(), 0.5);
    /// # Ok::<(), ricemath_dynamics::uncertain::UncertainError<f32>>(())
    /// ```
    ///
    /// # See also
    ///
    /// - [`Self::value`]: the nominal value paired with this standard deviation.
    ///
    /// # Units and range
    ///
    /// Units: the unit of the measured quantity. Range: zero or more, finite.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured`
    /// - Status: complete (definition; see the method section).
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value +/- 2 standard deviations of an input leaves its range, or a corner
    /// of the function is within that distance.
    NearLimit,
}

/// A warning that names the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// What the warning is about.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "near_limit: {}", self.input)
    }
}

/// A result with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value (the bits of the plain result).
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why the output is unavailable.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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

/// The variance `sum g_i g_j u_i u_j r_ij` (identity when `r` is `None`).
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
                    .map(|((gj, uj), rij)| gi * gj * ui * uj * rij)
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
    let sd = variance(grad, u, r).max(0.0).sqrt();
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
        *a = x.value;
        *b = x.std_dev;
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
