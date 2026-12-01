//! Tests of the harmonic steady state: the replay of every fixture row with the routes O and X,
//! and the route P properties.

mod common;

use common::Case;
use ricemath_dynamics::harmonic::{harmonic_response, resonance_peak};
use ricemath_dynamics::{Error, Float};

/// One `harmonic_response` row: `args` = `zeta,r`; result `[rd, phase, rv, ra, tr]`.
fn response<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(harmonic_response(c.arg(0), c.arg(1))?.to_vec())
}

/// One `resonance_peak` row: `args` = `zeta`; result `[r_peak, rd_peak]`.
fn peak<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(resonance_peak(c.arg(0))?.to_vec())
}

#[test]
fn harmonic_response_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("harmonic_response", "-", response);
    let b = common::replay::<f32, _>("harmonic_response", "-", response);
    assert_eq!((a.rows, a.error_rows), (279, 4));
    assert_eq!((b.rows, b.error_rows), (279, 4));
}

#[test]
fn resonance_peak_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("resonance_peak", "-", peak);
    let b = common::replay::<f32, _>("resonance_peak", "-", peak);
    assert_eq!((a.rows, a.error_rows), (15, 1));
    assert_eq!((b.rows, b.error_rows), (15, 1));
}

#[test]
fn static_force_has_unit_amplification_and_zero_phase() {
    // r = 0: Rd is 1 and the phase is 0 for every damping ratio.
    for zeta in [0.0_f64, 0.05, 0.3, 1.0, 2.0, 50.0] {
        let [rd, phase, ..] = harmonic_response(zeta, 0.0).unwrap();
        assert_eq!(
            (rd.to_bits(), phase.to_bits()),
            (1.0_f64.to_bits(), 0.0_f64.to_bits()),
            "{zeta}"
        );
    }
    for zeta in [0.0_f32, 0.05, 1.0, 10.0] {
        let [rd, phase, ..] = harmonic_response(zeta, 0.0).unwrap();
        assert_eq!(
            (rd.to_bits(), phase.to_bits()),
            (1.0_f32.to_bits(), 0.0_f32.to_bits()),
            "{zeta}"
        );
    }
}

#[test]
fn transmissibility_is_one_at_sqrt_two() {
    let r = 2.0_f64.sqrt();
    for zeta in [0.0_f64, 0.05, 0.3, 1.0, 2.0] {
        let tr = harmonic_response(zeta, r).unwrap()[4];
        assert!((tr - 1.0).abs() < 1e-14, "{zeta}: {tr}");
    }
}

#[test]
fn acceleration_amplification_approaches_one_at_large_r() {
    // Route P: Ra tends to 1 as the frequency ratio grows.
    let ra = harmonic_response(0.05_f64, 1.0e6).unwrap()[3];
    assert!((ra - 1.0).abs() < 1e-9, "{ra}");
}

#[test]
fn resonance_peak_exceeds_its_neighbours() {
    let zeta = 0.05_f64;
    let [r_peak, _] = resonance_peak(zeta).unwrap();
    let rd = |r: f64| harmonic_response(zeta, r).unwrap()[0];
    let at = rd(r_peak);
    assert!(at > rd(r_peak * (1.0 + 1e-3)));
    assert!(at > rd(r_peak * (1.0 - 1e-3)));
}

#[test]
fn undamped_resonance_and_the_peak_limit() {
    assert!(matches!(
        harmonic_response(0.0_f64, 1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        harmonic_response(0.0_f32, 1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        resonance_peak(0.0_f64),
        Err(Error::InvalidInput { name: "zeta", .. })
    ));
    assert!(matches!(
        resonance_peak(0.0_f32),
        Err(Error::InvalidInput { name: "zeta", .. })
    ));
    let [r_peak, rd_peak] = resonance_peak(0.8_f64).unwrap();
    assert_eq!(
        (r_peak.to_bits(), rd_peak.to_bits()),
        (0.0_f64.to_bits(), 1.0_f64.to_bits())
    );
    let [r_peak, rd_peak] = resonance_peak(0.8_f32).unwrap();
    assert_eq!(
        (r_peak.to_bits(), rd_peak.to_bits()),
        (0.0_f32.to_bits(), 1.0_f32.to_bits())
    );
}
