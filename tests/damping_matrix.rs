//! Given matrix inputs, when damping helpers run, then oracle values and modal identities hold.
mod common;
use ricemath_dynamics::damping::{
    modal_damping_matrix as modal, modal_damping_ratios as ratios,
    rayleigh_damping_matrix as rayleigh, rayleigh_ratio,
};
use ricemath_dynamics::{Error, Float};
#[test]
fn scalar_and_modal_identities() {
    let mut c = [0.0; 1];
    modal(&[4.0], &[0.5], &[9.0], &[0.05], 1, &mut [0.0], &mut c).unwrap();
    assert!((c[0] - 1.2_f64).abs() < 1e-14);
    let mut z = [0.0];
    ratios(&c, &[0.5], &[9.0], 1, &mut z).unwrap();
    assert!((z[0] - 0.05).abs() < 1e-14);
    rayleigh(0.1, 0.02, &[4.0], &[36.0], 1, &mut c).unwrap();
    ratios(&c, &[0.5], &[9.0], 1, &mut z).unwrap();
    assert!((z[0] - rayleigh_ratio(0.1, 0.02, 3.0).unwrap()).abs() < 1e-14);
}
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[2].parse().unwrap();
        let a: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let mut out = vec![T::ZERO; n * n + 1];
        let mut work = out.clone();
        match f[0] {
            "rayleigh_damping_matrix" => {
                rayleigh(a[0], a[1], &a[2..2 + n * n], &a[2 + n * n..], n, &mut out)
            }
            "modal_damping_matrix" => modal(
                &a[..n * n],
                &a[n * n..2 * n * n],
                &a[2 * n * n..2 * n * n + n],
                &a[2 * n * n + n..],
                n,
                &mut work,
                &mut out,
            ),
            _ => ratios(
                &a[..n * n],
                &a[n * n..2 * n * n],
                &a[2 * n * n..],
                n,
                &mut out,
            ),
        }
        .unwrap();
        let i: usize = f[5].parse().unwrap();
        let o: f64 = f[7].parse().unwrap();
        let scale: f64 = f[8].parse().unwrap();
        let k: f64 = f[9].parse().unwrap();
        let x: f64 = f[10].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!((out[i].to_f64() - o).abs() <= bound, "{line}: {:?}", out[i]);
        assert!((out[i].to_f64() - x).abs() <= bound + (x - o).abs());
        assert_eq!(*out.last().unwrap(), T::ZERO);
        if f[0] == "modal_damping_matrix" {
            for i in 0..n {
                for j in 0..n {
                    assert_eq!(out[i * n + j], out[j * n + i]);
                }
            }
            let mut z = vec![T::ZERO; n];
            ratios(
                &out,
                &a[n * n..2 * n * n],
                &a[2 * n * n..2 * n * n + n],
                n,
                &mut z,
            )
            .unwrap();
            for (got, want) in z.iter().zip(&a[2 * n * n + n..]) {
                assert!((*got - *want).abs() <= T::from_f64(64.0) * T::EPSILON);
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 21);
}
#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/damping_matrix.tsv"));
    replay::<f32>(include_str!("data/damping_matrix_f32.tsv"));
    common::replay::<f64, _>("rayleigh_ratio", "-", |c| {
        Ok(vec![rayleigh_ratio(c.arg(0), c.arg(1), c.arg(2))?])
    });
}
#[test]
fn errors_preserve_buffers() {
    let mut c = [123.0_f64; 4];
    let mut work = c;
    let err = modal(&[1.0], &[1.0], &[0.0], &[-1.0], 1, &mut work, &mut c);
    assert!(matches!(
        err,
        Err(Error::InvalidInput { name: "omega2", .. })
    ));
    assert_eq!(work, [123.0; 4]);
    assert_eq!(c, [123.0; 4]);
    for n in [0, usize::MAX] {
        assert!(matches!(
            rayleigh(f64::NAN, 0.0, &[], &[], n, &mut c),
            Err(Error::InvalidInput { name: "n", .. })
        ));
    }
}
