//! AVX2 kernels of the batch functions: 4 lanes of `f64` or 8 lanes of `f32`.
//!
//! A lane runs the operations of the scalar code in the same order. No fused multiply-add is
//! used and no sum is reordered, so a lane has the bits of the scalar function. Inputs are
//! `f64` arrays; `f32` values are exact in `f64`. A kernel works on whole groups of lanes and
//! returns the number of lanes done; the scalar kernel does the rest. It does no input check.
#![expect(
    unsafe_code,
    reason = "AVX2 intrinsics need unsafe; this is the only module with unsafe code"
)]

use core::arch::x86_64::{
    __m128, __m256, __m256d, _mm_cvtpd_ps, _mm256_add_pd, _mm256_add_ps, _mm256_castps256_ps128,
    _mm256_cvtps_pd, _mm256_div_pd, _mm256_div_ps, _mm256_extractf128_ps, _mm256_loadu_pd,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_set_m128,
    _mm256_setzero_pd, _mm256_sqrt_pd, _mm256_sqrt_ps, _mm256_storeu_pd, _mm256_sub_pd,
    _mm256_sub_ps, _mm256_loadu_pd as ldp,
};

/// True when the processor has AVX2 (checked at run time; false without `std`).
pub(crate) fn available() -> bool {
    #[cfg(feature = "std")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(feature = "std"))]
    {
        false
    }
}

#[target_feature(enable = "avx2")]
fn ld(x: &[f64]) -> __m256d {
    match <&[f64; 4]>::try_from(x) {
        // SAFETY: the array has 4 `f64`, and `loadu` needs no alignment; AVX2 is enabled.
        Ok(a) => unsafe { _mm256_loadu_pd(a.as_ptr()) },
        Err(_) => _mm256_setzero_pd(),
    }
}

#[target_feature(enable = "avx2")]
fn st(x: &mut [f64], v: __m256d) {
    if let Ok(a) = <&mut [f64; 4]>::try_from(x) {
        // SAFETY: the array has 4 `f64`, and `storeu` needs no alignment; AVX2 is enabled.
        unsafe { _mm256_storeu_pd(a.as_mut_ptr(), v) }
    }
}

#[target_feature(enable = "avx2")]
fn ld8(x: &[f64]) -> __m256 {
    let (lo, hi) = x.split_at(x.len().min(4));
    let (l, h): (__m128, __m128) = (_mm256_cvtpd_ps(ld(lo)), _mm256_cvtpd_ps(ld(hi)));
    _mm256_set_m128(h, l)
}

#[target_feature(enable = "avx2")]
fn st8(x: &mut [f64], v: __m256) {
    let (lo, hi) = x.split_at_mut(x.len().min(4));
    st(lo, _mm256_cvtps_pd(_mm256_castps256_ps128(v)));
    st(hi, _mm256_cvtps_pd(_mm256_extractf128_ps::<1>(v)));
}

/// The scalar formulas with one vector type; `$k` makes a constant.
macro_rules! formulas {
    ($ray:ident, $cqc:ident, $v:ty, $k:ident, $add:ident, $sub:ident, $mul:ident, $div:ident,
     $sqrt:ident) => {
        #[target_feature(enable = "avx2")]
        fn $ray(a0: $v, a1: $v, w: $v) -> $v {
            let two = $k(2.0);
            $add($div(a0, $mul(two, w)), $div($mul(a1, w), two))
        }

        #[target_feature(enable = "avx2")]
        fn $cqc(b: $v, z: $v) -> $v {
            let (one, four, eight) = ($k(1.0), $k(4.0), $k(8.0));
            let (ob, d0) = ($add(one, b), $sub(one, b));
            let d = $mul(d0, ob);
            let num = $mul($mul($mul($mul(eight, z), z), ob), $mul(b, $sqrt(b)));
            let t = $mul($mul($mul(four, z), z), b);
            $div(num, $add($mul(d, d), $mul(t, $mul(ob, ob))))
        }
    };
}

formulas!(ray4, cqc4, __m256d, _mm256_set1_pd, _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd,
    _mm256_div_pd, _mm256_sqrt_pd);
formulas!(ray8, cqc8, __m256, _mm256_set1_ps_f64, _mm256_add_ps, _mm256_sub_ps, _mm256_mul_ps,
    _mm256_div_ps, _mm256_sqrt_ps);

#[target_feature(enable = "avx2")]
fn _mm256_set1_ps_f64(x: f64) -> __m256 {
    _mm256_set1_ps(x as f32)
}

/// Runs `f` over whole groups of `N` lanes; `f` loads, computes and stores one group.
fn run<const N: usize>(
    inputs: &[&[f64]],
    out: &mut [f64],
    f: impl Fn(&[&[f64]], &mut [f64]) + Copy,
) -> usize {
    let mut done = 0;
    for (k, o) in out.chunks_exact_mut(N).enumerate() {
        let start = k * N;
        let group: [&[f64]; 3] = core::array::from_fn(|i| {
            inputs.get(i).and_then(|s| s.get(start..start + N)).unwrap_or(&[])
        });
        f(&group, o);
        done += N;
    }
    done
}

macro_rules! kernel {
    ($name:ident, $n:literal, $inner:ident, $body:expr) => {
        /// A kernel: whole groups of lanes of `inputs`; returns the number of lanes done.
        pub(crate) fn $name(inputs: &[&[f64]], out: &mut [f64]) -> usize {
            if !available() {
                return 0;
            }
            // SAFETY: AVX2 is available (checked above).
            run::<$n>(inputs, out, |g, o| unsafe { $inner(g, o) })
        }

        #[target_feature(enable = "avx2")]
        fn $inner(g: &[&[f64]], o: &mut [f64]) {
            let mut it = g.iter().copied();
            let (a, b, c) = (it.next(), it.next(), it.next());
            let f: fn(&[f64], &[f64], &[f64], &mut [f64]) = $body;
            f(a.unwrap_or(&[]), b.unwrap_or(&[]), c.unwrap_or(&[]), o);
        }
    };
}
