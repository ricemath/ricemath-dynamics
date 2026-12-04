//! Boundary and buffer regressions for the damping and modal mutation campaign.

mod common;

use common::Case;
use ricemath_dynamics::damping::modal_damping_matrix;
use ricemath_dynamics::modal::{ModalBasis, modal_force_frf, modal_ground_frf};
use ricemath_dynamics::newmark::newmark_bilinear;
use ricemath_dynamics::{Error, Float, Sdof, resonance_peak};

fn peak<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(resonance_peak(c.arg(0))?.to_vec())
}

#[test]
fn peak_fixture_routes() {
    assert!(common::replay::<f64, _>("resonance_peak", "-", peak).rows > 0);
    assert!(common::replay::<f32, _>("resonance_peak", "-", peak).rows > 0);
}

#[test]
fn modal_workspace_retains_mass_times_shapes() {
    // Given a unit mass and mode, when C is formed, then its scratch entry is +1.
    let mut work = [0.0; 2];
    let mut c = [0.0; 2];
    modal_damping_matrix(&[1.0], &[1.0], &[1.0], &[0.5], 1, &mut work, &mut c).unwrap();
    assert_eq!(work.map(f64::to_bits), [1.0_f64.to_bits(), 0]);
    assert_eq!(c.map(f64::to_bits), [1.0_f64.to_bits(), 0]);
}

fn large_diagonal<T: Float>(zeta: T) {
    let mut work = [T::ZERO];
    let mut c = [T::ZERO];
    modal_damping_matrix(
        &[T::ONE],
        &[T::ONE],
        &[T::ONE],
        &[zeta],
        1,
        &mut work,
        &mut c,
    )
    .unwrap();
    // Given C = 2*zeta exactly, when symmetrizing, then its diagonal stays finite.
    assert!(c[0].is_finite());
    assert_eq!(c[0], T::TWO * zeta);
}

#[test]
fn diagonal_is_not_averaged_with_itself() {
    large_diagonal(2.0_f64.powi(1022));
    large_diagonal(2.0_f32.powi(126));
}

#[test]
fn exact_yield_keeps_the_elastic_state() {
    // Given k=16, dt=2 and p=[0,17], when yield=16 is reached exactly,
    // then u=1, v=1, a=1 and spring force=16 (equilibrium: 1+16=17).
    let sys = Sdof::new(4.0_f64, 0.0).unwrap();
    let mut out = [[0.0; 4]; 3];
    newmark_bilinear(&sys, 16.0, 0.1, 2.0, &[0.0, 17.0], &mut out).unwrap();
    assert_eq!(
        out[1].map(f64::to_bits),
        [1.0, 1.0, 1.0, 16.0].map(f64::to_bits)
    );
    assert_eq!(out[2].map(f64::to_bits), [0; 4]);
}

#[test]
fn nearby_undamped_frequency_is_not_resonance() {
    // Given a representably distinct forcing frequency, when the squared difference
    // underflows but the difference of squares does not, then both FRF APIs accept it.
    let eigenvalue = 2.0_f64.powi(-970);
    let w = 2.0_f64.powi(-485) * (1.0 - 2.0_f64.powi(-53));
    let mut out = [[7.0; 2]; 2];
    modal_force_frf(&[eigenvalue], &[1.0], 1, 0.0, &[1.0], w, &mut out).unwrap();
    assert_eq!(out[0][0].to_bits(), 2.0_f64.powi(1022).to_bits());
    assert!(out[0][1].abs() < f64::MIN_POSITIVE);
    assert_eq!(out[1].map(f64::to_bits), [7.0_f64.to_bits(); 2]);
    let basis = ModalBasis {
        omega2: &[eigenvalue],
        phi: &[1.0],
        n: 1,
        gamma: &[1.0],
    };
    modal_ground_frf(basis, 0.0, w, &mut out).unwrap();
    assert_eq!(out[0][0].to_bits(), (-2.0_f64.powi(1022)).to_bits());
    assert!(out[0][1].abs() < f64::MIN_POSITIVE);
    assert_eq!(out[1].map(f64::to_bits), [7.0_f64.to_bits(); 2]);
}

#[test]
fn underflow_in_resonance_guard_preserves_output() {
    // Characterize the current guard's known false positive, without changing production code.
    // Given the smallest eigenvalue and w=3/4 of its natural frequency,
    // when the guard product rounds to zero, then it reports w and leaves output untouched.
    let eigenvalue = f64::from_bits(1);
    let w = 2.0_f64.powi(-537) * 0.75;
    let mut out = [[7.0; 2]];
    let result = modal_force_frf(&[eigenvalue], &[1.0], 1, 0.0, &[1.0], w, &mut out);
    assert!(matches!(result, Err(Error::InvalidInput { name: "w", .. })));
    assert_eq!(out[0].map(f64::to_bits), [7.0_f64.to_bits(); 2]);
}
