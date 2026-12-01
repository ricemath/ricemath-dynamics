//! Replay and property tests for relative velocity and total acceleration spectra.

mod common;

use common::Case;
use ricemath_dynamics::spectrum::{response_spectrum, response_spectrum_total};
use ricemath_dynamics::{Error, Float};

fn total<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let ag = c.record::<T>(c.count(2));
    let periods = [c.arg::<T>(3)];
    let mut work = vec![[T::ZERO; 3]; ag.len()];
    let mut out = [[T::ZERO; 2]; 1];
    response_spectrum_total(&ag, c.arg(0), c.arg(1), &periods, &mut work, &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

#[test]
fn total_spectrum_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("response_spectrum_total", "-", total);
    let b = common::replay::<f32, _>("response_spectrum_total", "-", total);
    assert_eq!((a.rows, a.error_rows), (0, 0));
    assert_eq!((b.rows, b.error_rows), (0, 0));
}

#[test]
fn undamped_total_acceleration_matches_pseudo_acceleration() {
    let ag = [0.0_f64, 0.5, -0.25, 0.75, 0.0];
    let periods = [0.5];
    let mut out = [[0.0; 3]; 1];
    response_spectrum(&ag, 0.01, 0.0, &periods, &mut out).unwrap();
    let mut work = [[0.0; 3]; 5];
    let mut total = [[0.0; 2]; 1];
    response_spectrum_total(&ag, 0.01, 0.0, &periods, &mut work, &mut total).unwrap();
    assert!((total[0][1] - out[0][2]).abs() < 1e-12);
}
