//! NEON kernels of the batch functions: 2 lanes of `f64` or 4 lanes of `f32`.
//!
//! A lane runs the operations of the scalar code in the same order. Separate multiply and add
//! intrinsics are used, never a fused multiply-add, and no sum is reordered, so a lane has the
//! bits of the scalar function. Inputs are `f64` arrays; `f32` values are exact in `f64`. A
//! kernel works on whole groups of lanes and returns the number of lanes done; the scalar
//! kernel does the rest. It does no input check. NEON is always present on ARM64.
#![expect(
    unsafe_code,
    reason = "NEON loads and stores need unsafe; this is the only module with unsafe code"
)]

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vcombine_f32, vcvt_f32_f64, vcvt_f64_f32,
    vdivq_f32, vdivq_f64, vdupq_n_f32, vdupq_n_f64, vget_high_f32, vget_low_f32, vld1q_f64,
    vmulq_f32, vmulq_f64, vsqrtq_f32, vsqrtq_f64, vst1q_f64, vsubq_f32, vsubq_f64,
};

/// True: NEON is part of the ARM64 base.
pub(crate) fn available() -> bool {
    true
}

#[target_feature(enable = "neon")]
fn ld(x: &[f64]) -> float64x2_t {
    match <&[f64; 2]>::try_from(x) {
        // SAFETY: the array has 2 `f64`, and `vld1q_f64` needs no alignment.
        Ok(a) => unsafe { vld1q_f64(a.as_ptr()) },
        Err(_) => vdupq_n_f64(0.0),
    }
}

#[target_feature(enable = "neon")]
fn st(x: &mut [f64], v: float64x2_t) {
    if let Ok(a) = <&mut [f64; 2]>::try_from(x) {
        // SAFETY: the array has 2 `f64`, and `vst1q_f64` needs no alignment.
        unsafe { vst1q_f64(a.as_mut_ptr(), v) }
    }
}

#[target_feature(enable = "neon")]
fn ld4(x: &[f64]) -> float32x4_t {
    let (lo, hi) = x.split_at(x.len().min(2));
    vcombine_f32(vcvt_f32_f64(ld(lo)), vcvt_f32_f64(ld(hi)))
}

#[target_feature(enable = "neon")]
fn st4(x: &mut [f64], v: float32x4_t) {
    let (lo, hi) = x.split_at_mut(x.len().min(2));
    st(lo, vcvt_f64_f32(vget_low_f32(v)));
    st(hi, vcvt_f64_f32(vget_high_f32(v)));
}

/// The scalar formulas with one vector type `$v` and scalar type `$c`.
macro_rules! formulas {
    ($ray:ident, $cqc:ident, $v:ty, $c:ty, $k:ident, $add:ident, $sub:ident, $mul:ident,
     $div:ident, $sqrt:ident) => {
        #[target_feature(enable = "neon")]
        fn $ray(a0: $v, a1: $v, w: $v) -> $v {
            let two = $k(<$c>::from(2_u8));
            $add($div(a0, $mul(two, w)), $div($mul(a1, w), two))
        }

        #[target_feature(enable = "neon")]
        fn $cqc(b: $v, z: $v) -> $v {
            let one = $k(<$c>::from(1_u8));
            let (four, eight) = ($k(<$c>::from(4_u8)), $k(<$c>::from(8_u8)));
            let (ob, d0) = ($add(one, b), $sub(one, b));
            let d = $mul(d0, ob);
            let num = $mul($mul($mul($mul(eight, z), z), ob), $mul(b, $sqrt(b)));
            let t = $mul($mul($mul(four, z), z), b);
            $div(num, $add($mul(d, d), $mul(t, $mul(ob, ob))))
        }
    };
}

formulas!(
    ray2,
    cqc2,
    float64x2_t,
    f64,
    vdupq_n_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vsqrtq_f64
);
formulas!(
    ray4,
    cqc4,
    float32x4_t,
    f32,
    vdupq_n_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vsqrtq_f32
);

/// Defines a kernel: whole groups of `$n` lanes; it returns the number of lanes done.
macro_rules! kernel {
    ($name:ident, $inner:ident, $n:literal, $load:ident, $store:ident, $f:ident, ($($x:ident),+)) => {
        /// Computes whole groups of lanes of the inputs into `out`; returns the lanes done.
        pub(crate) fn $name($($x: &[f64],)+ out: &mut [f64]) -> usize {
            // SAFETY: NEON is part of the ARM64 base, so it is always available.
            unsafe { $inner($($x,)+ out) }
        }

        #[target_feature(enable = "neon")]
        fn $inner($($x: &[f64],)+ out: &mut [f64]) -> usize {
            let mut done = 0;
            $(let mut $x = $x.chunks_exact($n);)+
            for o in out.chunks_exact_mut($n) {
                $(let Some($x) = $x.next() else { break };)+
                $store(o, $f($($load($x)),+));
                done += $n;
            }
            done
        }
    };
}

kernel!(
    rayleigh_f64,
    rayleigh_f64_neon,
    2,
    ld,
    st,
    ray2,
    (a0, a1, w)
);
kernel!(
    rayleigh_f32,
    rayleigh_f32_neon,
    4,
    ld4,
    st4,
    ray4,
    (a0, a1, w)
);
kernel!(cqc_f64, cqc_f64_neon, 2, ld, st, cqc2, (b, z));
kernel!(cqc_f32, cqc_f32_neon, 4, ld4, st4, cqc4, (b, z));
