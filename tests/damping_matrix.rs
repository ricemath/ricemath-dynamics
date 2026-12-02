//! Given matrix inputs, when damping helpers run, then oracle values and modal identities hold.
mod common;
use ricemath_dynamics::damping::{modal_damping_matrix as modal, modal_damping_ratios as ratios, rayleigh_damping_matrix as rayleigh, rayleigh_ratio};
use ricemath_dynamics::{Error, Float};
#[test]
fn scalar_and_modal_identities() {
    let mut c = [0.0; 1];
    modal(&[4.0], &[0.5], &[9.0], &[0.05], 1, &mut [0.0], &mut c).unwrap();
    assert!((c[0] - 1.2_f64).abs() < 1e-14);
    let mut z = [0.0];
    ratios(&c, &[0.5], &[9.0], 1, &mut z).unwrap();
    assert!((z[0] - 0.05).abs() < 1e-14);
    rayleigh(0.1, 0.02, &[4.0], &[36.0], 1, &mut c).unwrap();
    ratios(&c, &[0.5], &[9.0], 1, &mut z).unwrap();
    assert!((z[0] - rayleigh_ratio(0.1, 0.02, 3.0).unwrap()).abs() < 1e-14);
}
