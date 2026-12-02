//! Modal frequency response oracle replay, convention and buffer checks.
mod common;
use ricemath_dynamics::modal::{ModalBasis, modal_force_frf, modal_ground_frf};
use ricemath_dynamics::{Error, Float, harmonic_response};
fn properties<T: Float>() {
    let f = T::from_f64;
    for z in [0.0, 0.02, 0.5] {
        for w in [0.0, 1.0, 1.999, 2.0, 3.0] {
            if z == 0.0 && w == 2.0 { continue; }
            let mut force = [[T::ZERO; 2]; 2];
            let mut ground = force;
            let basis = ModalBasis { n: 1, omega2: &[f(4.0)], phi: &[T::ONE], gamma: &[T::ONE] };
            modal_force_frf(basis.omega2, basis.phi, 1, f(z), &[T::ONE], f(w), &mut force).unwrap();
            modal_ground_frf(basis, f(z), f(w), &mut ground).unwrap();
            let [rd, phase, ..] = harmonic_response(f(z), f(w / 2.0)).unwrap();
            let [re, im] = force[0];
            let tol = f(32.0) * T::EPSILON;
            assert!((f(4.0) * re.hypot(im) - rd).abs() <= tol * rd);
            assert!((im.atan2(re) + phase).abs() <= tol);
            assert_eq!(ground[0], [-re, -im]);
            assert_eq!(force[1], [T::ZERO; 2]);
            if w == 0.0 { assert_eq!(im, T::ZERO); }
        }
    }
}
#[test]
fn convention_and_properties() { properties::<f64>(); properties::<f32>(); }
