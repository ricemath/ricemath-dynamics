//! Replay and independent property tests for the damping estimators.

mod common;

use common::Case;
use ricemath_dynamics::damping::{
    rayleigh_coefficients, rayleigh_ratio, zeta_from_decay, zeta_from_half_power,
};
use ricemath_dynamics::{Error, Float, Sdof, free_response};

fn coefficients<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(rayleigh_coefficients(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?.to_vec())
}

fn ratio<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![rayleigh_ratio(c.arg(0), c.arg(1), c.arg(2))?])
}

fn decay<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![zeta_from_decay(
        c.arg(0),
        c.arg(1),
        u32::try_from(c.count(2)).unwrap_or(0),
    )?])
}

fn half_power<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![zeta_from_half_power(c.arg(0), c.arg(1))?])
}

#[test]
fn replay_rows_f64_and_f32() {
    for report in [
        common::replay::<f64, _>("rayleigh_coefficients", "-", coefficients),
        common::replay::<f32, _>("rayleigh_coefficients", "-", coefficients),
    ] {
        assert_eq!((report.rows, report.error_rows, report.x_rows), (14, 4, 10));
    }
    for report in [
        common::replay::<f64, _>("rayleigh_ratio", "-", ratio),
        common::replay::<f32, _>("rayleigh_ratio", "-", ratio),
    ] {
        assert_eq!((report.rows, report.error_rows, report.x_rows), (4, 1, 3));
    }
    for report in [
        common::replay::<f64, _>("zeta_from_decay", "-", decay),
        common::replay::<f32, _>("zeta_from_decay", "-", decay),
    ] {
        assert_eq!((report.rows, report.error_rows, report.x_rows), (8, 3, 5));
    }
    for report in [
        common::replay::<f64, _>("zeta_from_half_power", "-", half_power),
        common::replay::<f32, _>("zeta_from_half_power", "-", half_power),
    ] {
        assert_eq!((report.rows, report.error_rows, report.x_rows), (7, 3, 4));
    }
}

#[test]
fn rayleigh_matches_both_modes() {
    let wi = 2.0 * core::f64::consts::PI;
    let wj = 6.0 * core::f64::consts::PI;
    for (i, j, zi, zj) in [(wi, wj, 0.05, 0.03), (wj, wi, 0.03, 0.05)] {
        let [a0, a1] = rayleigh_coefficients(i, j, zi, zj).unwrap();
        assert!((rayleigh_ratio(a0, a1, i).unwrap() - zi).abs() < 1e-15);
        assert!((rayleigh_ratio(a0, a1, j).unwrap() - zj).abs() < 1e-15);
    }
    let [a0, a1] = rayleigh_coefficients(wi, wj, 0.0, 0.0).unwrap();
    assert!(a0.abs() < f64::EPSILON && a1.abs() < f64::EPSILON);
}

#[test]
fn decay_recovers_free_response_damping() {
    let sys = Sdof::new(3.0_f64, 0.05).unwrap();
    let period = 2.0 * core::f64::consts::PI / (sys.omega * (1.0 - sys.zeta.powi(2)).sqrt());
    let [first, _, _] = free_response(&sys, 1.0, 0.0, 0.0).unwrap();
    for cycles in [1, 3] {
        let [last, _, _] = free_response(&sys, 1.0, 0.0, period * f64::from(cycles)).unwrap();
        assert!((zeta_from_decay(first, last, cycles).unwrap() - sys.zeta).abs() < 1e-13);
    }
    assert!(zeta_from_decay(1.0_f64, 1.0, 1).unwrap().abs() < f64::EPSILON);
}

#[test]
fn half_power_recovers_exact_damping() {
    let zeta = 0.1_f64;
    let center = 1.0 - 2.0 * zeta * zeta;
    let width = 2.0 * zeta * (1.0 - zeta * zeta).sqrt();
    let f1 = (center - width).sqrt();
    let f2 = (center + width).sqrt();
    for scale in [1.0, 17.0] {
        assert!((zeta_from_half_power(f1 * scale, f2 * scale).unwrap() - zeta).abs() < 1e-14);
    }
}

fn invalid<T, U>(result: &Result<U, Error<T>>, want: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if *name == want));
}

#[test]
fn input_errors_and_argument_order() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1.0] {
        invalid(&rayleigh_coefficients(bad, 2.0, 0.1, 0.1), "omega_i");
        invalid(&rayleigh_coefficients(1.0, bad, 0.1, 0.1), "omega_j");
        invalid(&rayleigh_ratio(0.1, 0.1, bad), "omega");
        invalid(&zeta_from_decay(bad, 0.5, 1), "u_first");
        invalid(&zeta_from_decay(1.0, bad, 1), "u_last");
        invalid(&zeta_from_half_power(bad, 2.0), "f1");
        invalid(&zeta_from_half_power(1.0, bad), "f2");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        invalid(&rayleigh_coefficients(1.0, 2.0, bad, 0.1), "zeta_i");
        invalid(&rayleigh_coefficients(1.0, 2.0, 0.1, bad), "zeta_j");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        invalid(&rayleigh_ratio(bad, 0.1, 1.0), "a0");
        invalid(&rayleigh_ratio(0.1, bad, 1.0), "a1");
    }
    invalid(&rayleigh_coefficients(1.0, 1.0, f64::NAN, 0.1), "omega_j");
    invalid(&rayleigh_coefficients(1.0, 2.0, -1.0, -1.0), "zeta_i");
    invalid(&rayleigh_ratio(f64::NAN, f64::NAN, 0.0), "a0");
    invalid(&zeta_from_decay(1.0, 2.0, 0), "u_last");
    invalid(&zeta_from_decay(1.0, 0.5, 0), "cycles");
    invalid(&zeta_from_half_power(1.0, 1.0), "f2");
    invalid(&zeta_from_half_power(2.0, 1.0), "f2");
    assert!(rayleigh_ratio(-0.1, -0.1, 1.0).is_ok());
}
