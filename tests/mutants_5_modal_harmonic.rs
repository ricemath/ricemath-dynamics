//! Boundary regressions for the modal and harmonic mutation campaign (overflow branches).
//!
//! Each expected value comes from exact mathematics; the comments give the reasoning.

use ricemath_dynamics::{cqc_correlation, harmonic_response};

fn close(got: f64, want: f64, rel: f64) -> bool {
    (got - want).abs() <= rel * want.abs()
}

#[test]
fn harmonic_response_rescues_an_overflowed_two_zeta() {
    // Given zeta 1e308 and r 0.25, when 2 zeta overflows, then q = zeta (2 r) = 5e307 is
    // used: exactly, rd = 1 / sqrt(0.9375^2 + q^2) = 2e-308 (relative error far below 1e-300),
    // rv = r rd, ra = r^2 rd, the phase is pi/2 to the last bit and tr = 1 to the last bit.
    let [rd, phase, rv, ra, tr] = harmonic_response(1.0e308_f64, 0.25).unwrap();
    assert!(close(rd, 2.0e-308, 1.0e-12), "rd = {rd:e}");
    assert!(close(rv, 5.0e-309, 1.0e-12), "rv = {rv:e}");
    assert!(close(ra, 1.25e-309, 1.0e-12), "ra = {ra:e}");
    assert_eq!(phase.to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
    assert_eq!(tr.to_bits(), 1.0_f64.to_bits());
}

#[test]
fn harmonic_response_subnormal_rd_takes_the_ratio_for_tr() {
    // Given q = zeta (2 r) huge and rd subnormal, when tr is formed, then the exact value
    // sqrt(1 + q^2) / sqrt(d^2 + q^2) rounds to 1, and the result has the bits of 1.
    for (zeta, r) in [
        (1.5e308_f64, 0.5),
        (1.7e308, 0.5),
        (1.3e308, 0.375),
        (1.0e308, 0.25),
    ] {
        let [rd, _, _, _, tr] = harmonic_response(zeta, r).unwrap();
        assert!(rd < f64::MIN_POSITIVE && rd > 0.0, "rd = {rd:e}");
        assert_eq!(tr.to_bits(), 1.0_f64.to_bits(), "zeta {zeta:e} r {r}");
    }
}

#[test]
fn harmonic_response_rejects_a_q_that_still_overflows() {
    // Given zeta 1.7e308 and r 0.9, when q = zeta (2 r) = 3.06e308 overflows, then tr is not
    // representable (rd, rv and ra are 0) and the result is the InvalidInput error for r.
    let res = harmonic_response(1.7e308_f64, 0.9);
    assert!(res.is_err(), "got {res:?}");
}

#[test]
fn cqc_correlation_huge_zeta_tends_to_two_sqrt_beta_over_one_plus_beta() {
    // Given beta 4 and zeta 3e153, when 8 zeta^2 (1 + beta) overflows, then exactly
    // rho = 320 z^2 / (225 + 400 z^2) = 0.8 - 1.8e-307, so the result is 0.8 to 1e-15.
    let rho = cqc_correlation(4.0_f64, 3.0e153).unwrap();
    assert!(close(rho, 0.8, 1.0e-15), "rho = {rho:e}");
}

#[test]
fn cqc_correlation_huge_beta_and_zeta() {
    // Given beta 1e70 and zeta 1e100, when beta^1.5 zeta^2 overflows, then exactly
    // rho = 8 z^2 sqrt(b) / ((1 + b) ((1 - b)^2 / b + 4 z^2)) = 2e-35 (1 + O(1e-60)).
    let rho = cqc_correlation(1.0e70_f64, 1.0e100).unwrap();
    assert!(close(rho, 2.0e-35, 1.0e-14), "rho = {rho:e}");
}

#[test]
fn cqc_correlation_equal_frequencies_with_huge_zeta_is_one() {
    // Given beta exactly 1 and zeta 4e153, when 8 zeta^2 * 2 overflows, then rho = 1 exactly
    // (the coefficient is 1 at beta = 1 for every zeta).
    let rho = cqc_correlation(1.0_f64, 4.0e153).unwrap();
    assert_eq!(rho.to_bits(), 1.0_f64.to_bits());
}
