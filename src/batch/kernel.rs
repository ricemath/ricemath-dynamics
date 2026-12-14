//! Scalar lane kernels of the batch functions.
//!
//! Each kernel handles one chunk of at most [`LANES`] lanes. A lane runs the scalar function, so
//! its bits and its error are those of the scalar function. A lane with an error gets NaN.

use crate::damping::rayleigh_ratio;
use crate::error::Error;
use crate::float::Float;
use crate::modal::cqc_correlation;

/// The largest chunk, in lanes. A chunk lives on the stack; nothing is allocated.
pub(crate) const LANES: usize = 64;

/// The name of the kernel in use: `"scalar"` in this build.
///
/// # Usage
/// Call it to log which kernel the batch functions run.
///
/// # Examples
/// ```
/// assert_eq!(ricemath_dynamics::batch::batch_kernel(), "scalar");
/// ```
///
/// # See also
/// - [`rayleigh_ratio_batch`](crate::batch::rayleigh_ratio_batch): a batch function.
///
/// # Units and range
/// No input; the result is a fixed name.
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Stores `r` in `slot` (NaN on error) and keeps the first error with its lane index.
fn store<T: Float>(
    slot: &mut T,
    r: Result<T, Error<T>>,
    lane: usize,
    first: &mut Option<(usize, Error<T>)>,
) {
    match r {
        Ok(v) => *slot = v,
        Err(e) => {
            *slot = T::NAN;
            if first.is_none() {
                *first = Some((lane, e));
            }
        }
    }
}

/// One chunk of [`rayleigh_ratio`]. `base` is the index of the first lane.
pub(crate) fn rayleigh_ratio_chunk<T: Float>(
    a0: &[T],
    a1: &[T],
    omega: &[T],
    out: &mut [T],
    base: usize,
    first: &mut Option<(usize, Error<T>)>,
) {
    for (i, (((s, &x), &y), &w)) in out.iter_mut().zip(a0).zip(a1).zip(omega).enumerate() {
        store(s, rayleigh_ratio(x, y, w), base + i, first);
    }
}

/// One chunk of [`cqc_correlation`]. `base` is the index of the first lane.
pub(crate) fn cqc_correlation_chunk<T: Float>(
    beta: &[T],
    zeta: &[T],
    out: &mut [T],
    base: usize,
    first: &mut Option<(usize, Error<T>)>,
) {
    for (i, ((s, &b), &z)) in out.iter_mut().zip(beta).zip(zeta).enumerate() {
        store(s, cqc_correlation(b, z), base + i, first);
    }
}
