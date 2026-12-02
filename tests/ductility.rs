//! Constant-ductility spectrum oracle replay and inverse properties.
mod common;

use ricemath_dynamics::spectrum::{
    constant_ductility_spectrum, ductility_demand, yield_strength_for_ductility,
};
use ricemath_dynamics::{Error, Float, Sdof};

#[test]
fn inverse_and_elastic_limit() {
    let sys = Sdof::from_period(0.8_f64, 0.05).unwrap();
    let ag: Vec<_> = (0..101).map(|i| (f64::from(i) * 0.15).sin()).collect();
    let mut work = vec![[0.0; 4]; ag.len() + 1];
    let mut out = [[0.0; 3]; 2];
    for mu in [1.0, 2.0, 4.0, 6.0] {
        constant_ductility_spectrum(&ag, 0.01, 0.05, mu, 0.05, &[0.8], &mut work, &mut out)
            .unwrap();
        let [[fy, uy, reduction], tail] = out;
        assert!(fy > 0.0 && reduction >= 1.0);
        assert!((uy - fy / sys.omega.powi(2)).abs() < 1e-14);
        if mu < 1.5 {
            assert_eq!(reduction, 1.0);
        }
        let found = yield_strength_for_ductility(&sys, mu, 0.05, 0.01, &ag, &mut work).unwrap();
        assert_eq!(fy, found);
        let demand = ductility_demand(&sys, fy, 0.05, 0.01, &ag, &mut work).unwrap();
        assert!((demand - mu).abs() < 1e-9);
        assert_eq!(tail, [0.0; 3]);
        assert_eq!(work.last().unwrap(), &[0.0; 4]);
    }
}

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
        let mut work = vec![[T::ZERO; 4]; ag.len()];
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
            let x: f64 = f[10].parse().unwrap();
            let demand = ductility_demand(&s, result[0], a[3], a[4], ag, &mut work)
                .unwrap()
                .to_f64();
            assert!(
                (demand - x).abs() <= 0.1 * a[2].to_f64(),
                "{line}: {demand} vs {x}"
            );
            xs += 1;
        }
    }
    assert!(
        rows >= 350 && errors >= 8 && xs >= 70,
        "{rows}, {errors}, {xs}"
    );
}

#[test]
fn oracle_rows_f64_and_f32() {
    fn elastic<T: Float>(c: &common::Case) -> Result<Vec<T>, Error<T>> {
        let ag = c.record(c.count(2));
        let periods = c.args(3);
        let mut out = vec![[T::ZERO; 3]; if c.short() { 0 } else { periods.len() }];
        ricemath_dynamics::response_spectrum(&ag, c.arg(0), c.arg(1), &periods, &mut out)?;
        Ok(out.into_iter().flatten().collect())
    }
    replay::<f64>(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/ductility.tsv"
        ))
        .unwrap(),
    );
    replay::<f32>(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/data/ductility_f32.tsv"
        ))
        .unwrap(),
    );
    common::replay::<f64, _>("response_spectrum", "-", elastic);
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
