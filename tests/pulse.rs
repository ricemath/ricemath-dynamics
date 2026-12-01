//! Replay and physical property tests for the step, rectangular pulse and ramp responses.

mod common;

use common::Case;
use ricemath_dynamics::pulse::{
    ramp_step_response, rectangular_pulse_response, step_response,
};
use ricemath_dynamics::{Error, Float, Sdof};

fn step<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(step_response(&s, c.arg(2))?.to_vec())
}

fn rectangular<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(rectangular_pulse_response(&s, c.arg(2), c.arg(3))?.to_vec())
}

fn ramp<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(ramp_step_response(&s, c.arg(2), c.arg(3))?.to_vec())
}

#[test]
fn step_response_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("step_response", "-", step);
    let b = common::replay::<f32, _>("step_response", "-", step);
    assert_eq!((a.rows, a.error_rows), (49, 1));
    assert_eq!((b.rows, b.error_rows), (49, 1));
}

#[test]
fn rectangular_pulse_response_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("rectangular_pulse_response", "-", rectangular);
    let b = common::replay::<f32, _>("rectangular_pulse_response", "-", rectangular);
    assert_eq!((a.rows, a.error_rows), (97, 1));
    assert_eq!((b.rows, b.error_rows), (97, 1));
}

#[test]
fn ramp_step_response_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("ramp_step_response", "-", ramp);
    let b = common::replay::<f32, _>("ramp_step_response", "-", ramp);
    assert_eq!((a.rows, a.error_rows), (97, 1));
    assert_eq!((b.rows, b.error_rows), (97, 1));
}

fn starts_from_rest<T: Float>() {
    for z in [0.0, 0.05, 1.0, 2.0] {
        let s = Sdof::new(T::TWO, T::from_f64(z)).unwrap();
        for state in [
            step_response(&s, T::ZERO).unwrap(),
            rectangular_pulse_response(&s, T::HALF, T::ZERO).unwrap(),
            ramp_step_response(&s, T::HALF, T::ZERO).unwrap(),
        ] {
            assert_eq!(state, [T::ZERO, T::ZERO]);
        }
    }
}

#[test]
fn all_responses_start_from_rest() {
    starts_from_rest::<f64>();
    starts_from_rest::<f32>();
}

#[test]
fn undamped_step_peaks_at_twice_static_deflection() {
    let s = Sdof::new(3.0_f64, 0.0).unwrap();
    let t = core::f64::consts::PI / s.omega;
    let [u, v] = step_response(&s, t).unwrap();
    assert!((u - 2.0).abs() < 1e-14);
    assert!(v.abs() < 1e-14);
    for offset in [-0.01, 0.01] {
        let [nearby, _] = step_response(&s, t + offset).unwrap();
        assert!(nearby < u);
    }
}

#[test]
fn long_pulse_equals_step_before_unloading() {
    for z in [0.0_f64, 0.05, 1.0, 2.0] {
        let s = Sdof::new(2.0, z).unwrap();
        assert_eq!(
            rectangular_pulse_response(&s, 1e6, 1.7).unwrap(),
            step_response(&s, 1.7).unwrap()
        );
    }
}

#[test]
fn short_ramp_approaches_step() {
    for z in [0.0_f64, 0.05, 1.0, 2.0] {
        let s = Sdof::new(2.0, z).unwrap();
        let tr = 1e-6 * core::f64::consts::TAU / s.omega;
        let actual = ramp_step_response(&s, tr, 1.7).unwrap();
        let expected = step_response(&s, 1.7).unwrap();
        for (a, e) in actual.into_iter().zip(expected) {
            assert!((a - e).abs() < 1e-5, "zeta={z}: {a} versus {e}");
        }
    }
}

fn input_errors<T: Float>() {
    let s = Sdof::new(T::TWO, T::HALF).unwrap();
    for invalid in [-T::ONE, T::ZERO, T::NAN, T::INFINITY, -T::INFINITY] {
        assert!(matches!(
            rectangular_pulse_response(&s, invalid, -T::ONE),
            Err(Error::InvalidInput { name: "td", .. })
        ));
        assert!(matches!(
            ramp_step_response(&s, invalid, -T::ONE),
            Err(Error::InvalidInput { name: "tr", .. })
        ));
    }
    for invalid in [-T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        for result in [
            step_response(&s, invalid),
            rectangular_pulse_response(&s, T::ONE, invalid),
            ramp_step_response(&s, T::ONE, invalid),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "t", .. })));
        }
    }
}

#[test]
fn inputs_are_checked_in_argument_order() {
    input_errors::<f64>();
    input_errors::<f32>();
}
