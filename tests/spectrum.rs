//! Replay and property tests for the elastic response spectrum.

mod common;

use common::Case;
use ricemath_dynamics::spectrum::response_spectrum;
use ricemath_dynamics::{Error, Float};

/// The eight periods of the `response_spectrum` fixture rows (seconds).
const PERIODS: [f64; 8] = [0.02, 0.1, 0.3, 0.5, 1.0, 2.0, 5.0, 10.0];

/// One `response_spectrum` row: `args` = `dt,zeta,n,period`, result `[SD, PSV, PSA]`.
fn spectrum<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let n = c.count(2);
    let ag = c.record::<T>(n);
    let periods = [c.arg::<T>(3)];
    let rows = if c.short() { 0 } else { 1 };
    let mut out = vec![[T::ZERO; 3]; rows];
    response_spectrum(&ag, c.arg(0), c.arg(1), &periods, &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

#[test]
fn response_spectrum_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("response_spectrum", "-", spectrum);
    let b = common::replay::<f32, _>("response_spectrum", "-", spectrum);
    assert_eq!((a.rows, a.error_rows), (53, 5));
    assert_eq!((b.rows, b.error_rows), (53, 5));
}

/// The `quake` record of `tests/fixtures/records.tsv` (generated; not typed here).
fn quake() -> Vec<f64> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/records.tsv");
    let text = std::fs::read_to_string(&path).unwrap();
    for line in text.lines() {
        if let Some(vals) = line.strip_prefix("quake\t") {
            return vals.split(',').map(|s| s.parse::<f64>().unwrap()).collect();
        }
    }
    panic!("records.tsv has no quake row");
}

/// True when `got` is `expect` or the next value above or below it.
fn within_one_rounding(got: f64, expect: f64) -> bool {
    let bits = got.to_bits();
    bits == expect.to_bits()
        || bits == expect.next_up().to_bits()
        || bits == expect.next_down().to_bits()
}

fn within_one_rounding_f32(got: f32, expect: f32) -> bool {
    let bits = got.to_bits();
    bits == expect.to_bits()
        || bits == expect.next_up().to_bits()
        || bits == expect.next_down().to_bits()
}

/// One call with the eight fixture periods matches eight one-period calls, bit for bit.
#[test]
fn several_periods_match_one_period_calls_bit_for_bit() {
    let ag = quake();
    assert_eq!(ag.len(), 600);
    let dt = 0.01_f64;
    for zeta in [0.02_f64, 0.05] {
        let mut together = [[0.0; 3]; PERIODS.len()];
        response_spectrum(&ag, dt, zeta, &PERIODS, &mut together).unwrap();
        for (period, row) in PERIODS.iter().zip(together.iter()) {
            let mut one = [[0.0; 3]; 1];
            response_spectrum(&ag, dt, zeta, &[*period], &mut one).unwrap();
            for (got, want) in row.iter().zip(one[0].iter()) {
                assert_eq!(got.to_bits(), want.to_bits(), "zeta {zeta} period {period}");
            }
            let omega = core::f64::consts::TAU / period;
            let [sd, psv, psa] = *row;
            assert!(
                within_one_rounding(psv, omega * sd),
                "psv {psv} omega*sd {}",
                omega * sd
            );
            assert!(
                within_one_rounding(psa, omega * psv),
                "psa {psa} omega*psv {}",
                omega * psv
            );
        }
    }
    let ag32: Vec<f32> = ag.iter().copied().map(Float::from_f64).collect();
    let periods32: Vec<f32> = PERIODS.iter().copied().map(Float::from_f64).collect();
    let mut together = [[0.0_f32; 3]; 8];
    response_spectrum(&ag32, 0.01, 0.02, &periods32, &mut together).unwrap();
    for (period, row) in periods32.iter().zip(together.iter()) {
        let mut one = [[0.0_f32; 3]; 1];
        response_spectrum(&ag32, 0.01, 0.02, &[*period], &mut one).unwrap();
        for (got, want) in row.iter().zip(one[0].iter()) {
            assert_eq!(got.to_bits(), want.to_bits());
        }
        let omega = core::f32::consts::TAU / period;
        let [sd, psv, psa] = *row;
        assert!(within_one_rounding_f32(psv, omega * sd));
        assert!(within_one_rounding_f32(psa, omega * psv));
    }
}

/// At a very short period, PSA is the peak ground acceleration of `quake`.
#[test]
fn short_period_psa_near_peak_ground_acceleration() {
    let ag = quake();
    let pga = ag.iter().fold(0.0_f64, |peak, v| peak.max(v.abs()));
    let mut out = [[0.0; 3]; 1];
    response_spectrum(&ag, 0.01, 0.05, &[0.001], &mut out).unwrap();
    let psa = out[0][2];
    let rel = (psa - pga).abs() / pga;
    assert!(rel <= 0.02, "psa {psa} pga {pga} relative error {rel}");
}

fn assert_name<T: Float, U: core::fmt::Debug>(result: &Result<U, Error<T>>, name: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name: got, .. }) if *got == name),
        "expected {name}, got {result:?}"
    );
}

fn input_errors<T: Float>() {
    let dt = T::from_f64(0.01);
    let zeta = T::from_f64(0.05);
    let ag = [T::ZERO, T::ONE, -T::ONE];
    let periods = [T::ONE, T::TWO];
    let mut out = [[T::ZERO; 3]; 2];

    assert_name(&response_spectrum(&[], dt, zeta, &periods, &mut out), "ag");
    assert_name(
        &response_spectrum(&[T::ONE, T::NAN], dt, zeta, &periods, &mut out),
        "ag",
    );
    assert_name(
        &response_spectrum(&[T::INFINITY, T::ONE], dt, zeta, &periods, &mut out),
        "ag",
    );
    // An empty record is reported before a bad step, damping ratio or period list.
    assert_name(
        &response_spectrum(&[], T::ZERO, -T::ONE, &[], &mut []),
        "ag",
    );

    for bad in [T::ZERO, -T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert_name(&response_spectrum(&ag, bad, zeta, &periods, &mut out), "dt");
    }
    assert_name(
        &response_spectrum(&ag, T::NAN, -T::ONE, &[T::ZERO], &mut []),
        "dt",
    );

    for bad in [-T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert_name(&response_spectrum(&ag, dt, bad, &periods, &mut out), "zeta");
    }
    assert_name(
        &response_spectrum(&ag, dt, -T::ONE, &[T::ZERO], &mut out),
        "zeta",
    );

    assert_name(&response_spectrum(&ag, dt, zeta, &[], &mut out), "periods");
    for bad in [T::ZERO, -T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert_name(
            &response_spectrum(&ag, dt, zeta, &[bad], &mut out),
            "periods",
        );
    }
    assert_name(
        &response_spectrum(&ag, dt, zeta, &[T::ONE, T::NAN], &mut out),
        "periods",
    );
    // A bad period is reported before a short output.
    assert_name(
        &response_spectrum(&ag, dt, zeta, &[T::ZERO], &mut []),
        "periods",
    );

    assert_name(
        &response_spectrum(&ag, dt, zeta, &periods, &mut [[T::ZERO; 3]; 1]),
        "out",
    );
    assert_name(&response_spectrum(&ag, dt, zeta, &periods, &mut []), "out");
}

#[test]
fn input_errors_name_ag_dt_zeta_periods_and_out() {
    input_errors::<f64>();
    input_errors::<f32>();
}

/// One sample stays at rest, a zero record stays at rest, and a spare row is not written.
#[test]
fn rest_records_and_spare_row() {
    let mut out = [[1.0_f64; 3]; 2];
    response_spectrum(&[3.5], 0.02, 0.0, &[0.5], &mut out).unwrap();
    for value in out[0] {
        assert_eq!(value.to_bits(), 0.0_f64.to_bits());
    }
    for value in out[1] {
        assert_eq!(value.to_bits(), 1.0_f64.to_bits());
    }
    let mut zeros = [[1.0_f64; 3]; 1];
    response_spectrum(&[0.0, 0.0, 0.0], 0.01, 0.2, &[2.0], &mut zeros).unwrap();
    for value in zeros[0] {
        assert_eq!(value.to_bits(), 0.0_f64.to_bits());
    }
}

/// The peak of `|u|` does not change when the ground acceleration changes sign.
#[test]
fn negated_record_matches_bit_for_bit() {
    let ag = [0.0_f64, 0.4, -1.2, 0.8, -0.3, 0.2];
    let neg: Vec<f64> = ag.iter().map(|v| -v).collect();
    let periods = [0.2_f64, 1.5];
    let mut left = [[0.0; 3]; 2];
    let mut right = [[0.0; 3]; 2];
    response_spectrum(&ag, 0.01, 0.05, &periods, &mut left).unwrap();
    response_spectrum(&neg, 0.01, 0.05, &periods, &mut right).unwrap();
    for (a, b) in left.iter().zip(right.iter()) {
        for (x, y) in a.iter().zip(b.iter()) {
            assert_eq!(x.to_bits(), y.to_bits());
        }
    }
}
