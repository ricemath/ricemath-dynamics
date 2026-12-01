//! Modal time-history replays (routes O and X) and independent route P properties.
#![cfg(test)]

use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
use ricemath_dynamics::{Error, Float, Sdof, piecewise_exact, piecewise_peak};

const F64_ROWS: &str = include_str!("data/modal_history.tsv");
const F32_ROWS: &str = include_str!("data/modal_history_f32.tsv");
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

/// Runs one row. `args`: `n, dof, zeta, dt, samples`, then omega2 (n), phi (n n), gamma (n).
/// A case `short_<slice>` passes that slice one value short.
fn run<T: Float>(case: &str, args: &str, name: &str) -> Result<Vec<T>, Error<T>> {
    let a: Vec<f64> = list(args);
    let count = |i: usize| format!("{}", a[i]).parse::<usize>().unwrap();
    let (n, dof, samples) = (count(0), count(1), count(4));
    let v: Vec<T> = a[5..].iter().map(|x| T::from_f64(*x)).collect();
    let m = stored(v.len());
    let (omega2, rest) = v.split_at(m);
    let (phi, gamma) = rest.split_at(m * m);
    let cut = |s: &str, len: usize| len - usize::from(case.strip_prefix("short_") == Some(s));
    let basis = ModalBasis {
        omega2: &omega2[..cut("omega2", m)],
        phi: &phi[..cut("phi", m * m)],
        n,
        gamma: &gamma[..cut("gamma", m)],
    };
    let mut ag: Vec<T> = record(name);
    ag.truncate(samples);
    if case == "nan_ag" {
        ag[1] = T::NAN;
    }
    let mut work = vec![[T::ZERO; 3]; cut("work", samples.max(1))];
    let mut out = vec![T::ZERO; cut("out", samples.max(1))];
    let (zeta, dt) = (T::from_f64(a[2]), T::from_f64(a[3]));
    modal_time_history(basis, zeta, &ag, dt, dof, &mut work, &mut out)?;
    Ok(out)
}

/// The stored mode count `m` of `len = m + m m + m` values.
fn stored(len: usize) -> usize {
    (1..16).find(|m| m * (m + 2) == len).unwrap()
}

/// Replays every row: `(value rows, error rows, route X rows)`.
fn replay<T: Float>(text: &str) -> (usize, usize, usize) {
    let eps = T::EPSILON.to_f64();
    let (mut values, mut errors, mut cross) = (0, 0, 0);
    let mut failures = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!((f.len(), f[0], f[1]), (11, "modal_time_history", "-"));
        let got = run::<T>(f[2], f[3], f[4]);
        if f[6] != "-" {
            errors += 1;
            let want = f[6].strip_prefix("InvalidInput:").unwrap();
            if !matches!(got, Err(Error::InvalidInput { name, .. }) if name == want) {
                failures.push(format!("{}: want {}", f[2], f[6]));
            }
            continue;
        }
        values += 1;
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let y = got.unwrap()[f[5].parse::<usize>().unwrap()].to_f64();
        let (o, bound) = (number(7), number(9) * eps * number(8));
        if (y - o).abs() > bound || y.is_nan() {
            failures.push(format!("{} {}: O got {y:e}, want {o:e}", f[2], f[5]));
        }
        if f[10] != "-" {
            cross += 1;
            if (y - number(10)).abs() > bound + (number(10) - o).abs() {
                failures.push(format!("{} {}: X got {y:e}", f[2], f[5]));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    (values, errors, cross)
}

#[test]
fn replay_all_rows() {
    assert_eq!(replay::<f64>(F64_ROWS), (120, 17, 120));
    assert_eq!(replay::<f32>(F32_ROWS), (120, 17, 120));
}

const OMEGA2: [f64; 2] = [30.0, 210.0];
const PHI: [f64; 4] = [0.6, 1.0, 1.0, -0.6];
const GAMMA: [f64; 2] = [1.2, 0.3];

fn history(ag: &[f64], dof: usize) -> Vec<f64> {
    let basis = ModalBasis {
        omega2: &OMEGA2,
        phi: &PHI,
        n: 2,
        gamma: &GAMMA,
    };
    let mut work = vec![[0.0; 3]; ag.len()];
    let mut out = vec![0.0; ag.len()];
    modal_time_history(basis, 0.02, ag, 0.01, dof, &mut work, &mut out).unwrap();
    out
}

#[test]
fn one_mode_is_the_scaled_sdof_history() {
    let ag: Vec<f64> = record("quake");
    let basis = ModalBasis {
        omega2: &[30.0],
        phi: &[0.5],
        n: 1,
        gamma: &[2.5],
    };
    let mut work = vec![[0.0; 3]; ag.len()];
    let mut out = vec![0.0; ag.len()];
    modal_time_history(basis, 0.05, &ag, 0.01, 0, &mut work, &mut out).unwrap();
    let sys = Sdof::new(30.0_f64.sqrt(), 0.05).unwrap();
    let mut d = vec![[0.0; 3]; ag.len()];
    piecewise_exact(&sys, 0.01, &ag, [0.0, 0.0], &mut d).unwrap();
    for (y, row) in out.iter().zip(&d) {
        assert!((y + 0.5 * 2.5 * row[0]).abs() <= 1e-15 * row[0].abs());
    }
}

#[test]
fn peak_is_below_the_sum_of_modal_peaks() {
    let ag: Vec<f64> = record("quake");
    for dof in 0..2 {
        let peak = history(&ag, dof)
            .iter()
            .fold(0.0_f64, |p, y| p.max(y.abs()));
        let sum: f64 = (0..2)
            .map(|j| {
                let sys = Sdof::new(OMEGA2[j].sqrt(), 0.02).unwrap();
                (PHI[j * 2 + dof] * GAMMA[j]).abs() * piecewise_peak(&sys, 0.01, &ag).unwrap()
            })
            .sum();
        assert!(peak > 0.0 && peak <= sum * (1.0 + 1e-12));
    }
}

#[test]
fn result_is_linear_in_the_record() {
    let a: Vec<f64> = record("quake");
    let mut b: Vec<f64> = record("sine");
    b.resize(a.len(), 0.0);
    let both: Vec<f64> = a.iter().zip(&b).map(|(x, y)| 3.0 * x - y).collect();
    let (ya, yb, y) = (history(&a, 1), history(&b, 1), history(&both, 1));
    let scale = y.iter().fold(0.0_f64, |p, v| p.max(v.abs()));
    for ((u, v), w) in ya.iter().zip(&yb).zip(&y) {
        assert!((3.0 * u - v - w).abs() < 1e-12 * scale);
    }
}
