//! A pulse response with measured inputs: the plain call first, then the uncertain call.

use ricemath_dynamics::pulse::{rectangular_pulse_response, rectangular_pulse_response_u};
use ricemath_dynamics::uncertain::Measured;
use ricemath_dynamics::Sdof;

fn main() {
    let sys = Sdof::new(6.0_f64, 0.05).unwrap();
    println!("{:?}", rectangular_pulse_response(&sys, 1.0, 0.5).unwrap());
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = rectangular_pulse_response_u(m(6.0, 0.1), m(0.05, 0.005), m(1.0, 0.01), m(0.5, 0.01));
    println!("{:?}", r.unwrap());
}
