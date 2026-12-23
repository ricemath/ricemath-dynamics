//! tmp
use ricemath_dynamics::pulse::*;
fn main() {
    let x = [6.0_f64, 0.05, 1.0, 1.0];
    for sd in [[0.0, 0.0, 0.02, 0.02], [0.0, 0.0, 0.0, 0.02], [0.0, 0.0, 0.02, 0.0]] {
        let p = rectangular_pulse_response_propagate(x, sd, None).unwrap();
        println!("{:?} {:?}", p.outputs, p.gradients);
    }
    let sys = ricemath_dynamics::Sdof::new(6.0, 0.05).unwrap();
    for (td, t) in [(1.0, 1.0), (1.0, 1.02), (1.02, 1.0), (0.98, 1.0), (1.0, 0.98)] {
        println!("{td} {t} {:?}", rectangular_pulse_response(&sys, td, t).unwrap());
    }
}
