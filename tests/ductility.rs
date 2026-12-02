//! Constant-ductility spectrum oracle replay and inverse properties.
mod common;

use ricemath_dynamics::spectrum::{constant_ductility_spectrum, ductility_demand, yield_strength_for_ductility};
use ricemath_dynamics::{Error, Float, Sdof};

#[test]
fn inverse_and_elastic_limit() {
    let sys = Sdof::from_period(0.8_f64, 0.05).unwrap();
    let ag: Vec<_> = (0..101).map(|i| (f64::from(i) * 0.15).sin()).collect();
    let mut work = vec![[0.0; 4]; ag.len() + 1];
    let mut out = [[0.0; 3]; 2];
    for mu in [1.0, 2.0, 4.0, 6.0] {
        constant_ductility_spectrum(&ag, 0.01, 0.05, mu, 0.05, &[0.8], &mut work, &mut out).unwrap();
        let [[fy, uy, reduction], tail] = out;
        assert!(fy > 0.0 && reduction >= 1.0);
        assert!((uy - fy / sys.omega.powi(2)).abs() < 1e-14);
        if mu == 1.0 { assert_eq!(reduction, 1.0); }
        let found = yield_strength_for_ductility(&sys, mu, 0.05, 0.01, &ag, &mut work).unwrap();
        assert_eq!(fy, found);
        let demand = ductility_demand(&sys, fy, 0.05, 0.01, &ag, &mut work).unwrap();
        assert!((demand - mu).abs() < 1e-9);
        assert_eq!(tail, [0.0; 3]);
        assert_eq!(work.last().unwrap(), &[0.0; 4]);
    }
}
