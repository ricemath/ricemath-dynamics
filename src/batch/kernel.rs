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

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
mod fast {
    use super::LANES;
    use crate::float::Float;
    use crate::simd::x86_64 as avx;
    use core::sync::atomic::{AtomicBool, Ordering};

    /// Set by the test hook: the scalar kernel runs although AVX2 exists.
    pub(super) static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

    pub(super) fn in_use() -> bool {
        !FORCE_SCALAR.load(Ordering::Relaxed) && avx::available()
    }

    /// Results of the vector part of a chunk: lanes `0..done` are in `r`.
    pub(super) struct Done {
        pub(super) r: [f64; LANES],
        pub(super) done: usize,
    }

    fn widen<T: Float>(x: &[T]) -> [f64; LANES] {
        let mut a = [0.0; LANES];
        for (d, s) in a.iter_mut().zip(x) {
            *d = s.to_f64();
        }
        a
    }

    pub(super) fn rayleigh<T: Float>(a0: &[T], a1: &[T], w: &[T]) -> Done {
        let mut r = [0.0; LANES];
        if !in_use() {
            return Done { r, done: 0 };
        }
        let (x, y, z) = (widen(a0), widen(a1), widen(w));
        let done = if size_of::<T>() == 8 {
            avx::rayleigh_f64(&x, &y, &z, &mut r)
        } else {
            avx::rayleigh_f32(&x, &y, &z, &mut r)
        };
        Done {
            r,
            done: done.min(a0.len()),
        }
    }

    pub(super) fn cqc<T: Float>(b: &[T], z: &[T]) -> Done {
        let mut r = [0.0; LANES];
        if !in_use() {
            return Done { r, done: 0 };
        }
        let (x, y) = (widen(b), widen(z));
        let done = if size_of::<T>() == 8 {
            avx::cqc_f64(&x, &y, &mut r)
        } else {
            avx::cqc_f32(&x, &y, &mut r)
        };
        Done {
            r,
            done: done.min(b.len()),
        }
    }
}

#[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
mod fast {
    use super::LANES;
    use crate::float::Float;

    pub(super) fn in_use() -> bool {
        false
    }

    pub(super) struct Done {
        pub(super) r: [f64; LANES],
        pub(super) done: usize,
    }

    pub(super) fn rayleigh<T: Float>(_: &[T], _: &[T], _: &[T]) -> Done {
        Done {
            r: [0.0; LANES],
            done: 0,
        }
    }

    pub(super) fn cqc<T: Float>(_: &[T], _: &[T]) -> Done {
        Done {
            r: [0.0; LANES],
            done: 0,
        }
    }
}

/// The name of the kernel in use.
pub(crate) fn name() -> &'static str {
    if fast::in_use() { "avx2" } else { "scalar" }
}

/// Sets or clears the forced scalar kernel (test hook).
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub(crate) fn force_scalar(on: bool) {
    fast::FORCE_SCALAR.store(on, core::sync::atomic::Ordering::Relaxed);
}

/// A lane of the vector part is used when its inputs pass the checks of the scalar function.
fn valid<T: Float>(x: T) -> bool {
    x.is_finite()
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
    let fast = fast::rayleigh(a0, a1, omega);
    for (i, (((s, &x), &y), &w)) in out.iter_mut().zip(a0).zip(a1).zip(omega).enumerate() {
        match fast.r.get(i) {
            Some(&v) if i < fast.done && valid(x) && valid(y) && valid(w) && w > T::ZERO => {
                *s = T::from_f64(v);
            }
            _ => store(s, rayleigh_ratio(x, y, w), base + i, first),
        }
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
    let fast = fast::cqc(beta, zeta);
    for (i, ((s, &b), &z)) in out.iter_mut().zip(beta).zip(zeta).enumerate() {
        match fast.r.get(i) {
            Some(&v)
                if i < fast.done
                    && valid(b)
                    && valid(z)
                    && b > T::ZERO
                    && z > T::ZERO
                    && valid(T::from_f64(v)) =>
            {
                *s = T::from_f64(v);
            }
            _ => store(s, cqc_correlation(b, z), base + i, first),
        }
    }
}
