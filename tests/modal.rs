//! Modal fixture replays (routes O and X) and independent route P properties.

mod common;

use common::Case;
use ricemath_dynamics::modal::{cqc, cqc_correlation, participation, srss};
use ricemath_dynamics::{Error, Float};

fn part<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let n = c.count(0);
    let a = c.args::<T>(1);
    let (m, rest) = a.split_at(n * n);
    let (phi, iota) = rest.split_at(n);
    Ok(participation(m, n, phi, iota)?.to_vec())
}

fn root_sum<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![srss(&c.args::<T>(0))?])
}

fn correlation<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![cqc_correlation(c.arg(0), c.arg(1))?])
}

fn combination<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let n = c.count(1);
    let a = c.args::<T>(2);
    let (r, omega) = a.split_at(n);
    Ok(vec![cqc(r, omega, c.arg(0))?])
}

#[test]
fn replay_all_modal_rows() {
    type Replay<T> = fn(&Case) -> Result<Vec<T>, Error<T>>;
    type ReplayCase = (&'static str, Replay<f64>, Replay<f32>, usize, usize);
    let cases: [ReplayCase; 4] = [
        ("participation", part::<f64>, part::<f32>, 24, 2),
        ("srss", root_sum::<f64>, root_sum::<f32>, 8, 2),
        (
            "cqc_correlation",
            correlation::<f64>,
            correlation::<f32>,
            20,
            2,
        ),
        ("cqc", combination::<f64>, combination::<f32>, 7, 3),
    ];
    for (name, f64_fn, f32_fn, rows, errors) in cases {
        let a = common::replay::<f64, _>(name, "-", f64_fn);
        let b = common::replay::<f32, _>(name, "-", f32_fn);
        assert_eq!((a.rows, a.error_rows), (rows, errors));
        assert_eq!((b.rows, b.error_rows), (rows, errors));
    }
}

#[test]
fn effective_masses_sum_to_total_mass() {
    let row = include_str!("fixtures/cases.tsv")
        .lines()
        .find(|l| l.starts_with("modes\t-\tshear3\t"))
        .unwrap();
    let args: Vec<f64> = row
        .split('\t')
        .nth(3)
        .unwrap()
        .split(',')
        .map(|v| v.parse().unwrap())
        .collect();
    let (k, m) = (&args[1..10], &args[10..19]);
    let mut a = [[0.0; 3]; 3];
    let mut v = [[0.0; 3]; 3];
    for i in 0..3 {
        v[i][i] = 1.0;
        for j in 0..3 {
            a[i][j] = k[3 * i + j] / (m[4 * i] * m[4 * j]).sqrt();
        }
    }
    // Independent symmetric Jacobi rotations compute modes from the fixture matrices.
    for _ in 0..12 {
        for p in 0..3 {
            for q in p + 1..3 {
                let angle = 0.5 * (2.0 * a[p][q]).atan2(a[q][q] - a[p][p]);
                let (s, c) = angle.sin_cos();
                for row in &mut a {
                    let (x, y) = (row[p], row[q]);
                    row[p] = c * x - s * y;
                    row[q] = s * x + c * y;
                }
                let (ap, aq) = (a[p], a[q]);
                for j in 0..3 {
                    a[p][j] = c * ap[j] - s * aq[j];
                    a[q][j] = s * ap[j] + c * aq[j];
                }
                for row in &mut v {
                    let (x, y) = (row[p], row[q]);
                    row[p] = c * x - s * y;
                    row[q] = s * x + c * y;
                }
            }
        }
    }
    let sum: f64 = (0..3)
        .map(|j| {
            let phi: Vec<f64> = (0..3).map(|i| v[i][j] / m[4 * i].sqrt()).collect();
            participation(m, 3, &phi, &[1.0; 3]).unwrap()[1]
        })
        .sum();
    let total: f64 = m.iter().sum();
    assert!((sum - total).abs() < 1e-9 * total);
}

#[test]
fn correlation_identity_and_reciprocity() {
    for zeta in [0.02, 0.2] {
        assert_eq!(
            cqc_correlation(1.0_f64, zeta).unwrap().to_bits(),
            1.0_f64.to_bits()
        );
        for beta in [0.01, 0.5, 0.99, 2.0, 10.0] {
            let a = cqc_correlation(beta, zeta).unwrap();
            let b = cqc_correlation(1.0 / beta, zeta).unwrap();
            assert!((a - b).abs() < 1e-14);
        }
    }
}

#[test]
fn separated_modes_and_scaled_responses() {
    let r = [3.0_f64, -4.0];
    let root = srss(&r).unwrap();
    assert!((cqc(&r, &[1.0, 10.0], 0.02).unwrap() - root).abs() < 1e-3);
    assert!(srss(&[1e20_f32, 1e20]).unwrap().is_finite());
    assert!(
        cqc(&[1e20_f32, 1e20], &[1.0, 2.0], 0.05)
            .unwrap()
            .is_finite()
    );
    assert!(srss(&[1e-25_f32, 1e-25]).unwrap() > 0.0);
    assert_eq!(srss(&[0.0_f64; 2]).unwrap().to_bits(), 0);
    assert_eq!(cqc(&[0.0_f64; 2], &[1.0, 2.0], 0.05).unwrap().to_bits(), 0);
    assert_eq!(cqc(&[1.0_f64, -1.0], &[2.0; 2], 0.05).unwrap().to_bits(), 0);
}

fn invalid<T: Float>(result: Result<T, Error<f64>>, want: &str) {
    assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == want));
}

#[test]
fn input_errors_and_validation_order() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        invalid(srss(&[bad]), "r");
        invalid(cqc(&[bad], &[0.0], 0.0), "r");
        invalid(cqc_correlation(bad, 0.0), "beta");
        invalid(cqc_correlation(1.0, bad), "zeta");
        invalid(cqc(&[0.0], &[bad], 0.0), "omega");
        invalid(participation(&[bad], 1, &[0.0], &[0.0]).map(|x| x[0]), "m");
        invalid(
            participation(&[1.0], 1, &[bad], &[0.0]).map(|x| x[0]),
            "phi",
        );
        invalid(
            participation(&[1.0], 1, &[1.0], &[bad]).map(|x| x[0]),
            "iota",
        );
    }
    invalid(participation(&[], 0, &[], &[]).map(|x| x[0]), "n");
    invalid(participation(&[], usize::MAX, &[], &[]).map(|x| x[0]), "m");
    invalid(participation(&[], 1, &[], &[]).map(|x| x[0]), "m");
    invalid(participation(&[1.0], 1, &[], &[]).map(|x| x[0]), "phi");
    invalid(participation(&[1.0], 1, &[1.0], &[]).map(|x| x[0]), "iota");
    invalid(
        participation(&[-1.0], 1, &[1.0], &[1.0]).map(|x| x[0]),
        "phi",
    );
    invalid(srss::<f64>(&[]), "r");
    invalid(cqc(&[0.0], &[], 0.0), "omega");
    invalid(cqc(&[0.0], &[1.0, 2.0], 0.0), "omega");
    for bad in [0.0, -1.0] {
        invalid(cqc_correlation(bad, 0.0), "beta");
        invalid(cqc_correlation(1.0, bad), "zeta");
        invalid(cqc(&[0.0], &[bad], 0.0), "omega");
        invalid(cqc(&[0.0], &[1.0], bad), "zeta");
    }
}
