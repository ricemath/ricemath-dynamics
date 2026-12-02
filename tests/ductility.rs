//! Constant-ductility spectrum oracle replay and inverse properties.
mod common;

use ricemath_dynamics::spectrum::{
    constant_ductility_spectrum, ductility_demand, yield_strength_for_ductility,
};
use ricemath_dynamics::{Error, Float, Sdof};

fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let s = if f[0] == "constant_ductility_spectrum" {
            Sdof::from_period(a[0], a[1]).unwrap()
        } else {
            Sdof::new(a[0], a[1]).unwrap()
        };
        let ag = &a[5..a.len() - 1];
        let mut work = vec![[T::ZERO; 4]; ag.len() + 1];
        let result = match f[0] {
            "ductility_demand" => {
                ductility_demand(&s, *a.last().unwrap(), a[3], a[4], ag, &mut work).map(|v| vec![v])
            }
            "yield_strength_for_ductility" => {
                yield_strength_for_ductility(&s, a[2], a[3], a[4], ag, &mut work).map(|v| vec![v])
            }
            "constant_ductility_spectrum" => {
                let mut out = [[T::ZERO; 3]; 1];
                constant_ductility_spectrum(
                    ag,
                    a[4],
                    a[1],
                    a[2],
                    a[3],
                    &[a[0]],
                    &mut work,
                    &mut out,
                )
                .map(|()| out[0].to_vec())
            }
            _ => panic!("unknown function"),
        };
        rows += 1;
        if let Some(name) = f[6].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}"
            );
            errors += 1;
            continue;
        }
        let result = result.unwrap();
        assert_eq!(work.last().unwrap(), &[T::ZERO; 4]);
        if f[0] == "constant_ductility_spectrum" {
            assert!(result[2] >= T::ONE);
            if a[2] < T::from_f64(1.5) {
                assert_eq!(result[2], T::ONE);
            }
        }
        let index: usize = f[5].parse().unwrap();
        let actual = result[index].to_f64();
        let o: f64 = f[7].parse().unwrap();
        let scale: f64 = f[8].parse().unwrap();
        let k: f64 = f[9].parse().unwrap();
        assert!(k >= 16.0 && k.log2().fract() == 0.0 && scale > 0.0);
        assert!(
            (actual - o).abs() <= k * T::EPSILON.to_f64() * scale,
            "{} {}: {actual} vs {o}, k={k}",
            f[0],
            f[2]
        );
        if f[10] != "-" {
            continuous_check(&a, f[10], result[0], ag, &mut work);
            xs += 1;
        }
    }
    assert!(
        rows >= 350 && errors >= 8 && xs >= 70,
        "{rows}, {errors}, {xs}"
    );
}

fn continuous_check<T: Float>(a: &[T], x: &str, fy: T, ag: &[T], work: &mut [[T; 4]]) {
    let sys = Sdof::new(a[0], a[1]).unwrap();
    let demand = ductility_demand(&sys, fy, a[3], a[4], ag, work)
        .unwrap()
        .to_f64();
    assert!((demand - a[2].to_f64()).abs() < 0.001);
    assert!((demand - x.parse::<f64>().unwrap()).abs() <= 0.1 * a[2].to_f64());
}

#[test]
fn oracle_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/ductility.tsv"));
    replay::<f32>(include_str!("data/ductility_f32.tsv"));
    common::replay::<f64, _>("sdof", "period", |c| {
        let sys = Sdof::from_period(c.arg(0), c.arg(1))?;
        Ok(vec![sys.omega, sys.zeta])
    });
}

#[test]
fn errors_and_buffers() {
    let sys = Sdof::new(3.0_f64, 0.05).unwrap();
    let mut work = [[123.0; 4]; 3];
    for mu in [0.0, 0.99, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            yield_strength_for_ductility(&sys, mu, 0.0, 0.01, &[1.0], &mut work),
            Err(Error::InvalidInput { name: "mu", .. })
        ));
        assert_eq!(work, [[123.0; 4]; 3]);
    }
    for fy in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            ductility_demand(&sys, fy, 0.0, 0.01, &[1.0], &mut work),
            Err(Error::InvalidInput {
                name: "yield_force",
                ..
            })
        ));
    }
    assert!(matches!(
        ductility_demand(&sys, 1.0, 0.0, 0.01, &[], &mut work),
        Err(Error::InvalidInput { name: "ag", .. })
    ));
    assert!(matches!(
        ductility_demand(&sys, 1.0, 0.0, 0.01, &[f64::NAN], &mut work),
        Err(Error::InvalidInput { name: "ag", .. })
    ));
    assert!(matches!(
        ductility_demand(&sys, 1.0, 0.0, 0.01, &[1.0; 4], &mut work),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn spectrum_errors_and_no_crossing() {
    let sys = Sdof::new(3.0_f64, 0.05).unwrap();
    let mut work = [[123.0; 4]; 3];
    for (zeta, period, len, name) in [
        (-1.0, 1.0, 1, "zeta"),
        (0.05, 0.0, 1, "periods"),
        (0.05, 1.0, 0, "out"),
    ] {
        let mut out = vec![[123.0; 3]; len];
        assert!(
            matches!(constant_ductility_spectrum(&[0.0, 1.0], 0.01, zeta,
            2.0, 0.0, &[period], &mut work, &mut out),
            Err(Error::InvalidInput { name: got, .. }) if got == name)
        );
        assert_eq!(out, vec![[123.0; 3]; len]);
    }
    for (ag, mu) in [([0.0; 3], 1.0), ([1.0; 3], 1000.0)] {
        assert!(matches!(
            yield_strength_for_ductility(&sys, mu, 1.0, 0.01, &ag, &mut work),
            Err(Error::NotConverged { .. })
        ));
    }
}
