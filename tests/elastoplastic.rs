//! Bilinear Newmark oracle replay and constitutive properties.
mod common;

use ricemath_dynamics::newmark::{newmark, newmark_bilinear};
use ricemath_dynamics::{Error, Float, Sdof};

#[test]
fn elastic_limits_match_linear_newmark() {
    let sys = Sdof::new(3.0_f64, 0.05).unwrap();
    let p: Vec<_> = (0..301).map(|i| (f64::from(i) * 0.07).sin()).collect();
    let mut linear = vec![[0.0; 3]; p.len()];
    newmark(&sys, 0.5, 0.25, 0.01, &p, [0.0; 2], &mut linear).unwrap();
    for (fy, h) in [(100.0, 0.0), (0.01, 1.0)] {
        let mut out = vec![[0.0; 4]; p.len()];
        newmark_bilinear(&sys, fy, h, 0.01, &p, &mut out).unwrap();
        for (actual, expected) in out.iter().zip(&linear) {
            for (a, b) in actual.iter().zip(expected) {
                assert!((a - b).abs() < 1e-9);
            }
        }
    }
}

fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for line in text.lines().filter(|l| l.starts_with("newmark_bilinear\t")) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!((f[0], f[1]), ("newmark_bilinear", "-"));
        let args: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let s = Sdof::new(args[0], args[1]).unwrap();
        let p = &args[5..];
        let len = if f[2] == "short_out" {
            p.len() - 1
        } else {
            p.len() + 1
        };
        let sentinel = T::from_f64(123.0);
        let mut out = vec![[sentinel; 4]; len];
        let result = newmark_bilinear(&s, args[2], args[3], args[4], p, &mut out);
        rows += 1;
        if let Some(name) = f[6].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}"
            );
            assert_eq!(out, vec![[sentinel; 4]; len]);
            errors += 1;
            continue;
        }
        result.unwrap();
        assert_eq!(out.last().unwrap(), &[sentinel; 4]);
        let index: usize = f[5].parse().unwrap();
        let actual = out[index / 4][index % 4].to_f64();
        let o: f64 = f[7].parse().unwrap();
        let scale: f64 = f[8].parse().unwrap();
        let k: f64 = f[9].parse().unwrap();
        assert!(k >= 16.0 && k.log2().fract() == 0.0 && scale > 0.0);
        let bound = k * T::EPSILON.to_f64() * scale;
        assert!(
            (actual - o).abs() <= bound,
            "{} index {index}: {actual} vs {o}, bound {bound}",
            f[2]
        );
        if f[10] != "-" {
            let x: f64 = f[10].parse().unwrap();
            assert!((x - o).abs() <= 0.1 * scale);
            assert!((actual - x).abs() <= bound + (x - o).abs());
            xs += 1;
        }
    }
    assert_eq!((rows, errors), (514, 10));
    assert!(xs > 400);
}

#[test]
fn oracle_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/elastoplastic.tsv"));
    replay::<f32>(include_str!("data/elastoplastic_f32.tsv"));
}

#[test]
fn inherited_linear_rows_use_shared_replay() {
    fn linear<T: Float>(c: &common::Case) -> Result<Vec<T>, Error<T>> {
        let sys = Sdof::new(c.arg(0), c.arg(1))?;
        let n = c.count(7);
        let p = c.record(n);
        let mut out = vec![[T::ZERO; 3]; if c.short() { n.saturating_sub(1) } else { n }];
        newmark(
            &sys,
            c.arg(2),
            c.arg(3),
            c.arg(4),
            &p,
            [c.arg(5), c.arg(6)],
            &mut out,
        )?;
        Ok(out.into_iter().flatten().collect())
    }
    assert_eq!(
        common::replay::<f64, _>("newmark", "average", linear).rows,
        132
    );
    assert_eq!(
        common::replay::<f32, _>("newmark", "average", linear).rows,
        132
    );
}

#[test]
fn reversed_cycles_dissipate_and_obey_equilibrium() {
    let s = Sdof::new(3.0_f64, 0.05).unwrap();
    let p: Vec<_> = (0..2001)
        .map(|i| 2.0 * (f64::from(i) * 0.025).sin())
        .collect();
    for h in [0.0, 0.05, 0.5] {
        let mut out = vec![[0.0; 4]; p.len()];
        newmark_bilinear(&s, 0.12, h, 0.01, &p, &mut out).unwrap();
        let mut work = 0.0;
        let mut previous_plastic = 0.0;
        let mut dissipation = 0.0;
        for (i, row) in out.iter().enumerate() {
            let [u, v, a, fs] = *row;
            assert!((a + 0.3 * v + fs - p[i]).abs() < 1e-8);
            let q = (fs - h * 9.0 * u) / (1.0 - h);
            assert!(q.abs() <= 0.12 + 1e-12);
            let plastic = u - q / 9.0;
            let increment = (1.0 - h) * q * (plastic - previous_plastic);
            assert!(increment >= -1e-12);
            dissipation += increment;
            previous_plastic = plastic;
            if i > 0 {
                let prev = out[i - 1];
                assert!((u - prev[0] - 0.005 * (v + prev[1])).abs() < 1e-10);
                assert!((v - prev[1] - 0.005 * (a + prev[2])).abs() < 1e-10);
                work += fs.midpoint(prev[3]) * (u - prev[0]);
            }
        }
        assert!(dissipation > 0.01 && work >= 0.0);
    }
}

#[test]
fn one_sample_initializes_and_preserves_tail() {
    let s = Sdof::new(2.0_f32, 0.25).unwrap();
    let mut out = [[99.0; 4]; 2];
    newmark_bilinear(&s, 1.0, 0.0, 0.01, &[7.0], &mut out).unwrap();
    assert_eq!(out, [[0.0, 0.0, 7.0, 0.0], [99.0; 4]]);
}

#[test]
fn exact_yield_tie_and_signed_branch_solutions() {
    fn check<T: Float>() {
        let s = Sdof::new(T::TWO, T::ZERO).unwrap();
        for sign in [-1.0, 1.0] {
            for (load, u, fs) in [(2.0, 0.25, 1.0), (4.0, 7.0 / 12.0, 5.0 / 3.0)] {
                let mut out = [[T::ZERO; 4]; 2];
                newmark_bilinear(
                    &s,
                    T::ONE,
                    T::HALF,
                    T::ONE,
                    &[T::ZERO, T::from_f64(sign * load)],
                    &mut out,
                )
                .unwrap();
                let expected = [u, 2.0 * u, 4.0 * u, fs];
                for (actual, value) in out[1].iter().zip(expected) {
                    assert!((actual.to_f64() - sign * value).abs() <= 8.0 * T::EPSILON.to_f64());
                }
            }
        }
    }
    check::<f64>();
    check::<f32>();
}
