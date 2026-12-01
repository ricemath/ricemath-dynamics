//! Bilinear Newmark oracle replay and constitutive properties.
mod common;

use ricemath_dynamics::newmark::{newmark, newmark_bilinear};
use ricemath_dynamics::{Error, Float, Sdof};

#[test]
fn elastic_limits_match_linear_newmark() {
    let sys = Sdof::new(3.0_f64, 0.05).unwrap();
    let p: Vec<_> = (0..301).map(|i| (f64::from(i) * 0.07).sin()).collect();
    let mut linear = vec![[0.0; 3]; p.len()];
    newmark(&sys, 0.5, 0.25, 0.01, &p, [0.0; 2], &mut linear).unwrap();
    for (fy, h) in [(100.0, 0.0), (0.01, 1.0)] {
        let mut out = vec![[0.0; 4]; p.len()];
        newmark_bilinear(&sys, fy, h, 0.01, &p, &mut out).unwrap();
        for (actual, expected) in out.iter().zip(&linear) {
            for (a, b) in actual.iter().zip(expected) {
                assert!((a - b).abs() < 1e-9);
            }
        }
    }
}
