//! Boundary checks next to the six equivalent mutants listed in docs/mutants/8-harmonic-free.md.

use ricemath_dynamics::{Sdof, cqc_correlation, resonance_peak};

#[test]
fn no_double_zeta_gives_x_exactly_zero_near_the_cut() {
    // Given the doubles around 1/sqrt(2), when the peak runs, then none has 2 zeta^2 == 1,
    // and each one is either a peak below 1 or exactly [0, 1].
    let z0 = core::f64::consts::FRAC_1_SQRT_2.to_bits();
    for b in z0 - 6..z0 + 6 {
        let z = f64::from_bits(b);
        assert!(1.0 - 2.0 * (z * z) != 0.0);
        let [r, a] = resonance_peak(z).unwrap();
        assert!(r == 0.0 || r > 0.0 && a >= 0.9999999999999998);
    }
}

#[test]
fn cqc_correlation_at_unit_beta_and_large_beta_is_finite() {
    // Given beta 1, when the coefficient runs, then it is 1; for a huge beta it is finite.
    assert_eq!(
        cqc_correlation(1.0_f64, 0.05).unwrap().to_bits(),
        1.0_f64.to_bits()
    );
    let r = cqc_correlation(1e124_f64, 0.05).unwrap();
    assert!(r.is_finite() && r >= 0.0);
}

#[test]
fn damped_omega_at_zeta_one_is_positive_zero() {
    // Given zeta exactly 1, when damped_omega runs, then the bits are those of +0.
    let sys = Sdof::new(3.0_f64, 1.0).unwrap();
    assert_eq!(sys.damped_omega().to_bits(), 0);
}
