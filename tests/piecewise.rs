//! Replay and property tests for the piecewise exact method and its peak from rest.

mod common;

use common::Case;
use ricemath_dynamics::piecewise::{piecewise_exact, piecewise_peak};
use ricemath_dynamics::{Error, Float, Sdof, free_response};

/// One `piecewise_exact` row: `args` = `omega,zeta,dt,u0,v0,n`, result flattened `[u, v, a]`.
fn exact<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let n = c.count(5);
    let p = c.record::<T>(n);
    let rows = if c.short() { n - 1 } else { n };
    let mut out = vec![[T::ZERO; 3]; rows];
    piecewise_exact(&s, c.arg(2), &p, [c.arg(3), c.arg(4)], &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

/// One `piecewise_peak` row: `args` = `omega,zeta,dt,n`, result `[peak]`.
fn peak<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(vec![piecewise_peak(
        &s,
        c.arg(2),
        &c.record::<T>(c.count(3)),
    )?])
}

#[test]
fn piecewise_exact_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("piecewise_exact", "-", exact);
    let b = common::replay::<f32, _>("piecewise_exact", "-", exact);
    assert_eq!((a.rows, a.error_rows), (165, 3));
    assert_eq!((b.rows, b.error_rows), (165, 3));
}

#[test]
fn piecewise_peak_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("piecewise_peak", "-", peak);
    let b = common::replay::<f32, _>("piecewise_peak", "-", peak);
    assert_eq!((a.rows, a.error_rows), (6, 1));
    assert_eq!((b.rows, b.error_rows), (6, 1));
}

/// A constant load `p = omega^2` from rest is the step response at every sample.
#[test]
fn constant_load_matches_step_response() {
    let omega = 4.0_f64;
    let s = Sdof::new(omega, 0.05).unwrap();
    let dt = 0.01;
    let n = 80;
    let p = vec![omega * omega; n];
    let mut out = vec![[0.0; 3]; n];
    piecewise_exact(&s, dt, &p, [0.0, 0.0], &mut out).unwrap();
    let mut t = 0.0;
    for row in &out {
        let [uf, _, _] = free_response(&s, -1.0, 0.0, t).unwrap();
        assert!(
            (row[0] - (1.0 + uf)).abs() < 1e-13,
            "t={t}: got {}, step {}",
            row[0],
            1.0 + uf
        );
        t += dt;
    }
}

/// The peak displacement of `p` equals that of `-p`, bit for bit.
#[test]
fn peak_of_negated_load_matches_bit_for_bit() {
    let loads: [&[f64]; 2] = [
        &[0.0, 0.4, 1.2, -0.3, 0.8, 0.1, -1.5, 0.2],
        &[1.0, -2.0, 0.5, 0.5, -0.25, 3.0],
    ];
    for zeta in [0.0_f64, 0.05, 1.5] {
        let s = Sdof::new(6.0, zeta).unwrap();
        for p in loads {
            let neg: Vec<f64> = p.iter().map(|v| -v).collect();
            let a = piecewise_peak(&s, 0.02, p).unwrap();
            let b = piecewise_peak(&s, 0.02, &neg).unwrap();
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }
    let s = Sdof::new(6.0_f32, 0.05).unwrap();
    let p = [0.0_f32, 0.4, -1.5, 0.2];
    let neg: Vec<f32> = p.iter().map(|v| -v).collect();
    assert_eq!(
        piecewise_peak(&s, 0.02, &p).unwrap().to_bits(),
        piecewise_peak(&s, 0.02, &neg).unwrap().to_bits()
    );
}

/// An overdamped constant load rises toward 1 and does not overshoot.
#[test]
fn overdamped_constant_load_rises_without_overshoot() {
    let omega = 10.0_f64;
    let s = Sdof::new(omega, 1.5).unwrap();
    let dt = 0.01;
    let n = 400;
    let p = vec![omega * omega; n];
    let mut out = vec![[0.0; 3]; n];
    piecewise_exact(&s, dt, &p, [0.0, 0.0], &mut out).unwrap();
    let mut prev = 0.0;
    for row in &out {
        let u = row[0];
        assert!(u + 1e-12 >= prev, "decreased: {prev} -> {u}");
        assert!(u <= 1.0 + 1e-12, "overshoot {u}");
        prev = u;
    }
    assert!(prev > 0.99, "did not rise to 1: {prev}");
}

fn input_errors<T: Float>() {
    let s = Sdof::new(T::TWO, T::from_f64(0.05)).unwrap();
    let p = [T::ONE, T::TWO, T::from_f64(3.0)];
    let mut out = [[T::ZERO; 3]; 3];
    let mut short = [[T::ZERO; 3]; 2];
    let empty: &[T] = &[];
    for dt in [T::ZERO, -T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert!(matches!(
            piecewise_exact(&s, dt, &p, [T::ZERO, T::ZERO], &mut out),
            Err(Error::InvalidInput { name: "dt", .. })
        ));
        assert!(matches!(
            piecewise_peak(&s, dt, &p),
            Err(Error::InvalidInput { name: "dt", .. })
        ));
    }
    assert!(matches!(
        piecewise_exact(&s, T::ONE, empty, [T::ZERO, T::ZERO], &mut short),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        piecewise_peak(&s, T::ONE, empty),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    let bad = [T::ONE, T::NAN, T::ONE];
    assert!(matches!(
        piecewise_exact(&s, T::ONE, &bad, [T::ZERO, T::ZERO], &mut out),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        piecewise_peak(&s, T::ONE, &bad),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    let infinite = [T::ONE, T::INFINITY];
    assert!(matches!(
        piecewise_exact(&s, T::ONE, &infinite, [T::NAN, T::ZERO], &mut short),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        piecewise_exact(&s, T::ONE, &p, [T::ZERO, T::ZERO], &mut short),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        piecewise_exact(&s, T::ZERO, empty, [T::NAN, T::ZERO], &mut []),
        Err(Error::InvalidInput { name: "dt", .. })
    ));
    assert!(matches!(
        piecewise_exact(&s, T::ONE, &p, [T::NAN, T::ZERO], &mut short),
        Err(Error::InvalidInput { name: "u0", .. })
    ));
    assert!(matches!(
        piecewise_exact(&s, T::ONE, &p, [T::ZERO, T::INFINITY], &mut short),
        Err(Error::InvalidInput { name: "v0", .. })
    ));
}

#[test]
fn input_errors_name_dt_p_and_out() {
    input_errors::<f64>();
    input_errors::<f32>();
}

/// One sample writes the initial state and leaves any extra row untouched.
#[test]
fn one_sample_keeps_the_initial_state() {
    let s = Sdof::new(3.0_f64, 0.2).unwrap();
    let mut out = [[0.0; 3]; 2];
    out[1] = [9.0, 9.0, 9.0];
    piecewise_exact(&s, 0.05, &[1.25], [0.4, -0.1], &mut out).unwrap();
    assert!((out[0][0] - 0.4).abs() < 1e-15);
    assert!((out[0][1] + 0.1).abs() < 1e-15);
    let a = 1.25 - 2.0 * 0.6 * -0.1 - 9.0 * 0.4;
    assert!((out[0][2] - a).abs() < 1e-12);
    assert_eq!(out[1], [9.0, 9.0, 9.0]);
    assert_eq!(
        piecewise_peak(&s, 0.05, &[1.25]).unwrap().to_bits(),
        0.0_f64.to_bits()
    );
}
