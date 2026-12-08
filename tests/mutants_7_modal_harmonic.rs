//! Mutation row 7: the overflow branch of `cqc_correlation`.
//!
//! The other eight mutants of this row are equivalent; see `docs/mutants/7-modal-harmonic.md`.

use ricemath_dynamics::cqc_correlation;

#[test]
fn cqc_correlation_overflow_branch_stays_inside_exact_bounds() {
    // Given a frequency ratio and a damping ratio so large that the numerator of the plain
    // formula overflows, when the coefficient is computed, then it is above 0 (the documented
    // range) and not above the coefficient of the reciprocal ratio. In exact mathematics the
    // two are equal; the reciprocal ratio does not overflow. Only an upper bound is asserted:
    // the value of this branch is below the exact one at these inputs.
    let zeta = 1.0e30_f64;
    for beta in [1.0e100_f64, 1.0e110, 1.0e120] {
        let rho = cqc_correlation(beta, zeta).unwrap();
        let reciprocal = cqc_correlation(beta.recip(), zeta).unwrap();
        assert!(rho > 0.0, "beta {beta:e}: {rho:e}");
        assert!(
            rho <= reciprocal * (1.0 + 1.0e-12),
            "beta {beta:e}: {rho:e} above {reciprocal:e}"
        );
    }
}
