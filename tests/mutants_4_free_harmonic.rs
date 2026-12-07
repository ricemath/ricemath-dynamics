//! Boundary regressions for the free, harmonic, Newmark and system mutation campaign.

use ricemath_dynamics::newmark::newmark_bilinear;
use ricemath_dynamics::{Sdof, resonance_peak};

#[test]
fn bilinear_trial_force_exactly_at_yield_stays_elastic() {
    // Given omega 1 (stiffness 1), dt 2 and a load of 3 after a zero start, when the trial
    // force is exactly the yield force 1.5, then the step is elastic and fs is exactly 1.5.
    let sys = Sdof::new(1.0_f64, 0.0).unwrap();
    let mut out = [[0.0_f64; 4]; 4];
    newmark_bilinear(&sys, 1.5, 0.3, 2.0, &[0.0, 3.0, -1.0, -2.0], &mut out).unwrap();
    assert_eq!(out[1][0].to_bits(), 1.5_f64.to_bits());
    assert_eq!(out[1][3].to_bits(), 1.5_f64.to_bits());
}

#[test]
fn damped_omega_at_critical_damping_is_positive_zero() {
    // Given zeta exactly 1, when damped_omega runs, then the bits are those of +0.
    let sys = Sdof::new(2.0_f64, 1.0).unwrap();
    assert_eq!(sys.damped_omega().to_bits(), 0);
}

#[test]
fn resonance_peak_near_the_cut_has_no_peak_above_it() {
    // Given zeta at the double nearest 1/sqrt(2), when the peak runs, then 2 zeta^2 >= 1
    // and the result is exactly [0, 1].
    let z = core::f64::consts::FRAC_1_SQRT_2;
    let [r, rd] = resonance_peak(z).unwrap();
    assert_eq!(r.to_bits(), 0);
    assert_eq!(rd.to_bits(), 1.0_f64.to_bits());
}
