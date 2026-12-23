//! The uncertain forms of the `Sdof` functions: value bits, gradients against a central
//! difference of the plain function, the seam of `damped_omega` and the errors.

use ricemath_dynamics::Sdof;
use ricemath_dynamics::uncertain::{Measured, UncertainError};

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn values_have_the_bits_of_the_plain_calls() {
    let plain = Sdof::from_mass_stiffness(1.5_f64, 6.0, 0.3).unwrap();
    let [w, z] = Sdof::from_mass_stiffness_u(m(1.5, 0.01), m(6.0, 0.1), m(0.3, 0.0)).unwrap();
    assert_eq!(w.unwrap().value.to_bits(), plain.omega.to_bits());
    assert_eq!(z.unwrap().value.to_bits(), plain.zeta.to_bits());
    let sys = Sdof::new(2.0_f64, 0.05).unwrap();
    let p = Sdof::period_u(m(2.0, 0.0), m(0.05, 0.0)).unwrap();
    assert_eq!(p.value.to_bits(), sys.period().to_bits());
    assert_eq!(p.std_dev, 0.0);
    let d = Sdof::damped_omega_u(m(2.0, 0.0), m(0.05, 0.0)).unwrap();
    assert_eq!(d.value.to_bits(), sys.damped_omega().to_bits());
}

#[test]
fn gradients_agree_with_a_central_difference() {
    let h = 1e-6;
    let x = [1.5_f64, 6.0, 0.3];
    let p = Sdof::from_mass_stiffness_propagate(x, [0.0; 3], None).unwrap();
    for i in 0..3 {
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let fa = Sdof::from_mass_stiffness(a[0], a[1], a[2]).unwrap();
        let fb = Sdof::from_mass_stiffness(b[0], b[1], b[2]).unwrap();
        let gw = (fa.omega - fb.omega) / (2.0 * h);
        let gz = (fa.zeta - fb.zeta) / (2.0 * h);
        assert!((p.gradients[0][i] - gw).abs() < 1e-6);
        assert!((p.gradients[1][i] - gz).abs() < 1e-6);
    }
    let d = Sdof::damped_omega_propagate([2.0, 0.4], [0.0; 2], None).unwrap();
    let f = |w: f64, z: f64| Sdof::new(w, z).unwrap().damped_omega();
    assert!((d.gradient[0] - (f(2.0 + h, 0.4) - f(2.0 - h, 0.4)) / (2.0 * h)).abs() < 1e-6);
    assert!((d.gradient[1] - (f(2.0, 0.4 + h) - f(2.0, 0.4 - h)) / (2.0 * h)).abs() < 1e-6);
}

#[test]
fn seam_at_critical_damping_and_errors() {
    let near = Sdof::damped_omega_u(m(2.0, 0.0), m(0.99, 0.01)).unwrap();
    assert!(near.warning.is_some() && near.std_dev > 0.0);
    let far = Sdof::damped_omega_u(m(2.0, 0.0), m(0.5, 0.01)).unwrap();
    assert!(far.warning.is_none());
    let above = Sdof::damped_omega_u(m(2.0, 0.0), m(2.0, 0.01)).unwrap();
    assert_eq!(
        (above.value, above.std_dev, above.warning.is_none()),
        (0.0, 0.0, true)
    );
    assert!(matches!(
        Sdof::damped_omega_u(m(2.0, 0.0), m(1.0, 0.01)),
        Err(UncertainError::Unavailable(_))
    ));
    assert!(matches!(
        Sdof::new_u(m(0.0, 0.1), m(0.1, 0.0)),
        Err(UncertainError::Plain(_))
    ));
    assert!(Measured::new(1.0_f64, -1.0).is_err());
    let near_zero = Sdof::new_u(m(1.0, 0.0), m(0.01, 0.01)).unwrap();
    assert!(near_zero[1].unwrap().warning.is_some());
}
