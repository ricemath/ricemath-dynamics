//! Half-sine and triangular pulse oracle replay and properties.
mod common;
use ricemath_dynamics::pulse::{
    half_sine_pulse_response as half_sine, ramp_step_response as ramp,
    triangular_pulse_response as triangle,
};
use ricemath_dynamics::{Error, Float, Sdof};
type Pulse<T> = fn(&Sdof<T>, T, T) -> Result<[T; 2], Error<T>>;
fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = f[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let solve: Pulse<T> = match f[0] {
            "half_sine_pulse_response" => half_sine,
            "triangular_pulse_response" => triangle,
            _ => panic!("unknown function"),
        };
        let result = Sdof::new(a[0], a[1]).and_then(|sys| solve(&sys, a[2], a[3]));
        rows += 1;
        if let Some(name) = f[4].strip_prefix("InvalidInput:") {
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
            errors += 1;
            continue;
        }
        let got = result.unwrap();
        let num: Vec<f64> = f[5..11].iter().map(|s| s.parse().unwrap()).collect();
        let (scale, k) = (num[2], num[3]);
        assert!(k >= 16.0 && k.log2().fract() == 0.0 && scale > 0.0);
        for (value, o) in got.iter().zip(&num[..2]) {
            assert!(
                (value.to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
                "{line}: {}",
                value.to_f64()
            );
        }
        assert!(num[4] < 1e-20 && num[5] < 1e-9, "routes S and X: {line}");
    }
    assert!(rows >= 48 && errors >= 8);
}
#[test]
fn oracle_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/pulse_shapes.tsv"));
    replay::<f32>(include_str!("data/pulse_shapes_f32.tsv"));
    common::replay::<f64, _>("sdof", "period", |c| {
        let sys = Sdof::from_period(c.arg(0), c.arg(1))?;
        Ok(vec![sys.omega, sys.zeta])
    });
}
#[test]
fn properties() {
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-9 * (1.0 + y.abs());
    for zeta in [0.0, 0.05, 1.0, 2.0] {
        let sys = Sdof::new(3.0_f64, zeta).unwrap();
        for td in [0.2, 1.0, core::f64::consts::PI / 3.0, 3.0] {
            let fns: [Pulse<f64>; 2] = [half_sine, triangle];
            for f in fns {
                assert_eq!(f(&sys, td, 0.0).unwrap(), [0.0, 0.0]);
                let (a, b) = (
                    f(&sys, td, td).unwrap(),
                    f(&sys, td, td * (1.0 + 1e-12)).unwrap(),
                );
                assert!(near(a[0], b[0]) && near(a[1], b[1]));
            }
            for t in [0.0, 0.3 * td, 0.5 * td] {
                assert_eq!(
                    triangle(&sys, td, t).unwrap(),
                    ramp(&sys, 0.5 * td, t).unwrap()
                );
            }
            if zeta == 0.0 {
                let e = |t: f64| {
                    let [u, v] = half_sine(&sys, td, t).unwrap();
                    v * v + 9.0 * u * u
                };
                assert!(near(e(td * 1.5), e(td * 4.0)));
                let g = |t: f64| {
                    let [u, v] = triangle(&sys, td, t).unwrap();
                    v * v + 9.0 * u * u
                };
                assert!(near(g(td * 1.5), g(td * 4.0)));
            }
        }
    }
}
