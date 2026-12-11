//! scratch
use ricemath_dynamics::*;
#[test]
fn scan() {
    let z0 = core::f64::consts::FRAC_1_SQRT_2.to_bits();
    for b in z0 - 6..z0 + 6 {
        let z = f64::from_bits(b);
        let x = 1.0 - 2.0 * (z * z);
        println!("{b} x={x:e} {:?}", resonance_peak(z).unwrap());
    }
    for e in [1e50, 1e100, 1e150, 1e155, 1e160, 1e200, 1e300, 1e-50, 1e-100, 1e-200, 1e-300] {
        println!("beta {e:e} {:?}", cqc_correlation(e, 0.05));
    }
}
