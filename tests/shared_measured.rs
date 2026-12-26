//! The measured-value type is the one of `ricemath-core`: it goes into a `_u` function with no
//! conversion, and `from_fraction` gives an input with no uncertainty.

use num_core::Fraction;
use num_core::measured::Measured;
use ricemath_dynamics::damping::{rayleigh_ratio, rayleigh_ratio_u};
use ricemath_dynamics::uncertain::UncertainError;

#[test]
fn shared_measured_goes_into_a_u_function() {
    let plain = rayleigh_ratio(0.5_f64, 0.002, 10.0).unwrap();
    let a = Measured::new(0.5_f64, 0.01).unwrap();
    let u = rayleigh_ratio_u(a, Measured::exact(0.002), Measured::exact(10.0)).unwrap();
    assert_eq!(u.value.to_bits(), plain.to_bits());
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 4).unwrap()).unwrap();
    assert_eq!(m.value(), 0.25);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn shared_error_text_is_unchanged() {
    let e: UncertainError<f64> = Measured::new(1.0_f64, -1.0).unwrap_err().into();
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
