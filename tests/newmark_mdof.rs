//! MDOF Newmark oracle/error replays, scalar equivalence, energy and modal properties.
mod common;
use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof, newmark_mdof_work_len};
use ricemath_dynamics::{Error, Float, Sdof, newmark};
fn compute<T: Float>(
    s: MdofMatrices<'_, T>,
    n: usize,
    dt: T,
    p: &[T],
    init: [&[T]; 2],
    sizes: [usize; 2],
) -> Result<Vec<T>, Error<T>> {
    let (mut work, mut out) = (vec![T::ZERO; sizes[0]], vec![T::ONE; sizes[1]]);
    let result = newmark_mdof(s, n, dt, p, init, &mut work, &mut out);
    if result.is_err() {
        assert!(out.iter().all(|&x| x == T::ONE));
    }
    result.map(|()| out)
}
#[test]
fn oracle_rows_and_errors() {
    fn replay<T: Float>(text: &str) {
        let mut counts = [0; 2];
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
            let got = compute(
                MdofMatrices { m, c, k },
                count(0),
                a[1],
                p,
                [u, v],
                [count(2), count(3)],
            );
            if f[6] == "-" {
                counts[0] += 1;
                let number = |i: usize| f[i].parse::<f64>().unwrap();
                let y = got.unwrap()[f[5].parse::<usize>().unwrap()].to_f64();
                let (o, bound) = (number(7), number(9) * T::EPSILON.to_f64() * number(8));
                assert!((y - o).abs() <= bound, "{} {} {y} {o} {bound}", f[2], f[5]);
                assert!((y - number(10)).abs() <= bound + (number(10) - o).abs());
            } else {
                counts[1] += 1;
                let error = match got.unwrap_err() {
                    Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
                    Error::NotPositiveDefinite { column } => {
                        format!("NotPositiveDefinite:{column}")
                    }
                    other => panic!("unexpected {other:?}"),
                };
                assert_eq!(error, f[6], "{}", f[2]);
            }
        }
        assert_eq!(counts, [396, 20]);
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
        let step = newmark;
        let (g, b, dt, init) = (c.arg(2), c.arg(3), c.arg(4), [c.arg(5), c.arg(6)]);
        step(&sys, g, b, dt, &p, init, &mut scalar)?;
        let (m, c, k) = (
            [T::ONE],
            [T::TWO * sys.zeta * sys.omega],
            [sys.omega * sys.omega],
        );
        let s = MdofMatrices {
            m: &m,
            c: &c,
            k: &k,
        };
        let out = compute(s, 1, dt, &p, [&init[..1], &init[1..]], [4, 3 * p.len()])?;
        for (x, y) in out.iter().zip(scalar.iter().flatten()) {
            assert!((x.to_f64() - y.to_f64()).abs() < 1e-7 * (1.0 + y.to_f64().abs()));
        }
        Ok(scalar.into_iter().flatten().collect())
    }
    common::replay::<f64, _>("newmark", "average", run::<f64>);
}
#[test]
fn energy_and_rayleigh_modal_history() {
    use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
    let ag: Vec<f64> = (0..200).map(|i| (f64::from(i) * 0.003).sin()).collect();
    for damped in [false, true] {
        let c = [0.08 * f64::from(damped), 0.0, 0.0, 0.16 * f64::from(damped)];
        let p: Vec<_> = ag
            .iter()
            .flat_map(|x| if damped { [-x, -x] } else { [0.0; 2] })
            .collect();
        let init = if damped { [0.0; 2] } else { [0.2, -0.1] };
        let m = &[1.0, 0.0, 0.0, 1.0][..];
        let k = &[4.0, 0.0, 0.0, 16.0][..];
        let s = MdofMatrices { m, c: &c, k };
        let out = compute(
            s,
            2,
            0.001,
            &p,
            [&init, &[0.0; 2]],
            [newmark_mdof_work_len(2), 3 * p.len() + 1],
        )
        .unwrap();
        assert_eq!(out.last(), Some(&1.0));
        if damped {
            for dof in 0..2 {
                let mut modal = vec![0.0; ag.len()];
                let basis = ModalBasis {
                    omega2: &[4.0, 16.0],
                    phi: &[1.0, 0.0, 0.0, 1.0],
                    n: 2,
                    gamma: &[1.0; 2],
                };
                let (f, mut w, o) = (modal_time_history, vec![[0.0; 3]; ag.len()], &mut modal);
                f(basis, 0.02, &ag, 0.001, dof, &mut w, o).unwrap();
                for (row, value) in out.chunks_exact(6).zip(modal) {
                    assert!((row[dof] - value).abs() < 1e-7);
                }
            }
        } else {
            for row in out.chunks_exact(6) {
                let energy =
                    4.0 * row[0].powi(2) + 16.0 * row[1].powi(2) + row[2].powi(2) + row[3].powi(2);
                assert!((energy - 0.32).abs() < 1e-10);
            }
        }
    }
}
