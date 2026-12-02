//! MDOF Newmark oracle replays and independent mechanical properties.
mod common;
use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof, newmark_mdof_work_len};
use ricemath_dynamics::{Error, Float, Sdof, newmark};

#[test]
fn scalar_matches_average_acceleration() {
    fn run<T: Float>(c: &common::Case) -> Result<Vec<T>, Error<T>> {
        let sys = Sdof::new(c.arg(0), c.arg(1))?;
        let mut out = vec![[T::ZERO; 3]; c.count(7) - usize::from(c.short())];
        newmark(
            &sys,
            c.arg(2),
            c.arg(3),
            c.arg(4),
            &c.record(c.count(7)),
            [c.arg(5), c.arg(6)],
            &mut out,
        )?;
        Ok(out.into_iter().flatten().collect())
    }
    common::replay::<f64, _>("newmark", "average", run::<f64>);
    for dt in [0.01, 0.5] {
        let p: Vec<f64> = (0..200).map(|i| (f64::from(i) * dt).sin()).collect();
        let mut scalar = vec![[0.0; 3]; p.len()];
        newmark(
            &Sdof::new(2.0, 0.05).unwrap(),
            0.5,
            0.25,
            dt,
            &p.iter().map(|x| x / 2.0).collect::<Vec<_>>(),
            [0.1, -0.2],
            &mut scalar,
        )
        .unwrap();
        let mut out = vec![0.0; p.len() * 3];
        newmark_mdof(
            MdofMatrices {
                m: &[2.0],
                c: &[0.4],
                k: &[8.0],
            },
            1,
            dt,
            &p,
            [&[0.1], &[-0.2]],
            &mut vec![0.0; newmark_mdof_work_len(1)],
            &mut out,
        )
        .unwrap();
        for (a, b) in out.iter().zip(scalar.iter().flatten()) {
            assert!((a - b).abs() < 1e-10, "dt {dt} mdof {a} scalar {b}");
        }
    }
}

fn list<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .map(|x| T::from_f64(x.parse().unwrap()))
        .collect()
}
fn run<T: Float>(case: &str, args: &str) -> Result<Vec<T>, Error<T>> {
    let (mut n, mut dt) = (2, T::from_f64(0.01));
    let (mut m, mut c, mut k) = (list("2,0,0,3"), list("0.1,0,0,0.2"), list("4,-1,-1,4"));
    let (mut u, mut v, mut p) = (vec![T::ZERO; 2], vec![T::ZERO; 2], vec![T::ONE; 6]);
    if args != "-" {
        let a = list::<T>(args);
        n = args
            .split(',')
            .next()
            .unwrap()
            .parse::<f64>()
            .unwrap()
            .to_string()
            .parse()
            .unwrap();
        dt = a[1];
        let nn = n * n;
        m = a[2..2 + nn].to_vec();
        c = a[2 + nn..2 + 2 * nn].to_vec();
        k = a[2 + 2 * nn..2 + 3 * nn].to_vec();
        u = a[2 + 3 * nn..2 + 3 * nn + n].to_vec();
        v = a[2 + 3 * nn + n..2 + 3 * nn + 2 * n].to_vec();
        p = a[2 + 3 * nn + 2 * n..].to_vec();
    }
    let size = newmark_mdof_work_len(n);
    match case {
        "short_m" | "order_m_dt" => {
            m.pop();
            dt = T::ZERO;
        }
        "short_c" => {
            c.pop();
        }
        "short_k" => {
            k.pop();
        }
        "nan_m" => m[0] = T::NAN,
        "asym_c" => c[1] = T::ONE,
        "asym_k" => k[1] = T::ONE,
        "bad_n" => n = 0,
        "overflow_n" => n = usize::MAX,
        "zero_dt" => dt = T::ZERO,
        "nan_dt" => dt = T::NAN,
        "empty_p" => p.clear(),
        "nan_p" => p[1] = T::NAN,
        "partial_p" => {
            p.pop();
        }
        "short_u0" => {
            u.pop();
        }
        "nan_v0" => v[0] = T::NAN,
        "mass_pivot" => m[3] = T::ZERO,
        "effective_pivot" => k[3] = T::from_f64(-1e9),
        _ => {}
    }
    let mut work = vec![T::ZERO; size + 1 - usize::from(case == "short_work") * 2];
    let mut out = vec![T::from_f64(123.0); 3 * p.len() + 1 - usize::from(case == "short_out") * 2];
    let before = out.clone();
    let result = newmark_mdof(
        MdofMatrices {
            m: &m,
            c: &c,
            k: &k,
        },
        n,
        dt,
        &p,
        [&u, &v],
        &mut work,
        &mut out,
    );
    if result.is_err() {
        assert_eq!(out, before);
    } else {
        assert_eq!(out.last(), before.last());
    }
    result.map(|()| out)
}
#[test]
fn oracle_rows_and_errors() {
    fn replay<T: Float>(text: &str) {
        let mut counts = [0; 3];
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let f: Vec<_> = line.split('\t').collect();
            let got = run::<T>(f[2], f[3]);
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
                continue;
            }
            {
                counts[0] += 1;
                let number = |i: usize| f[i].parse::<f64>().unwrap();
                let y = got.unwrap()[f[5].parse::<usize>().unwrap()].to_f64();
                let (o, bound) = (number(7), number(9) * T::EPSILON.to_f64() * number(8));
                assert!(
                    (y - o).abs() <= bound,
                    "{} {} got {y} expected {o} bound {bound}",
                    f[2],
                    f[5]
                );
                if f[10] != "-" {
                    counts[2] += 1;
                    assert!((y - number(10)).abs() <= bound + (number(10) - o).abs());
                }
            }
        }
        assert_eq!(counts, [396, 20, 396]);
    }
    replay::<f64>(include_str!("data/newmark_mdof.tsv"));
    replay::<f32>(include_str!("data/newmark_mdof_f32.tsv"));
}
#[test]
fn energy_and_rayleigh_modal_history() {
    use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
    let (n, dt, samples) = (2, 0.001, 200);
    let ag: Vec<f64> = (0..samples)
        .map(|i| (f64::from(i) * dt * 3.0).sin())
        .collect();
    for damped in [false, true] {
        let c = if damped {
            [0.08, 0.0, 0.0, 0.16]
        } else {
            [0.0; 4]
        };
        let p: Vec<f64> = ag
            .iter()
            .flat_map(|x| if damped { [-x, -x] } else { [0.0; 2] })
            .collect();
        let init = if damped { [0.0, 0.0] } else { [0.2, -0.1] };
        let mut out = vec![0.0; 3 * p.len()];
        newmark_mdof(
            MdofMatrices {
                m: &[1.0, 0.0, 0.0, 1.0],
                c: &c,
                k: &[4.0, 0.0, 0.0, 16.0],
            },
            n,
            dt,
            &p,
            [&init, &[0.0; 2]],
            &mut vec![0.0; newmark_mdof_work_len(n)],
            &mut out,
        )
        .unwrap();
        if damped {
            for dof in 0..n {
                let mut modal = vec![0.0; ag.len()];
                modal_time_history(
                    ModalBasis {
                        omega2: &[4.0, 16.0],
                        phi: &[1.0, 0.0, 0.0, 1.0],
                        n,
                        gamma: &[1.0; 2],
                    },
                    0.02,
                    &ag,
                    dt,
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
