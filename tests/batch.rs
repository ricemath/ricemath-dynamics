//! Bit-identity and length-error tests of the batch functions.

mod common;

use common::Case;
use ricemath_dynamics::batch::{
    BatchError, batch_kernel, cqc_correlation_batch, rayleigh_ratio_batch,
};
use ricemath_dynamics::{Error, Float, cqc_correlation, rayleigh_ratio};

fn lane_error<T>(e: BatchError<T>) -> Error<T> {
    match e {
        BatchError::Lane { index: 0, error } => error,
        _ => panic!("not a lane error of lane 0"),
    }
}

fn ratio<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let (a0, a1, w) = (c.arg::<T>(0), c.arg::<T>(1), c.arg::<T>(2));
    let mut out = [T::ZERO];
    let b = rayleigh_ratio_batch(&[a0], &[a1], &[w], &mut out).map_err(lane_error);
    let s = rayleigh_ratio(a0, a1, w);
    match (&b, s) {
        (Ok(()), Ok(v)) => assert_eq!(out[0].to_f64().to_bits(), v.to_f64().to_bits()),
        (Err(e), Err(f)) => assert_eq!(*e, f),
        _ => panic!("batch and scalar differ"),
    }
    b.map(|()| out.to_vec())
}

fn corr<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let (b, z) = (c.arg::<T>(0), c.arg::<T>(1));
    let mut out = [T::ZERO];
    let r = cqc_correlation_batch(&[b], &[z], &mut out).map_err(lane_error);
    match (&r, cqc_correlation(b, z)) {
        (Ok(()), Ok(v)) => assert_eq!(out[0].to_f64().to_bits(), v.to_f64().to_bits()),
        (Err(e), Err(f)) => assert_eq!(*e, f),
        _ => panic!("batch and scalar differ"),
    }
    r.map(|()| out.to_vec())
}

#[test]
fn fixture_rows_match_scalar() {
    assert!(common::replay::<f64, _>("rayleigh_ratio", "-", ratio).rows > 0);
    assert!(common::replay::<f32, _>("rayleigh_ratio", "-", ratio).rows > 0);
    assert!(common::replay::<f64, _>("cqc_correlation", "-", corr).rows > 0);
    assert!(common::replay::<f32, _>("cqc_correlation", "-", corr).rows > 0);
}

/// Inputs from a counter; lane `bad` gets `special` in the first input.
fn lanes<T: Float>(n: usize, bad: usize, special: T) -> (Vec<T>, Vec<T>, Vec<T>) {
    let f =
        |i: usize, s: f64| T::from_f64(s + f64::from(u32::try_from(i % 17).unwrap_or(0)) * 0.125);
    let mut a0: Vec<T> = (0..n).map(|i| f(i, 0.1)).collect();
    let a1: Vec<T> = (0..n).map(|i| f(i, 0.01)).collect();
    let w: Vec<T> = (0..n).map(|i| f(i, 0.5)).collect();
    if let Some(x) = a0.get_mut(bad) {
        *x = special;
    }
    (a0, a1, w)
}

fn check_counts<T: Float>() {
    for n in [0_usize, 1, 63, 64, 65, 200] {
        for special in [T::NAN, T::INFINITY, T::from_f64(1.0)] {
            let bad = n / 2;
            let (a0, a1, w) = lanes::<T>(n, bad, special);
            let mut out = vec![T::ONE; n];
            let r = rayleigh_ratio_batch(&a0, &a1, &w, &mut out);
            let mut first = None;
            for i in 0..n {
                match rayleigh_ratio(a0[i], a1[i], w[i]) {
                    Ok(v) => assert_eq!(out[i].to_f64().to_bits(), v.to_f64().to_bits()),
                    Err(e) => {
                        assert!(out[i].is_nan());
                        first = first.or(Some((i, e)));
                    }
                }
            }
            match (r, first) {
                (Ok(()), None) => {}
                (Err(BatchError::Lane { index, error }), Some((i, e))) => {
                    assert_eq!((index, error), (i, e));
                }
                _ => panic!("result differs"),
            }
            // The same lanes through the CQC function: beta from a0, zeta from a1.
            let mut o2 = vec![T::ONE; n];
            let r2 = cqc_correlation_batch(&a0, &a1, &mut o2);
            for i in 0..n {
                match cqc_correlation(a0[i], a1[i]) {
                    Ok(v) => assert_eq!(o2[i].to_f64().to_bits(), v.to_f64().to_bits()),
                    Err(_) => assert!(o2[i].is_nan()),
                }
            }
            assert_eq!(r2.is_err(), o2.iter().any(|v| v.is_nan()));
        }
    }
}

#[test]
fn lane_counts_and_bad_lane_f64() {
    check_counts::<f64>();
}

#[test]
fn lane_counts_and_bad_lane_f32() {
    check_counts::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let (a, b, c) = ([1.0_f64; 3], [1.0; 3], [1.0; 3]);
    for (short, name) in [(0, "a1"), (1, "omega"), (2, "out")] {
        let mut out = [7.0_f64; 3];
        let mut v: [&[f64]; 3] = [&a, &b, &c];
        let mut o: &mut [f64] = &mut out;
        let s = [1.0_f64; 2];
        let r = match short {
            0 => {
                v[1] = &s;
                rayleigh_ratio_batch(v[0], v[1], v[2], o)
            }
            1 => {
                v[2] = &s;
                rayleigh_ratio_batch(v[0], v[1], v[2], o)
            }
            _ => {
                o = &mut o[..2];
                rayleigh_ratio_batch(v[0], v[1], v[2], o)
            }
        };
        assert!(
            matches!(r, Err(BatchError::Length { name: n, expected: 3, actual: 2 }) if n == name)
        );
        assert!(out.iter().all(|&x| x.to_bits() == 7.0_f64.to_bits()));
    }
    let mut out = [7.0_f32; 3];
    assert!(matches!(
        cqc_correlation_batch(&[1.0_f32; 3], &[1.0; 2], &mut out),
        Err(BatchError::Length { name: "zeta", .. })
    ));
    assert!(matches!(
        cqc_correlation_batch(&[1.0_f32; 3], &[1.0; 3], &mut out[..1]),
        Err(BatchError::Length { name: "out", .. })
    ));
    assert!(out.iter().all(|&x| x.to_bits() == 7.0_f32.to_bits()));
}

#[test]
fn kernel_name() {
    let want = if cfg!(feature = "simd") && has_simd() {
        simd_name()
    } else {
        "scalar"
    };
    let _g = KERNEL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert_eq!(batch_kernel(), want);
}

static KERNEL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn simd_name() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
    }
}

fn has_simd() -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        true
    }
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        false
    }
}

/// Both kernels give the same bits for the same lanes, in every lane count and for bad lanes.
#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod both {
    use super::*;
    use core::sync::atomic::Ordering;
    use ricemath_dynamics::batch::FORCE_SCALAR_KERNEL;

    fn force_scalar_kernel(on: bool) {
        FORCE_SCALAR_KERNEL.store(on, Ordering::Relaxed);
    }

    fn run<T: Float>() -> Vec<u64> {
        let mut bits = Vec::new();
        for n in [0_usize, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
            for special in [
                T::NAN,
                T::INFINITY,
                T::from_f64(1.0),
                T::from_f64(-1.0),
                T::ZERO,
            ] {
                let (a0, a1, w) = lanes::<T>(n, n / 2, special);
                let mut o = vec![T::ONE; n];
                let _ = rayleigh_ratio_batch(&a0, &a1, &w, &mut o);
                bits.extend(o.iter().map(|v| v.to_f64().to_bits()));
                let _ = cqc_correlation_batch(&a0, &a1, &mut o);
                bits.extend(o.iter().map(|v| v.to_f64().to_bits()));
                let big = vec![T::from_f64(1e300); n];
                let _ = cqc_correlation_batch(&big, &a1, &mut o);
                bits.extend(o.iter().map(|v| v.to_f64().to_bits()));
            }
        }
        bits
    }

    #[test]
    fn edge_values_match_scalar() {
        // Given extreme lanes, when either SIMD kernel runs, then each lane has scalar bits.
        let _g = KERNEL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        check_edges::<f64>();
        check_edges::<f32>();
    }

    fn check_edges<T: Float>() {
        let values = [
            0.0,
            -0.0,
            1e-320,
            1e-40,
            1e-20,
            0.999_999_999_999_999_9,
            1.0,
            1.000_000_000_000_000_2,
            1e20,
            1e38,
            1e300,
        ]
        .map(T::from_f64);
        for &x in &values {
            for &y in &values {
                let (a, b, w) = ([x; 9], [y; 9], [T::ONE; 9]);
                let mut out = [T::ZERO; 9];
                let ratio = rayleigh_ratio_batch(&a, &b, &w, &mut out);
                check_edge_result(&out, &ratio, rayleigh_ratio(x, y, T::ONE));
                let cqc = cqc_correlation_batch(&a, &b, &mut out);
                check_edge_result(&out, &cqc, cqc_correlation(x, y));
            }
        }
    }

    fn check_edge_result<T: Float>(
        out: &[T],
        batch: &Result<(), BatchError<T>>,
        scalar: Result<T, Error<T>>,
    ) {
        match scalar {
            Ok(value) => {
                assert!(batch.is_ok());
                for lane in out {
                    assert_eq!(lane.to_f64().to_bits(), value.to_f64().to_bits());
                }
            }
            Err(error) => {
                assert_eq!(*batch, Err(BatchError::Lane { index: 0, error }));
                assert!(out.iter().all(|v| v.is_nan()));
            }
        }
    }

    #[test]
    fn simd_has_the_bits_of_scalar() {
        if !has_simd() {
            return;
        }
        let _g = KERNEL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        force_scalar_kernel(true);
        assert_eq!(batch_kernel(), "scalar");
        let (s64, s32) = (run::<f64>(), run::<f32>());
        force_scalar_kernel(false);
        assert_eq!(batch_kernel(), simd_name());
        assert_eq!(s64, run::<f64>());
        assert_eq!(s32, run::<f32>());
    }

    #[test]
    fn forced_scalar_passes_the_cases() {
        let _g = KERNEL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        force_scalar_kernel(true);
        check_counts::<f64>();
        check_counts::<f32>();
        fixture_rows_match_scalar();
        force_scalar_kernel(false);
    }
}
