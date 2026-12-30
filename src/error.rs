//! The error type of every function, and the shared input checks.
//!
//! Design point D3 (`PLAN.md`). A function checks its inputs first, in the order of its
//! arguments, and computes nothing before they pass. The first input that fails is the name
//! in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no result.
///
/// ```
/// use ricemath_dynamics::{Error, Sdof};
/// let e = Sdof::new(-1.0_f64, 0.05).unwrap_err();
/// assert!(matches!(e, Error::InvalidInput { name: "omega", .. }));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error<T> {
    /// An input is not valid: NaN, infinite, outside its domain, or a slice that is too short.
    InvalidInput {
        /// The name of the argument (for example `"omega"`, `"zeta"`, `"t"`, `"dt"`, `"p"`,
        /// `"out"`, `"work"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// An explicit time-step method is unstable for this step: `dt` must be less than
    /// `limit`.
    Unstable {
        /// The largest stable time step (exclusive), in the time unit of `omega`.
        limit: T,
    },
    /// A matrix that must be positive definite is not, in the arithmetic of the type: the
    /// mass matrix of a generalized eigenproblem, or in [`newmark_mdof`](crate::newmark::newmark_mdof)
    /// the mass matrix or the effective stiffness `K + 2C/dt + 4M/dt²`.
    NotPositiveDefinite {
        /// The column (from 0) of the first pivot that is not positive.
        column: usize,
    },
    /// An iteration did not converge in its stated number of sweeps.
    NotConverged {
        /// The number of sweeps that were made.
        sweeps: u32,
    },
}

impl<T: fmt::Display> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::Unstable { limit } => write!(f, "unstable: dt must be less than {limit}"),
            Self::NotPositiveDefinite { column } => {
                write!(f, "mass matrix not positive definite at column {column}")
            }
            Self::NotConverged { sweeps } => write!(f, "no convergence after {sweeps} sweeps"),
        }
    }
}

impl<T: fmt::Debug + fmt::Display> core::error::Error for Error<T> {}

/// The error of an argument that is not valid.
pub(crate) fn invalid<T>(name: &'static str, reason: &'static str) -> Error<T> {
    Error::InvalidInput { name, reason }
}

/// Checks that `v` is finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error<T>> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// Checks that `v` is finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error<T>> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks that `v` is finite and not negative.
pub(crate) fn check_nonnegative<T: Float>(name: &'static str, v: T) -> Result<(), Error<T>> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and not negative"))
    }
}

/// Checks that each value of `values` is finite; a result that overflowed is an error, not a NaN.
pub(crate) fn check_result<T: Float>(name: &'static str, values: &[T]) -> Result<(), Error<T>> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "result is not finite (overflow)"))
    }
}

/// Checks that each value of each row of `rows` is finite.
pub(crate) fn check_result_rows<T: Float, const N: usize>(
    name: &'static str,
    rows: &[[T; N]],
) -> Result<(), Error<T>> {
    if rows.iter().all(|row| row.iter().all(|v| v.is_finite())) {
        Ok(())
    } else {
        Err(invalid(name, "result is not finite (overflow)"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_finite, check_nonnegative, check_positive};

    #[test]
    fn checks() {
        assert_eq!(check_finite("t", 1.0_f64), Ok(()));
        assert!(matches!(
            check_finite("t", f64::NAN),
            Err(Error::InvalidInput { name: "t", .. })
        ));
        assert!(check_finite("t", f32::INFINITY).is_err());
        assert_eq!(check_positive("omega", 2.0_f64), Ok(()));
        assert!(check_positive("omega", 0.0_f64).is_err());
        assert!(check_positive("omega", f32::INFINITY).is_err());
        assert_eq!(check_nonnegative("zeta", 0.0_f32), Ok(()));
        assert!(matches!(
            check_nonnegative("zeta", -1e-30_f64),
            Err(Error::InvalidInput { name: "zeta", .. })
        ));
        assert!(check_nonnegative("zeta", f64::NAN).is_err());
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e: Error<f64> = Error::InvalidInput {
            name: "dt",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input dt: x");
        assert_eq!(
            Error::Unstable { limit: 0.5_f64 }.to_string(),
            "unstable: dt must be less than 0.5"
        );
        assert_eq!(
            Error::<f64>::NotPositiveDefinite { column: 1 }.to_string(),
            "mass matrix not positive definite at column 1"
        );
        assert_eq!(
            Error::<f32>::NotConverged { sweeps: 30 }.to_string(),
            "no convergence after 30 sweeps"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
