//! Boundary regression for the sixth mutation row: the yield test of `newmark_bilinear`.
//!
//! The other nine mutants of this row are equivalent or show a fault of the real code; see
//! `docs/mutants/6-modal-harmonic.md`.

use ricemath_dynamics::Sdof;
use ricemath_dynamics::newmark::newmark_bilinear;

/// Row 1 of a bilinear run with `yield_force` far above every force, so every step is elastic.
fn elastic_row(sys: &Sdof<f64>, hardening: f64, dt: f64, p: &[f64; 2]) -> [f64; 4] {
    let mut out = [[0.0; 4]; 2];
    newmark_bilinear(sys, 1.0e300, hardening, dt, p, &mut out).unwrap();
    out[1]
}

#[test]
fn newmark_bilinear_force_exactly_at_yield_stays_elastic() {
    // Given a first step whose elastic spring force k u1 is exactly the yield force, when the
    // run is made with that yield force, then the step is still elastic: the yield branch is
    // taken only when the force is above the yield force, so row 1 has the same bits as the
    // run that never yields. The cases come from a search: the yield branch would solve the
    // step again with other roundings and change the last bit of u, v or a.
    let cases: [(f64, f64, f64, f64, [f64; 2]); 3] = [
        (
            4.454_537_969_198_410_5e-1,
            1.789_004_696_178_553_3e-2,
            0.0,
            2.812_291_543_536_984e-1,
            [0.311_698_040_635_9, 0.054_219_994_598_636_134],
        ),
        (
            4.571_483_461_655_979,
            5.134_709_705_942_717e-2,
            0.0,
            2.365_850_299_782_143e-1,
            [0.899_917_930_959_218, -1.867_700_111_946_067_7],
        ),
        (
            5.460_807_960_491_996e-1,
            1.808_777_854_025_681_6e-1,
            2.837_093_841_467_303e-1,
            2.528_830_419_726_211e-1,
            [-0.572_790_127_476_709_5, -1.262_519_973_283_130_7],
        ),
    ];
    for (omega, zeta, hardening, dt, p) in cases {
        let sys = Sdof::new(omega, zeta).unwrap();
        let elastic = elastic_row(&sys, hardening, dt, &p);
        // The spring force of the elastic first step: stiffness omega^2 times u1.
        let yield_force = ((omega * omega) * elastic[0]).abs();
        assert!(yield_force > 0.0);
        let mut out = [[0.0; 4]; 2];
        newmark_bilinear(&sys, yield_force, hardening, dt, &p, &mut out).unwrap();
        for (got, want) in out[1].iter().zip(elastic.iter()) {
            assert_eq!(
                got.to_bits(),
                want.to_bits(),
                "omega {omega}: {:?} vs {elastic:?}",
                out[1]
            );
        }
    }
}
