//! MDOF Newmark oracle/error replays, scalar equivalence, energy and modal properties.
mod common;
use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof, newmark_mdof_work_len};
use ricemath_dynamics::{Error, Float, Sdof, newmark};

fn compute<T: Float>(a: &[T], n: usize, dt: T, parts: &[usize]) -> Result<Vec<T>, Error<T>> {
    let mut input = a;
    let mut take = |len| {
        let (head, tail) = input.split_at(len);
        input = tail;
        head
    };
    let (m, c, k, u, v, p) = (
        take(parts[2]),
        take(parts[3]),
        take(parts[4]),
        take(parts[5]),
        take(parts[6]),
        take(parts[7]),
    );
    let mut out = vec![T::ONE; parts[1]];
    let result = newmark_mdof(
        MdofMatrices { m, c, k },
        n,
        dt,
        p,
        [u, v],
        &mut vec![T::ZERO; parts[0]],
        &mut out,
    );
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
            let count = |i| a[i].to_f64().to_string().parse().unwrap_or(usize::MAX);
            let parts: Vec<_> = (2..10).map(count).collect();
            let got = compute(&a[10..], count(0), a[1], &parts);
            if f[6] != "-" {
                counts[1] += 1;
                let (variant, value) = f[6].split_once(':').unwrap();
                assert!(
                    match got {
                        Err(Error::InvalidInput { name, .. }) =>
                            variant == "InvalidInput" && name == value,
                        Err(Error::NotPositiveDefinite { column }) =>
                            variant == "NotPositiveDefinite" && column.to_string() == value,
                        _ => false,
                    },
                    "{}",
                    f[2]
                );
            } else {
                counts[0] += 1;
                let number = |i: usize| f[i].parse::<f64>().unwrap();
                let y = got.unwrap()[f[5].parse::<usize>().unwrap()].to_f64();
                let (o, bound) = (number(7), number(9) * T::EPSILON.to_f64() * number(8));
                assert!((y - o).abs() <= bound, "{} {} {y} {o} {bound}", f[2], f[5]);
                assert!((y - number(10)).abs() <= bound + (number(10) - o).abs());
            }
        }
        assert_eq!(counts, [396, 19]);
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
        newmark(
            &sys,
            c.arg(2),
            c.arg(3),
            c.arg(4),
            &p,
            [c.arg(5), c.arg(6)],
            &mut scalar,
        )?;
        let matrices = MdofMatrices {
            m: &[T::ONE],
            c: &[T::TWO * sys.zeta * sys.omega],
            k: &[sys.omega * sys.omega],
        };
        let mut out = vec![T::ZERO; 3 * p.len()];
        newmark_mdof(
            matrices,
            1,
            c.arg(4),
            &p,
            [&[c.arg(5)], &[c.arg(6)]],
            &mut [T::ZERO; 4],
            &mut out,
        )?;
        for (x, y) in out.iter().zip(scalar.iter().flatten()) {
            assert!((x.to_f64() - y.to_f64()).abs() < 1e-7 * (1.0 + y.to_f64().abs()));
        }
        Ok(out)
    }
    common::replay::<f64, _>("newmark", "average", run::<f64>);
}
#[test]
fn energy_and_rayleigh_modal_history() {
    use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
    let ag: Vec<f64> = (0..200).map(|i| (f64::from(i) * 0.003).sin()).collect();
    for damped in [false, true] {
        let c = if damped {
            [0.08, 0.0, 0.0, 0.16]
        } else {
            [0.0; 4]
        };
        let p: Vec<_> = ag
            .iter()
            .flat_map(|x| if damped { [-x, -x] } else { [0.0; 2] })
            .collect();
        let init = if damped { [0.0; 2] } else { [0.2, -0.1] };
        let matrices = MdofMatrices {
            m: &[1.0, 0.0, 0.0, 1.0],
            c: &c,
            k: &[4.0, 0.0, 0.0, 16.0],
        };
        let mut out = vec![0.0; 3 * p.len() + 1];
        newmark_mdof(
            matrices,
            2,
            0.001,
            &p,
            [&init, &[0.0; 2]],
            &mut vec![0.0; newmark_mdof_work_len(2)],
            &mut out,
        )
        .unwrap();
        assert_eq!(out.last(), Some(&0.0));
        if damped {
            for dof in 0..2 {
                let mut modal = vec![0.0; ag.len()];
                modal_time_history(
                    ModalBasis {
                        omega2: &[4.0, 16.0],
                        phi: &[1.0, 0.0, 0.0, 1.0],
                        n: 2,
                        gamma: &[1.0; 2],
                    },
                    0.02,
                    &ag,
                    0.001,
                    dof,
                    &mut vec![[0.0; 3]; ag.len()],
                    &mut modal,
                )
                .unwrap();
                for (row, value) in out.chunks_exact(6).zip(modal) {
                    assert!((row[dof] - value).abs() < 1e-7);
                }
            }
        } else {
            for row in out.chunks_exact(6) {
                assert!(
                    (4.0 * row[0].powi(2)
                        + 16.0 * row[1].powi(2)
                        + row[2].powi(2)
                        + row[3].powi(2)
                        - 0.32)
                        .abs()
                        < 1e-10
                );
            }
        }
    }
}
