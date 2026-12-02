//! MDOF Newmark oracle/error replays, scalar equivalence, energy and modal properties.
mod common;
use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof, newmark_mdof_work_len};
use ricemath_dynamics::{Error, Float, Sdof, newmark};
fn compute<T: Float>(inputs: [&[T]; 6], dt: T, sizes: [usize; 3]) -> Result<Vec<T>, Error<T>> {
    let [m, c, k, u, v, p] = inputs;
    let [n, w, o] = sizes;
    let (mut work, mut out) = (vec![T::ZERO; w], vec![T::ONE; o]);
    let (s, init, w, o) = (MdofMatrices { m, c, k }, [u, v], &mut work, &mut out);
    let result = newmark_mdof(s, n, dt, p, init, w, o);
    assert!(result.is_ok() || out.iter().all(|&x| x == T::ONE));
    result.map(|()| out)
}
#[test]
fn oracle_rows_and_errors() {
    fn replay<T: Float>(text: &str) {
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<_> = line.split('\t').collect();
            let a: Vec<T> = f[3]
                .split(',')
                .map(|s| T::from_f64(s.parse().unwrap()))
                .collect();
            let count = |i: usize| a[i].to_f64().to_string().parse().unwrap_or(usize::MAX);
            let mut input = &a[10..];
            let [m, c, k, u, v, p] = core::array::from_fn(|i| {
                let (head, tail) = input.split_at(count(i + 4));
                input = tail;
                head
            });
            let got = compute([m, c, k, u, v, p], a[1], [count(0), count(2), count(3)]);
            if f[6] == "-" {
                let number = |i: usize| f[i].parse::<f64>().unwrap();
                let y = got.unwrap()[f[5].parse::<usize>().unwrap()].to_f64();
                let (o, bound) = (number(7), number(9) * T::EPSILON.to_f64() * number(8));
                assert!((y - o).abs() <= bound, "{} {} {y} {o} {bound}", f[2], f[5]);
                assert!((y - number(10)).abs() <= bound + 0.001 * number(8));
            } else {
                let (kind, value) = f[6].split_once(':').unwrap();
                assert!(match got.unwrap_err() {
                    Error::InvalidInput { name, .. } => kind == "InvalidInput" && name == value,
                    Error::NotPositiveDefinite { column } =>
                        kind == "NotPositiveDefinite" && column == value.parse::<usize>().unwrap(),
                    other => panic!("unexpected {other:?}"),
                });
            }
        }
    }
    replay::<f64>(include_str!("data/newmark_mdof.tsv"));
    replay::<f32>(include_str!("data/newmark_mdof_f32.tsv"));
}
#[test]
fn scalar_equivalence() {
    fn run<T: Float>(c: &common::Case) -> Result<Vec<T>, Error<T>> {
        let sys = Sdof::new(c.arg(0), c.arg(1))?;
        let p = c.record(c.count(7));
        let mut scalar = vec![[T::ZERO; 3]; p.len() - usize::from(c.short())];
        let (f, g, b, dt, init) = (newmark, c.arg(2), c.arg(3), c.arg(4), [c.arg(5), c.arg(6)]);
        f(&sys, g, b, dt, &p, init, &mut scalar)?;
        let (m, d, k) = (T::ONE, T::TWO * sys.zeta * sys.omega, sys.omega * sys.omega);
        let (u, v) = (init[0], init[1]);
        let inputs = [&[m][..], &[d], &[k], &[u], &[v], &p];
        let out = compute(inputs, dt, [1, 4, 3 * p.len()])?;
        let scales: [f64; 3] = core::array::from_fn(|j| {
            scalar
                .iter()
                .map(|row| row[j].to_f64().abs())
                .fold(1.0_f64, f64::max)
        });
        for (i, (x, y)) in out.iter().zip(scalar.iter().flatten()).enumerate() {
            let bound = 1e-7_f64.max(4096.0 * T::EPSILON.to_f64()) * scales[i % 3];
            assert!(
                (x.to_f64() - y.to_f64()).abs() < bound,
                "component {}: {} {} bound {bound}",
                i % 3,
                x.to_f64(),
                y.to_f64()
            );
        }
        if sys.zeta == T::ZERO && p.iter().all(|&x| x == T::ZERO) {
            let energy = |r: &[T]| (k * r[0] * r[0] + r[1] * r[1]).to_f64();
            for row in out.chunks_exact(3) {
                assert!(
                    (energy(row) - energy(&out)).abs()
                        < 4096.0 * T::EPSILON.to_f64() * energy(&out)
                );
            }
        }
        Ok(scalar.into_iter().flatten().collect())
    }
    common::replay::<f64, _>("newmark", "average", run::<f64>);
    common::replay::<f32, _>("newmark", "average", run::<f32>);
}
#[test]
fn rayleigh_modal_history() {
    use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
    let ag: Vec<f64> = (0..200).map(|i| (f64::from(i) * 0.003).sin()).collect();
    let p: Vec<_> = ag.iter().flat_map(|x| [-x; 2]).collect();
    let m = &[1.0, 0.0, 0.0, 1.0][..];
    let (c, k, zero) = (
        &[0.08, 0.0, 0.0, 0.16][..],
        &[4.0, 0.0, 0.0, 16.0][..],
        &[0.0; 2][..],
    );
    let inputs = [m, c, k, zero, zero, &p];
    let sizes = [2, newmark_mdof_work_len(2), 3 * p.len() + 1];
    let out = compute(inputs, 0.001, sizes).unwrap();
    assert_eq!(out.last(), Some(&1.0));
    for dof in 0..2 {
        let mut modal = vec![0.0; ag.len()];
        let basis = ModalBasis {
            omega2: &[4.0, 16.0],
            phi: m,
            n: 2,
            gamma: &[1.0; 2],
        };
        let (f, mut w) = (modal_time_history, vec![[0.0; 3]; ag.len()]);
        f(basis, 0.02, &ag, 0.001, dof, &mut w, &mut modal).unwrap();
        for (row, value) in out.chunks_exact(6).zip(modal) {
            assert!((row[dof] - value).abs() < 1e-7);
        }
    }
}

#[test]
fn coupled_undamped_energy() {
    fn run<T: Float>() {
        let convert = |values: &[f64]| values.iter().copied().map(T::from_f64).collect::<Vec<_>>();
        let m = convert(&[2.0, 0.5, 0.5, 1.0]);
        let k = convert(&[6.0, -2.0, -2.0, 4.0]);
        let zero = convert(&[0.0; 4]);
        let u = convert(&[0.5, -0.25]);
        let v = convert(&[-0.125, 0.25]);
        let p = vec![T::ZERO; 400];
        let out = compute(
            [&m, &zero, &k, &u, &v, &p],
            T::from_f64(0.02),
            [2, 12, 1200],
        )
        .unwrap();
        let energy = |row: &[T]| {
            let quadratic = |a: &[T], x: &[T]| {
                (0..2)
                    .flat_map(|i| (0..2).map(move |j| a[2 * i + j] * x[i] * x[j]))
                    .fold(T::ZERO, |sum, value| sum + value)
                    .to_f64()
            };
            quadratic(&k, row) + quadratic(&m, &row[2..])
        };
        let initial = energy(&out);
        for row in out.chunks_exact(6) {
            assert!((energy(row) - initial).abs() <= 4096.0 * T::EPSILON.to_f64() * initial);
        }
    }
    run::<f64>();
    run::<f32>();
}

#[test]
fn one_sample_and_work_tails() {
    let matrices = MdofMatrices {
        m: &[2.0],
        c: &[0.5],
        k: &[4.0],
    };
    let mut work = [123.0; 6];
    let mut out = [123.0; 5];
    newmark_mdof(
        matrices,
        1,
        0.1,
        &[6.0],
        [&[1.0], &[2.0]],
        &mut work,
        &mut out,
    )
    .unwrap();
    assert_eq!(&out[..2], &[1.0, 2.0]);
    assert!((out[2] - 0.5_f64).abs() <= f64::EPSILON);
    assert_eq!(&out[3..], &[123.0; 2]);
    assert_eq!(&work[4..], &[123.0; 2]);
    assert_eq!(newmark_mdof_work_len(0), 0);
    assert_eq!(newmark_mdof_work_len(usize::MAX), usize::MAX);
}

#[test]
fn validation_order_and_first_pivots() {
    let good = &[1.0][..];
    let bad = &[f64::NAN][..];
    let empty = &[][..];
    for (inputs, dt, sizes, name) in [
        ([bad, bad, bad, bad, bad, bad], 0.0, [1, 0, 0], "m"),
        ([good, bad, bad, bad, bad, bad], 0.0, [1, 0, 0], "c"),
        ([good, good, bad, bad, bad, bad], 0.0, [1, 0, 0], "k"),
        ([good, good, good, bad, bad, bad], 0.0, [1, 0, 0], "dt"),
        ([good, good, good, bad, bad, bad], 0.1, [1, 0, 0], "p"),
        ([good, good, good, bad, bad, good], 0.1, [1, 0, 0], "u0"),
        ([good, good, good, good, bad, good], 0.1, [1, 0, 0], "v0"),
        ([good; 6], 0.1, [1, 0, 0], "work"),
        ([good; 6], 0.1, [1, 4, 0], "out"),
        ([empty; 6], 0.1, [0, 0, 0], "n"),
        ([empty; 6], 0.1, [usize::MAX, 0, 0], "n"),
    ] {
        assert!(
            matches!(compute(inputs, dt, sizes), Err(Error::InvalidInput { name: got, .. }) if got == name)
        );
    }
    for inputs in [
        [&[-1.0][..], good, good, good, good, good],
        [good, &[0.0][..], &[-5.0][..], good, good, good],
    ] {
        assert!(matches!(
            compute(inputs, 1.0, [1, 4, 3]),
            Err(Error::NotPositiveDefinite { column: 0 })
        ));
    }
}
