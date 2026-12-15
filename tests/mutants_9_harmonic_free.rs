//! Boundary tests for the mutants listed in docs/mutants/9-harmonic-free.md.

use ricemath_dynamics::newmark::newmark_bilinear;
use ricemath_dynamics::{Sdof, resonance_peak};

#[test]
fn bilinear_trial_force_exactly_at_yield_is_elastic() {
    // Given stiffness 1, yield force 1.5 and a load of 3 after a zero start, when the trial
    // force equals the yield force, then the step is elastic: displacement and force are 1.5.
    let sys = Sdof::new(1.0_f64, 0.0).unwrap();
    let mut out = [[0.0_f64; 4]; 4];
    newmark_bilinear(&sys, 1.5, 0.3, 2.0, &[0.0, 3.0, -1.0, -2.0], &mut out).unwrap();
    assert_eq!(out[1][0].to_bits(), 1.5_f64.to_bits());
    assert_eq!(out[1][3].to_bits(), 1.5_f64.to_bits());
}

#[test]
fn no_float_near_the_resonance_cut_has_two_zeta_squared_equal_one() {
    // Given the f32 values around 1/sqrt(2), when the peak runs, then it is either [0, 1] or a
    // peak ratio above 0 (the cut `x == 0` is never met).
    let z0 = core::f32::consts::FRAC_1_SQRT_2.to_bits();
    for b in z0 - 40..z0 + 40 {
        let z = f32::from_bits(b);
        assert!((1.0 - 2.0 * (z * z)).abs() > 0.0);
        let [r, a] = resonance_peak(z).unwrap();
        assert!(r.to_bits() == 0 && a.to_bits() == 1.0_f32.to_bits() || r > 0.0);
    }
}
