//! Given finite matrix inputs, when damping helpers run, then O, X and P checks pass.
mod common;
use ricemath_dynamics::damping::{
    modal_damping_matrix as modal, modal_damping_ratios as ratios,
    rayleigh_damping_matrix as rayleigh, rayleigh_ratio,
};
use ricemath_dynamics::{Error, Float, modes, modes_work_len};
type ResultOf<T> = Result<(), Error<T>>;
fn call<T: Float>(name: &str, a: &[Vec<T>], n: usize, w: &mut [T], c: &mut [T]) -> ResultOf<T> {
    match name {
        "rayleigh_damping_matrix" | "rayleigh" => rayleigh(a[0][0], a[0][1], &a[1], &a[2], n, c),
        "modal_damping_matrix" | "modal" => modal(&a[1], &a[3], &a[4], &a[5], n, w, c),
        _ => ratios(&a[6], &a[3], &a[4], n, c),
    }
}
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let n: usize = f[2].parse().unwrap();
        let parse = |s: &str| T::from_f64(s.parse().unwrap());
        let a: Vec<Vec<T>> = f[3]
            .split(';')
            .map(|s| s.split(',').map(parse).collect())
            .collect();
        let (mut out, mut work) = (vec![T::ZERO; n * n + 1], vec![T::ZERO; n * n + 1]);
        let result = call(f[0], &a, n, &mut work, &mut out);
        rows += 1;
        if let Some(name) = f[6].strip_prefix("InvalidInput:") {
            assert!(matches!(result, Err(Error::InvalidInput {name: got, ..}) if got == name));
            continue;
        }
        result.unwrap();
        let i: usize = f[5].parse().unwrap();
        let nums: Vec<f64> = f[7..].iter().map(|s| s.parse().unwrap()).collect();
        let (o, scale, k, x) = (nums[0], nums[1], nums[2], nums[3]);
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(k >= 16.0 && k.log2().fract() == 0.0 && scale > 0.0);
        assert!((out[i].to_f64() - o).abs() <= bound, "{line}");
        assert!((out[i].to_f64() - x).abs() <= bound + (x - o).abs());
        assert_eq!(*out.last().unwrap(), T::ZERO);
        assert_eq!(*work.last().unwrap(), T::ZERO);
        if f[0] == "modal_damping_matrix" {
            for i in 0..n {
                for j in 0..n {
                    assert_eq!(out[i * n + j], out[j * n + i]);
                }
            }
            let mut z = vec![T::ZERO; n];
            ratios(&out, &a[3], &a[4], n, &mut z).unwrap();
            for (got, want) in z.iter().zip(&a[5]) {
                assert!((*got - *want).abs() <= T::from_f64(64.0) * T::EPSILON);
            }
            if n == 1 {
                let scalar = T::TWO * a[5][0] * a[4][0].sqrt() * a[1][0];
                assert!((out[0] - scalar).abs().to_f64() <= bound);
            }
            let mut p = vec![T::ZERO; n * n];
            let mut w = vec![T::ZERO; n];
            let mut scratch = vec![T::ZERO; modes_work_len(n)];
            modes(&a[2], &a[1], n, &mut w, &mut p, &mut scratch).unwrap();
            rayleigh(a[0][0], a[0][1], &a[1], &a[2], n, &mut out).unwrap();
            ratios(&out, &p, &w, n, &mut z).unwrap();
            for (got, w) in z.iter().zip(w) {
                let want = rayleigh_ratio(a[0][0], a[0][1], w.sqrt()).unwrap();
                assert!((*got - want).abs() <= T::from_f64(64.0) * T::EPSILON);
            }
        }
    }
    assert_eq!(rows, 15);
}
#[test]
fn oracle_rows_and_properties() {
    replay::<f64>(include_str!("data/damping_matrix.tsv"));
    replay::<f32>(include_str!("data/damping_matrix_f32.tsv"));
    common::replay::<f64, _>("rayleigh_ratio", "-", |c| {
        Ok(vec![rayleigh_ratio(c.arg(0), c.arg(1), c.arg(2))?])
    });
}
#[test]
fn errors_and_argument_order_preserve_buffers() {
    for (name, checks) in [
        ("rayleigh", vec![(1, "m"), (2, "k")]),
        (
            "modal",
            vec![(1, "m"), (3, "phi"), (4, "omega2"), (5, "zeta")],
        ),
        ("ratios", vec![(6, "c"), (3, "phi"), (4, "omega2")]),
    ] {
        for (index, expected) in checks {
            for bad in [
                vec![],
                vec![f64::NAN],
                vec![f64::INFINITY],
                vec![-1.0],
                vec![0.0],
            ] {
                if (index != 4 && index != 5 && bad.first().is_some_and(|x| *x <= 0.0))
                    || (index == 5 && bad == [0.0])
                {
                    continue;
                }
                let mut a = vec![vec![1.0, 1.0]; 7];
                a[index] = bad;
                let (mut w, mut c) = ([123.0], [123.0]);
                assert!(
                    matches!(call(name, &a, 1, &mut w, &mut c), Err(Error::InvalidInput {name: got, ..}) if got == expected)
                );
                assert_eq!((w, c), ([123.0], [123.0]));
            }
        }
    }
}
#[test]
fn scalar_errors_and_short_outputs() {
    let mut out = [123.0];
    for (a, b, name) in [(f64::NAN, f64::NAN, "a0"), (0.0, f64::INFINITY, "a1")] {
        assert!(
            matches!(rayleigh(a,b,&[],&[],1,&mut out), Err(Error::InvalidInput {name: got,..}) if got == name)
        );
    }
    assert!(rayleigh(0.0, 0.0, &[1.0], &[1.0], usize::MAX, &mut out).is_err());
    assert!(modal(&[1.0], &[1.0], &[1.0], &[0.0], 1, &mut [], &mut out).is_err());
    assert!(modal(&[1.0], &[1.0], &[1.0], &[0.0], 1, &mut out, &mut []).is_err());
    assert!(ratios(&[1.0], &[1.0], &[1.0], 1, &mut []).is_err());
    assert!(rayleigh(0.0, 0.0, &[1.0], &[1.0], 1, &mut []).is_err());
    assert_eq!(out, [123.0]);
}
