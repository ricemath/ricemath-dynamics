//! Tests of the system type `Sdof` (seed): the replay of every fixture row of its
//! constructors with route O.

mod common;

use common::Case;
use ricemath_dynamics::{Error, Float, Sdof};

/// One `sdof mks` row: `args` = `m,k,c`; result `[omega, zeta, period, damped_omega]`.
fn mks<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::from_mass_stiffness(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![s.omega, s.zeta, s.period(), s.damped_omega()])
}

/// One `sdof period` row: `args` = `period,zeta`; result `[omega]`.
fn period<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::from_period(c.arg(0), c.arg(1))?;
    Ok(vec![s.omega])
}

#[test]
fn sdof_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("sdof", "mks", mks);
    let b = common::replay::<f32, _>("sdof", "mks", mks);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (36, 4, 36, 4));
    let a = common::replay::<f64, _>("sdof", "period", period);
    let b = common::replay::<f32, _>("sdof", "period", period);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (6, 2, 6, 2));
}

#[test]
fn round_trip_of_the_constructors() {
    let s = Sdof::from_period(0.5_f64, 0.05).unwrap();
    assert!((s.period() - 0.5).abs() < 1e-16);
    let n = Sdof::new(s.omega, s.zeta).unwrap();
    assert_eq!(n, s);
}
