//! Energy history and input energy spectrum: replays (routes O and X) and route P properties.
#![cfg(test)]

use ricemath_dynamics::piecewise::{energy_history, input_energy_spectrum};
use ricemath_dynamics::{Error, Float, Sdof, piecewise_exact};

const F64_ROWS: &str = include_str!("data/energy.tsv");
const F32_ROWS: &str = include_str!("data/energy_f32.tsv");
const RECORDS: &str = include_str!("fixtures/records.tsv");

fn list<T: Float>(field: &str) -> Vec<T> {
    field
        .split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn record<T: Float>(name: &str) -> Vec<T> {
    let values = RECORDS
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix('\t'));
    list(values.unwrap())
}

/// Runs one row and gives the flat result (`4 i + c` for the history, `0, 1` per period).
fn run<T: Float>(function: &str, case: &str, args: &str, name: &str) -> Result<Vec<T>, Error<T>> {
    let a: Vec<T> = list(args);
    let short = usize::from(case == "short_out");
    if function == "energy_history" {
        let n: usize = a[3].to_f64().to_string().parse().unwrap();
        let mut ag: Vec<T> = record(name);
        ag.truncate(n);
        if case == "nan_ag" {
            ag[1] = T::NAN;
        }
        let sys = Sdof::new(a[0], a[1]).unwrap();
        let mut out = vec![[T::ZERO; 4]; n.saturating_sub(short)];
        energy_history(&sys, a[2], &ag, &mut out)?;
        return Ok(out.iter().flatten().copied().collect());
    }
    let n: usize = a[2].to_f64().to_string().parse().unwrap();
    let mut ag: Vec<T> = record(name);
    ag.truncate(n);
    if case == "nan_ag" {
        ag[1] = T::NAN;
    }
    let periods = a.get(3..).unwrap_or(&[]);
    let mut out = vec![[T::ZERO; 2]; periods.len().saturating_sub(short)];
    input_energy_spectrum(&ag, a[1], a[0], periods, &mut out)?;
    Ok(out.iter().flatten().copied().collect())
}

/// Replays every row: `(value rows, error rows, route X rows)`.
fn replay<T: Float>(text: &str) -> (usize, usize, usize) {
    let eps = T::EPSILON.to_f64();
    let (mut values, mut errors, mut cross) = (0, 0, 0);
    let mut failures = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        let got = run::<T>(f[0], f[1], f[2], f[3]);
        if f[5] != "-" {
            errors += 1;
            let want = f[5].strip_prefix("InvalidInput:").unwrap();
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{} {}: want {}", f[0], f[1], f[5]));
            }
            continue;
        }
        values += 1;
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let y = got.unwrap()[f[4].parse::<usize>().unwrap()].to_f64();
        let (o, bound) = (number(6), number(8) * eps * number(7));
        if (y - o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{} {} {}: O got {y:e}, want {o:e}",
                f[0], f[1], f[4]
            ));
        }
        if f[9] != "-" {
            cross += 1;
            if (y - number(9)).abs() > bound + (number(9) - o).abs() {
                failures.push(format!("{} {} {}: X got {y:e}", f[0], f[1], f[4]));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    (values, errors, cross)
}

#[test]
fn replay_all_rows() {
    for (text, name) in [(F64_ROWS, "f64"), (F32_ROWS, "f32")] {
        let (values, errors, cross) = if name == "f64" {
            replay::<f64>(text)
        } else {
            replay::<f32>(text)
        };
        assert!(
            values >= 100 && errors >= 20 && cross >= values / 2,
            "{name}"
        );
    }
}

fn history(zeta: f64, dt: f64, ag: &[f64]) -> Vec<[f64; 4]> {
    let sys = Sdof::new(12.0, zeta).unwrap();
    let mut out = vec![[0.0; 4]; ag.len()];
    energy_history(&sys, dt, ag, &mut out).unwrap();
    out
}

fn balance(rows: &[[f64; 4]]) -> f64 {
    rows.iter()
        .map(|r| (r[3] - (r[0] + r[1] + r[2])).abs())
        .fold(0.0, f64::max)
}

#[test]
fn undamped_has_no_damping_energy_and_row_zero_is_zero() {
    let ag: Vec<f64> = record("quake");
    let rows = history(0.0, 0.01, &ag);
    assert_eq!(rows[0], [0.0; 4]);
    assert!(rows.iter().all(|r| r[1] == 0.0));
    assert!(rows.iter().any(|r| r[3] != 0.0));
}

#[test]
fn balance_error_shrinks_about_four_times_when_dt_halves() {
    // The same smooth record at dt and dt / 2 (a sine of 1.3 Hz, 0.6 s).
    let make = |dt: f64, steps: u32| -> Vec<f64> {
        (0..=steps)
            .map(|i| (2.0 * core::f64::consts::PI * 1.3 * dt * f64::from(i)).sin())
            .collect()
    };
    let coarse = balance(&history(0.05, 0.01, &make(0.01, 60)));
    let fine = balance(&history(0.05, 0.005, &make(0.005, 120)));
    assert!(coarse > 0.0 && fine > 0.0);
    let ratio = coarse / fine;
    assert!((3.0..5.5).contains(&ratio), "ratio {ratio}");
}

#[test]
fn input_energy_is_four_times_for_double_record() {
    let ag: Vec<f64> = record("sine");
    let double: Vec<f64> = ag.iter().map(|a| 2.0 * a).collect();
    let (a, b) = (history(0.02, 0.01, &ag), history(0.02, 0.01, &double));
    for (x, y) in a.iter().zip(&b) {
        assert!((y[3] - 4.0 * x[3]).abs() <= 1e-12 * (1.0 + x[3].abs()));
    }
}

#[test]
fn velocity_and_displacement_match_piecewise_exact() {
    let ag: Vec<f64> = record("quake");
    let sys = Sdof::new(12.0, 0.05).unwrap();
    let load: Vec<f64> = ag.iter().map(|a| -a).collect();
    let mut d = vec![[0.0; 3]; ag.len()];
    piecewise_exact(&sys, 0.01, &load, [0.0, 0.0], &mut d).unwrap();
    let rows = history(0.05, 0.01, &ag);
    for (r, s) in rows.iter().zip(&d) {
        assert_eq!(r[0], s[1] * s[1] / 2.0);
        assert_eq!(r[2], 144.0 * s[0] * s[0] / 2.0);
    }
}

#[test]
fn spectrum_peak_is_the_history_peak_and_velocity_follows() {
    let ag: Vec<f64> = record("quake");
    let mut out = [[0.0; 2]; 1];
    input_energy_spectrum(&ag, 0.01, 0.05, &[0.5], &mut out).unwrap();
    let sys = Sdof::from_period(0.5, 0.05).unwrap();
    let mut rows = vec![[0.0; 4]; ag.len()];
    energy_history(&sys, 0.01, &ag, &mut rows).unwrap();
    let peak = rows.iter().fold(0.0_f64, |p, r| p.max(r[3]));
    assert_eq!(out[0][0], peak);
    assert_eq!(out[0][1], (2.0 * peak).sqrt());
}

#[test]
fn out_is_unchanged_on_an_error() {
    let sys = Sdof::new(12.0, 0.05).unwrap();
    let mut out = [[7.0; 4]; 3];
    assert!(energy_history(&sys, 0.0, &[1.0; 3], &mut out).is_err());
    assert_eq!(out, [[7.0; 4]; 3]);
    let mut spec = [[7.0; 2]; 2];
    assert!(input_energy_spectrum(&[1.0; 3], 0.01, -1.0, &[0.5, 1.0], &mut spec).is_err());
    assert_eq!(spec, [[7.0; 2]; 2]);
}
