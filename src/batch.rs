//! Batch functions: slices in, slices out, for the functions that a user calls for many inputs.
//!
//! The scalar function is the definition. Lane `i` of a batch result has the same bits as the
//! scalar function for element `i`, or its error. The kernels are scalar, AVX2 or NEON
//! with the feature `simd`; [`batch_kernel`] returns the name. The functions allocate nothing.
//!
//! Chosen: [`rayleigh_ratio_batch`] and [`cqc_correlation_batch`]. Their work is a fixed
//! sequence of add, multiply, divide and square root. Left out: the spectrum and time-step
//! functions (a loop with a state that depends on the last step), the pulse, free and harmonic
//! responses and the half-power and decay estimates (time is mostly in exp, sin, cos, atan2 or
//! ln), and the modal functions that sum over modes.

mod kernel;

use crate::error::Error;
use crate::float::Float;
use kernel::{LANES, cqc_correlation_chunk, rayleigh_ratio_chunk};

/// The name of the kernel in use: `"neon"` on ARM64 or `"avx2"` on a processor with AVX2
/// with the feature `simd`, else `"scalar"`.
///
/// # Usage
/// Call it to log which kernel the batch functions run.
///
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_dynamics::batch::batch_kernel()));
/// ```
///
/// # See also
/// - [`rayleigh_ratio_batch`]: a batch function.
///
/// # Units and range
/// Units: none. Range: no input; the result is a fixed name.
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`
/// - Status: complete (definition; see the method section).
#[must_use]
///
/// Calculation policy: this query uses no floating-point arithmetic.
///
/// # References
///
/// - Method: `docs/methods/batch.md#batch_kernel`
/// - Status: complete (definition; see the method section).
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Test hook: while it holds `true`, the batch functions use the scalar kernel.
///
/// Set it in a test to compare the scalar kernel with the AVX2 kernel. It is global.
#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
pub static FORCE_SCALAR_KERNEL: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

/// Why a batch function gave a full or partial result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError<T> {
    /// A slice has the wrong length. Nothing was written.
    Length {
        /// The name of the argument.
        name: &'static str,
        /// The length that the first input slice gives.
        expected: usize,
        /// The length that was found.
        actual: usize,
    },
    /// A lane has an invalid input. Every lane was computed; the lanes with an error hold NaN.
    /// This is the first such lane and the error of the scalar function for it.
    Lane {
        /// The index of the first lane with an error.
        index: usize,
        /// The error of the scalar function.
        error: Error<T>,
    },
}

fn finish<T>(first: Option<(usize, Error<T>)>) -> Result<(), BatchError<T>> {
    first.map_or(Ok(()), |(index, error)| {
        Err(BatchError::Lane { index, error })
    })
}

fn same_len<T>(name: &'static str, expected: usize, actual: usize) -> Result<(), BatchError<T>> {
    if expected == actual {
        Ok(())
    } else {
        Err(BatchError::Length {
            name,
            expected,
            actual,
        })
    }
}

/// [`rayleigh_ratio`](crate::rayleigh_ratio) for many inputs, in chunks of at most 64 lanes.
///
/// # Usage
/// Give `a0`, `a1`, `omega` and `out` with one length. `out[i]` is the scalar result for
/// `a0[i]`, `a1[i]`, `omega[i]`, with the same bits.
///
/// # Errors
/// Returns [`BatchError::Length`] and writes nothing if a slice length differs from `a0`
/// (checked in the order `a1`, `omega`, `out`). Returns [`BatchError::Lane`] for the first
/// lane with an invalid input; its output is NaN and the other lanes are computed.
///
/// # Examples
/// ```
/// use ricemath_dynamics::batch::rayleigh_ratio_batch;
/// let mut out = [0.0_f64; 2];
/// rayleigh_ratio_batch(&[0.2, 0.2], &[0.01, 0.01], &[2.0, 4.0], &mut out)?;
/// assert!((out[0] - 0.06).abs() < 1e-15);
/// # Ok::<(), ricemath_dynamics::batch::BatchError<f64>>(())
/// ```
///
/// # See also
/// - [`rayleigh_ratio`](crate::rayleigh_ratio): the scalar function.
///
/// # Units and range
/// Units: as the scalar function. Range: as the scalar function, for each lane.
///
/// # References
///
/// - Same as `rayleigh_ratio`; its sources and method apply.
///
/// Calculation policy: general arithmetic and constants use the caller type (`f32` or `f64`).
pub fn rayleigh_ratio_batch<T: Float>(
    a0: &[T],
    a1: &[T],
    omega: &[T],
    out: &mut [T],
) -> Result<(), BatchError<T>> {
    let n = a0.len();
    same_len("a1", n, a1.len())?;
    same_len("omega", n, omega.len())?;
    same_len("out", n, out.len())?;
    let mut first = None;
    let chunks = a0
        .chunks(LANES)
        .zip(a1.chunks(LANES))
        .zip(omega.chunks(LANES))
        .zip(out.chunks_mut(LANES));
    for (k, (((x, y), w), o)) in chunks.enumerate() {
        rayleigh_ratio_chunk(x, y, w, o, k * LANES, &mut first);
    }
    finish(first)
}

/// [`cqc_correlation`](crate::cqc_correlation) for many inputs, in chunks of at most 64 lanes.
///
/// # Usage
/// Give `beta`, `zeta` and `out` with one length. `out[i]` is the scalar result for
/// `beta[i]`, `zeta[i]`, with the same bits.
///
/// # Errors
/// Returns [`BatchError::Length`] and writes nothing if a slice length differs from `beta`
/// (checked in the order `zeta`, `out`). Returns [`BatchError::Lane`] for the first lane with
/// an invalid input; its output is NaN and the other lanes are computed.
///
/// # Examples
/// ```
/// use ricemath_dynamics::batch::cqc_correlation_batch;
/// let mut out = [0.0_f64; 2];
/// cqc_correlation_batch(&[1.0, 2.0], &[0.05, 0.05], &mut out)?;
/// assert!((out[0] - 1.0).abs() < 1e-12);
/// # Ok::<(), ricemath_dynamics::batch::BatchError<f64>>(())
/// ```
///
/// # See also
/// - [`cqc_correlation`](crate::cqc_correlation): the scalar function.
///
/// # Units and range
/// Units: as the scalar function. Range: as the scalar function, for each lane.
///
/// # References
///
/// - Same as `cqc_correlation`; its sources and method apply.
///
/// Calculation policy: general arithmetic and constants use the caller type (`f32` or `f64`).
pub fn cqc_correlation_batch<T: Float>(
    beta: &[T],
    zeta: &[T],
    out: &mut [T],
) -> Result<(), BatchError<T>> {
    let n = beta.len();
    same_len("zeta", n, zeta.len())?;
    same_len("out", n, out.len())?;
    let mut first = None;
    let chunks = beta
        .chunks(LANES)
        .zip(zeta.chunks(LANES))
        .zip(out.chunks_mut(LANES));
    for (k, ((b, z), o)) in chunks.enumerate() {
        cqc_correlation_chunk(b, z, o, k * LANES, &mut first);
    }
    finish(first)
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
