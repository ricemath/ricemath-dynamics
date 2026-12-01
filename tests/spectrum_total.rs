//! Replay and property tests for relative velocity and total acceleration spectra.

use ricemath_dynamics::Float;
use ricemath_dynamics::spectrum::{response_spectrum, response_spectrum_total};

#[test]
fn includes_fixture_tables() {
    for text in [
        include_str!("data/spectrum_total.tsv"),
        include_str!("data/spectrum_total_f32.tsv"),
    ] {
        assert!(text.contains("response_spectrum_total\t-"));
    }
}

#[test]
fn undamped_total_acceleration_matches_pseudo_acceleration() {
    let ag = [0.0_f64, 0.5, -0.25, 0.75, 0.0];
    let periods = [0.5];
    let mut out = [[0.0; 3]; 1];
    response_spectrum(&ag, 0.01, 0.0, &periods, &mut out).unwrap();
    let mut work = [[0.0; 3]; 5];
    let mut total = [[0.0; 2]; 1];
    response_spectrum_total(&ag, 0.01, 0.0, &periods, &mut work, &mut total).unwrap();
    assert!((total[0][1] - out[0][2]).abs() < 1e-12);
}
