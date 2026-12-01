//! Replay and route P tests for the central difference time-step method.

mod common;

use common::Case;
use ricemath_dynamics::central::central_difference;
use ricemath_dynamics::{Error, Float, Sdof};

/// One `central_difference` row: `args` = `omega,zeta,dt,u0,v0,n`; result is `out` flattened.
fn central_difference_case<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let n = c.count(5);
    let p = c.record::<T>(n);
    let rows = if c.short() { n - 1 } else { n };
    let mut out = vec![[T::ZERO; 3]; rows];
    central_difference(&s, c.arg(2), &p, [c.arg(3), c.arg(4)], &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

#[test]
fn central_difference_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("central_difference", "-", central_difference_case);
    let b = common::replay::<f32, _>("central_difference", "-", central_difference_case);
    assert_eq!((a.rows, a.error_rows), (129, 3));
    assert_eq!((b.rows, b.error_rows), (129, 3));
}

#[test]
fn constant_load_reaches_static_deflection() {
    // p = omega^2 holds the static displacement at 1; damping removes the transient.
    let omega = core::f64::consts::TAU;
    let sys = Sdof::new(omega, 0.05).unwrap();
    let dt = 0.01;
    let steps = 6000_usize;
    let n = steps + 1;
    let p = vec![omega * omega; n];
    let mut out = vec![[0.0_f64; 3]; n];
    central_difference(&sys, dt, &p, [0.0, 0.0], &mut out).unwrap();
    let u = out[steps][0];
    assert!(
        (u - 1.0).abs() < 1e-6,
        "u after {steps} steps is {u}, omega * dt = {}",
        omega * dt
    );
}

fn stability_limit<T: Float>() {
    let omega = T::TWO;
    let sys = Sdof::new(omega, T::from_f64(0.05)).unwrap();
    let mut row = [[T::ZERO; 3]];
    // omega * dt = 2 is not stable; the limit is 2 / omega.
    let at_limit = central_difference(&sys, T::ONE, &[T::ZERO], [T::ZERO, T::ZERO], &mut row);
    let Err(Error::Unstable { limit }) = at_limit else {
        panic!("omega * dt = 2 must be Unstable, got {at_limit:?}");
    };
    assert_eq!(
        limit.to_f64().to_bits(),
        (T::TWO / omega).to_f64().to_bits()
    );
    // A step past the limit still reports 2 / omega, not the rejected dt.
    let past = central_difference(&sys, T::TWO, &[T::ZERO], [T::ZERO, T::ZERO], &mut row);
    let Err(Error::Unstable { limit: past_limit }) = past else {
        panic!("omega * dt = 4 must be Unstable, got {past:?}");
    };
    assert_eq!(
        past_limit.to_f64().to_bits(),
        (T::TWO / omega).to_f64().to_bits()
    );
    // omega * dt = 1.99 runs.
    let dt = T::from_f64(1.99) / omega;
    let mut below = [[T::ZERO; 3], [T::ZERO; 3], [T::from_f64(9.0); 3]];
    central_difference(&sys, dt, &[T::ZERO, T::ONE], [T::ONE, T::ZERO], &mut below)
        .expect("omega * dt = 1.99");
    assert!(below[0][0].is_finite() && below[1][0].is_finite());
    assert_eq!(
        below[2][0].to_f64().to_bits(),
        T::from_f64(9.0).to_f64().to_bits()
    );
}

#[test]
fn stability_limit_is_two_over_omega() {
    stability_limit::<f64>();
    stability_limit::<f32>();
}

fn input_errors<T: Float>() {
    let sys = Sdof::new(T::TWO, T::from_f64(0.05)).unwrap();
    let p = [T::ZERO, T::ONE];
    let mut out = [[T::ZERO; 3], [T::ZERO; 3]];
    for dt in [T::ZERO, -T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        let err = central_difference(&sys, dt, &[], [T::NAN, T::NAN], &mut [][..]).unwrap_err();
        assert!(
            matches!(err, Error::InvalidInput { name: "dt", .. }),
            "{err:?}"
        );
    }
    let empty = central_difference(&sys, T::ONE, &[], [T::NAN, T::ZERO], &mut out).unwrap_err();
    assert!(matches!(empty, Error::InvalidInput { name: "p", .. }));
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        let err =
            central_difference(&sys, T::ONE, &[T::ZERO, bad], [bad, bad], &mut [][..]).unwrap_err();
        assert!(
            matches!(err, Error::InvalidInput { name: "p", .. }),
            "{err:?}"
        );
    }
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        let err = central_difference(&sys, T::ONE, &p, [bad, bad], &mut [][..]).unwrap_err();
        assert!(
            matches!(err, Error::InvalidInput { name: "u0", .. }),
            "{err:?}"
        );
    }
    let velocity = central_difference(&sys, T::ONE, &p, [T::ZERO, T::NAN], &mut out).unwrap_err();
    assert!(matches!(velocity, Error::InvalidInput { name: "v0", .. }));
    let short =
        central_difference(&sys, T::ONE, &p, [T::ZERO, T::ZERO], &mut [[T::ZERO; 3]]).unwrap_err();
    assert!(matches!(short, Error::InvalidInput { name: "out", .. }));
    // The stability check comes after the slice length.
    let stiff = Sdof::new(T::from_f64(1000.0), T::ZERO).unwrap();
    let early = central_difference(&stiff, T::ONE, &p, [T::ZERO, T::ZERO], &mut [[T::ZERO; 3]])
        .unwrap_err();
    assert!(matches!(early, Error::InvalidInput { name: "out", .. }));
}

#[test]
fn inputs_are_checked_in_argument_order() {
    input_errors::<f64>();
    input_errors::<f32>();
}
