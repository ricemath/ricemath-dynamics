//! Constant-ductility spectrum oracle replay and inverse properties.
mod common;
use ricemath_dynamics::spectrum::{
    constant_ductility_spectrum as spectrum, ductility_demand as demand,
    yield_strength_for_ductility as strength,
};
use ricemath_dynamics::{Error, Float, Sdof};

type Solve<T> = fn(&Sdof<T>, T, T, T, &[T], &mut [[T; 4]]) -> Result<T, Error<T>>;

fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let is_spectrum = f[0] == "constant_ductility_spectrum";
        let sys = if is_spectrum {
            Sdof::from_period(a[0], a[1])
        } else {
            Sdof::new(a[0], a[1])
        }
        .unwrap();
        let ag = &a[5..a.len() - 1];
        let mut work = vec![[T::ZERO; 4]; ag.len() + 1];
        let result = if is_spectrum {
            let mut out = [[T::ZERO; 3]; 1];
            spectrum(ag, a[4], a[1], a[2], a[3], &[a[0]], &mut work, &mut out)
                .map(|()| out[0].to_vec())
        } else {
            let (solve, target): (Solve<T>, T) = match f[0] {
                "ductility_demand" => (demand, *a.last().unwrap()),
                "yield_strength_for_ductility" => (strength, a[2]),
                _ => panic!("unknown function"),
            };
            solve(&sys, target, a[3], a[4], ag, &mut work).map(|v| vec![v])
        };
        rows += 1;
        if let Some(name) = f[6].strip_prefix("InvalidInput:") {
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
            errors += 1;
            continue;
        }
        let result = result.unwrap();
        assert_eq!(work.last().unwrap(), &[T::ZERO; 4]);
        if is_spectrum {
            assert!(result[2] >= T::ONE);
            if a[2] == T::ONE {
                assert_eq!(result[2], T::ONE);
            }
        }
        let index: usize = f[5].parse().unwrap();
        let (actual, o, scale, k) = (
            result[index].to_f64(),
            f[7].parse::<f64>().unwrap(),
            f[8].parse::<f64>().unwrap(),
            f[9].parse::<f64>().unwrap(),
        );
        assert!(k >= 16.0 && k.log2().fract() == 0.0 && scale > 0.0);
        assert!(
            (actual - o).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {actual}"
        );
        if f[10] != "-" {
            let mu = demand(&sys, result[0], a[3], a[4], ag, &mut work)
                .unwrap()
                .to_f64();
            assert!((mu - a[2].to_f64()).abs() < 0.001);
            assert!((mu - f[10].parse::<f64>().unwrap()).abs() <= 0.1 * a[2].to_f64());
            xs += 1;
        }
    }
    assert!(rows >= 350 && errors >= 8 && xs >= 70);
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
    let solvers: [(Solve<f64>, &str); 2] = [(strength, "mu"), (demand, "yield_force")];
    for (solve, name) in solvers {
        for value in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let result = solve(&sys, value, 0.0, 0.01, &[1.0], &mut work);
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
            assert_eq!(work, [[123.0; 4]; 3]);
        }
    }
    for (ag, name) in [(&[][..], "ag"), (&[f64::NAN], "ag"), (&[1.0; 4], "work")] {
        let result = demand(&sys, 1.0, 0.0, 0.01, ag, &mut work);
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        assert_eq!(work, [[123.0; 4]; 3]);
    }
    for (zeta, period, len, name) in [
        (-1.0, 1.0, 1, "zeta"),
        (0.05, 0.0, 1, "periods"),
        (0.05, 1.0, 0, "out"),
    ] {
        let mut out = vec![[123.0; 3]; len];
        let result = spectrum(
            &[0.0, 1.0],
            0.01,
            zeta,
            2.0,
            0.0,
            &[period],
            &mut work,
            &mut out,
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        assert_eq!(out, vec![[123.0; 3]; len]);
    }
    for (ag, mu) in [([0.0; 3], 1.0), ([1.0; 3], 1000.0)] {
        assert!(matches!(
            strength(&sys, mu, 1.0, 0.01, &ag, &mut work),
            Err(Error::NotConverged { .. })
        ));
    }
}
