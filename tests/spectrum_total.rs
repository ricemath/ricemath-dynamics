//! Replay and property tests for relative velocity and total acceleration spectra.

mod common;

use ricemath_dynamics::spectrum::{response_spectrum, response_spectrum_total};
use ricemath_dynamics::{Error, Float, Sdof};

/// Given both generated tables, when replayed, every component must meet its own bound.
#[test]
fn oracle_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/spectrum_total.tsv"));
    replay::<f32>(include_str!("data/spectrum_total_f32.tsv"));
    common::replay::<f64, _>("sdof", "period", |c| {
        let sys = Sdof::from_period(c.arg(0), c.arg(1))?;
        Ok(vec![sys.omega, sys.zeta])
    });
}

fn replay<T: Float>(text: &str) {
    let mut count = 0;
    for line in text
        .lines()
        .filter(|s| s.starts_with("response_spectrum_total\t"))
    {
        let c: Vec<_> = line.split('\t').collect();
        let args: Vec<T> = c[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let records = include_str!("fixtures/records.tsv");
        let ground: Vec<T> = records
            .lines()
            .find_map(|l| l.strip_prefix(c[4])?.strip_prefix('\t'))
            .unwrap()
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let mut out = [[T::ZERO; 2]; 1];
        let result = response_spectrum_total(
            &ground,
            args[0],
            args[1],
            &[args[2]],
            &mut vec![[T::ZERO; 3]; ground.len()],
            &mut out,
        );
        if let Some(want) = c[6].strip_prefix("InvalidInput:") {
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == want));
        } else {
            result.unwrap();
            let index: usize = c[5].parse().unwrap();
            let (want, scale, k): (f64, f64, f64) = (
                c[7].parse().unwrap(),
                c[8].parse().unwrap(),
                c[9].parse().unwrap(),
            );
            assert!(
                (out[0][index].to_f64() - want).abs() <= k * T::EPSILON.to_f64() * scale,
                "{line}"
            );
        }
        count += 1;
    }
    assert!(count >= 1);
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
    // Same defining identity; the bound scales with the acceleration peak.
    assert!((total[0][1] - out[0][2]).abs() <= 16.0 * f64::EPSILON * out[0][2].abs());
}
