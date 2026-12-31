//! The number-form lists have complete examples and retain the native float APIs.

mod common;

use common::Case;
use dynamics::{Error, Float, Sdof};
use ricemath_dynamics as dynamics;

fn free<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let sys = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(dynamics::free_response(&sys, c.arg(2), c.arg(3), c.arg(4))?.to_vec())
}

#[test]
fn native_forms_keep_fixture_results() {
    let wide = common::replay::<f64, _>("free_response", "-", free);
    let single = common::replay::<f32, _>("free_response", "-", free);
    assert_eq!(wide.rows, single.rows);
    assert!(wide.rows > 0);
}

#[test]
fn central_examples() {
    assert!(
        dynamics::central::central_difference::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2],
            [0.0; 2],
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::central::central_difference::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2],
            [0.0; 2],
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
}

#[test]
fn damping_examples() {
    assert!(dynamics::damping::rayleigh_coefficients::<f64>(2.0_f64, 6.0, 0.05, 0.03).is_ok());
    assert!(dynamics::damping::rayleigh_coefficients::<f32>(2.0_f32, 6.0, 0.05, 0.03).is_ok());
    assert!(dynamics::damping::zeta_from_decay::<f64>(1.0_f64, 0.5, 1).is_ok());
    assert!(dynamics::damping::zeta_from_decay::<f32>(1.0_f32, 0.5, 1).is_ok());
    assert!(dynamics::damping::zeta_from_half_power::<f64>(0.9_f64, 1.1).is_ok());
    assert!(dynamics::damping::zeta_from_half_power::<f32>(0.9_f32, 1.1).is_ok());
    assert!(
        dynamics::damping::rayleigh_damping_matrix::<f64>(
            0.1,
            0.2,
            &[1.0],
            &[4.0],
            1,
            &mut [0.0; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::damping::rayleigh_damping_matrix::<f32>(
            0.1,
            0.2,
            &[1.0],
            &[4.0],
            1,
            &mut [0.0; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::damping::modal_damping_matrix::<f64>(
            &[4.0],
            &[0.5],
            &[9.0],
            &[0.05],
            1,
            &mut [0.0; 1],
            &mut [0.0; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::damping::modal_damping_matrix::<f32>(
            &[4.0],
            &[0.5],
            &[9.0],
            &[0.05],
            1,
            &mut [0.0; 1],
            &mut [0.0; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::damping::modal_damping_ratios::<f64>(&[1.2], &[0.5], &[9.0], 1, &mut [0.0; 1])
            .is_ok()
    );
    assert!(
        dynamics::damping::modal_damping_ratios::<f32>(&[1.2], &[0.5], &[9.0], 1, &mut [0.0; 1])
            .is_ok()
    );
    assert!(dynamics::rayleigh_ratio::<f64>(0.2, 0.01, 2.0).is_ok());
    assert!(dynamics::rayleigh_ratio::<f32>(0.2, 0.01, 2.0).is_ok());
}

#[test]
fn free_examples() {
    assert!(
        dynamics::free::free_response::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::free::free_response::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.5
        )
        .is_ok()
    );
}

#[test]
fn harmonic_examples() {
    assert!(dynamics::harmonic::harmonic_response::<f64>(0.05_f64, 0.0).is_ok());
    assert!(dynamics::harmonic::harmonic_response::<f32>(0.05_f32, 0.0).is_ok());
    assert!(dynamics::harmonic::resonance_peak::<f64>(0.05_f64).is_ok());
    assert!(dynamics::harmonic::resonance_peak::<f32>(0.05_f32).is_ok());
}

#[test]
fn modal_examples() {
    assert!(dynamics::modal::participation::<f64>(&[2.0_f64], 1, &[1.0], &[1.0]).is_ok());
    assert!(dynamics::modal::participation::<f32>(&[2.0_f32], 1, &[1.0], &[1.0]).is_ok());
    assert!(dynamics::modal::srss::<f64>(&[3.0_f64, 4.0]).is_ok());
    assert!(dynamics::modal::srss::<f32>(&[3.0_f32, 4.0]).is_ok());
    assert!(dynamics::modal::cqc_correlation::<f64>(1.0_f64, 0.05).is_ok());
    assert!(dynamics::modal::cqc_correlation::<f32>(1.0_f32, 0.05).is_ok());
    assert!(dynamics::modal::cqc::<f64>(&[3.0_f64], &[2.0], 0.05).is_ok());
    assert!(dynamics::modal::cqc::<f32>(&[3.0_f32], &[2.0], 0.05).is_ok());
    assert!(
        dynamics::modal::modal_time_history::<f64>(
            dynamics::modal::ModalBasis {
                n: 1,
                omega2: &[4.0],
                phi: &[1.0],
                gamma: &[1.0]
            },
            0.05,
            &[0.0; 2],
            0.01,
            0,
            &mut [[0.0; 3]; 2],
            &mut [0.0; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::modal::modal_time_history::<f32>(
            dynamics::modal::ModalBasis {
                n: 1,
                omega2: &[4.0],
                phi: &[1.0],
                gamma: &[1.0]
            },
            0.05,
            &[0.0; 2],
            0.01,
            0,
            &mut [[0.0; 3]; 2],
            &mut [0.0; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::modal::modal_force_frf::<f64>(
            &[4.0_f64],
            &[1.0],
            1,
            0.05,
            &[1.0],
            0.0,
            &mut [[0.0; 2]]
        )
        .is_ok()
    );
    assert!(
        dynamics::modal::modal_force_frf::<f32>(
            &[4.0_f32],
            &[1.0],
            1,
            0.05,
            &[1.0],
            0.0,
            &mut [[0.0; 2]]
        )
        .is_ok()
    );
    assert!(
        dynamics::modal::modal_ground_frf::<f64>(
            dynamics::modal::ModalBasis {
                n: 1,
                omega2: &[4.0],
                phi: &[1.0],
                gamma: &[1.0]
            },
            0.05,
            0.0,
            &mut [[0.0; 2]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::modal::modal_ground_frf::<f32>(
            dynamics::modal::ModalBasis {
                n: 1,
                omega2: &[4.0],
                phi: &[1.0],
                gamma: &[1.0]
            },
            0.05,
            0.0,
            &mut [[0.0; 2]; 1]
        )
        .is_ok()
    );
}

#[test]
fn modes_examples() {
    assert_ne!(dynamics::modes::modes_work_len(1), usize::MAX);
    assert!(
        dynamics::modes::modes::<f64>(
            &[4.0],
            &[1.0],
            1,
            &mut [0.0; 1],
            &mut [0.0; 1],
            &mut [0.0; 3]
        )
        .is_ok()
    );
    assert!(
        dynamics::modes::modes::<f32>(
            &[4.0],
            &[1.0],
            1,
            &mut [0.0; 1],
            &mut [0.0; 1],
            &mut [0.0; 3]
        )
        .is_ok()
    );
}

#[test]
fn newmark_examples() {
    assert!(
        dynamics::newmark::newmark::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.5,
            0.25,
            0.01,
            &[0.0; 2],
            [0.0; 2],
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::newmark::newmark::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.5,
            0.25,
            0.01,
            &[0.0; 2],
            [0.0; 2],
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::newmark::newmark_bilinear::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.01,
            &[0.0; 2],
            &mut [[0.0; 4]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::newmark::newmark_bilinear::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.01,
            &[0.0; 2],
            &mut [[0.0; 4]; 2]
        )
        .is_ok()
    );
    assert_ne!(dynamics::newmark::newmark_mdof_work_len(1), usize::MAX);
    assert!(
        dynamics::newmark::newmark_mdof::<f64>(
            dynamics::newmark::MdofMatrices {
                m: &[1.0],
                c: &[0.2],
                k: &[4.0]
            },
            1,
            0.01,
            &[0.0; 2],
            [&[0.0], &[0.0]],
            &mut [0.0; 20],
            &mut [0.0; 6]
        )
        .is_ok()
    );
    assert!(
        dynamics::newmark::newmark_mdof::<f32>(
            dynamics::newmark::MdofMatrices {
                m: &[1.0],
                c: &[0.2],
                k: &[4.0]
            },
            1,
            0.01,
            &[0.0; 2],
            [&[0.0], &[0.0]],
            &mut [0.0; 20],
            &mut [0.0; 6]
        )
        .is_ok()
    );
}

#[test]
fn piecewise_examples() {
    assert!(
        dynamics::piecewise::piecewise_exact::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2],
            [0.0; 2],
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::piecewise_exact::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2],
            [0.0; 2],
            &mut [[0.0; 3]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::piecewise_peak::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::piecewise_peak::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::energy_history::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2],
            &mut [[0.0; 4]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::energy_history::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            0.01,
            &[0.0; 2],
            &mut [[0.0; 4]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::input_energy_spectrum::<f64>(
            &[0.0; 2],
            0.01,
            0.05,
            &[1.0],
            &mut [[0.0; 2]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::piecewise::input_energy_spectrum::<f32>(
            &[0.0; 2],
            0.01,
            0.05,
            &[1.0],
            &mut [[0.0; 2]; 1]
        )
        .is_ok()
    );
}

#[test]
fn pulse_examples() {
    assert!(
        dynamics::pulse::step_response::<f64>(&dynamics::Sdof::new(2.0, 0.05).unwrap(), 0.5)
            .is_ok()
    );
    assert!(
        dynamics::pulse::step_response::<f32>(&dynamics::Sdof::new(2.0, 0.05).unwrap(), 0.5)
            .is_ok()
    );
    assert!(
        dynamics::pulse::rectangular_pulse_response::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::rectangular_pulse_response::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::ramp_step_response::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::ramp_step_response::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::half_sine_pulse_response::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::half_sine_pulse_response::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::triangular_pulse_response::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
    assert!(
        dynamics::pulse::triangular_pulse_response::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.5
        )
        .is_ok()
    );
}

#[test]
fn spectrum_examples() {
    assert!(
        dynamics::spectrum::response_spectrum::<f64>(
            &[0.0; 2],
            0.01,
            0.05,
            &[1.0],
            &mut [[0.0; 3]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::response_spectrum::<f32>(
            &[0.0; 2],
            0.01,
            0.05,
            &[1.0],
            &mut [[0.0; 3]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::response_spectrum_total::<f64>(
            &[0.0; 2],
            0.01,
            0.05,
            &[1.0],
            &mut [[0.0; 3]; 2],
            &mut [[0.0; 2]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::response_spectrum_total::<f32>(
            &[0.0; 2],
            0.01,
            0.05,
            &[1.0],
            &mut [[0.0; 3]; 2],
            &mut [[0.0; 2]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::ductility_demand::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.01,
            &[0.0; 2],
            &mut [[0.0; 4]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::ductility_demand::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.01,
            &[0.0; 2],
            &mut [[0.0; 4]; 2]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::yield_strength_for_ductility::<f64>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.01,
            &[1.0; 3],
            &mut [[0.0; 4]; 3]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::yield_strength_for_ductility::<f32>(
            &dynamics::Sdof::new(2.0, 0.05).unwrap(),
            1.0,
            0.0,
            0.01,
            &[1.0; 3],
            &mut [[0.0; 4]; 3]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::constant_ductility_spectrum::<f64>(
            &[1.0; 3],
            0.01,
            0.05,
            1.0,
            0.0,
            &[1.0],
            &mut [[0.0; 4]; 3],
            &mut [[0.0; 3]; 1]
        )
        .is_ok()
    );
    assert!(
        dynamics::spectrum::constant_ductility_spectrum::<f32>(
            &[1.0; 3],
            0.01,
            0.05,
            1.0,
            0.0,
            &[1.0],
            &mut [[0.0; 4]; 3],
            &mut [[0.0; 3]; 1]
        )
        .is_ok()
    );
}
