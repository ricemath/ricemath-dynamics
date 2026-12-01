//! Modal time-history oracle replays and superposition properties.
mod common;

use ricemath_dynamics::modal::modal_time_history;
use ricemath_dynamics::piecewise::piecewise_exact;
use ricemath_dynamics::{Error, Float, Sdof};

#[test]
fn one_mode_and_linear_superposition() {
    let ag = [0.0_f64, 1.0, -2.0, 0.5];
    let mut work = [[0.0; 3]; 4];
    let mut out = [0.0; 5];
    out[4] = 123.0;
    modal_time_history(
        &[4.0],
        &[2.0],
        1,
        &[3.0],
        0.05,
        &ag,
        0.1,
        0,
        &mut work,
        &mut out,
    )
    .unwrap();
    for (y, d) in out.iter().zip(work.iter()) {
        assert!((y + 6.0 * d[0]).abs() < 1e-14);
    }
    assert_eq!(out[4].to_bits(), 123.0_f64.to_bits());
}
