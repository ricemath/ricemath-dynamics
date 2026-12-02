//! Modal frequency response oracle replay, convention and buffer checks.
mod common;
use ricemath_dynamics::modal::{ModalBasis, modal_force_frf, modal_ground_frf};
use ricemath_dynamics::{Error, Float, harmonic_response};
fn properties<T: Float>() {
    let f = T::from_f64;
    for z in [0.0, 0.02, 0.5] {
        for (i, w) in [0.0, 1.0, 1.999, 2.0, 3.0].into_iter().enumerate() {
            if z == 0.0 && i == 3 {
                continue;
            }
            let mut force = [[T::ZERO; 2]; 2];
            let mut ground = force;
            let basis = ModalBasis {
                n: 1,
                omega2: &[f(4.0)],
                phi: &[T::ONE],
                gamma: &[T::ONE],
            };
            modal_force_frf(
                basis.omega2,
                basis.phi,
                1,
                f(z),
                &[T::ONE],
                f(w),
                &mut force,
            )
            .unwrap();
            modal_ground_frf(basis, f(z), f(w), &mut ground).unwrap();
            let [rd, phase, ..] = harmonic_response(f(z), f(w / 2.0)).unwrap();
            let [re, im] = force[0];
            let tol = f(32.0) * T::EPSILON;
            assert!((f(4.0) * re.hypot(im) - rd).abs() <= tol * rd);
            assert!(im <= T::ZERO && (im.atan2(re).abs() - phase).abs() <= tol);
            assert_eq!(ground[0], [-re, -im]);
            assert_eq!(force[1], [T::ZERO; 2]);
            if w == 0.0 {
                assert_eq!(im, T::ZERO);
            }
        }
    }
}
#[test]
fn convention_and_properties() {
    properties::<f64>();
    properties::<f32>();
}

fn replay<T: Float>(text: &str) {
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let a: Vec<T> = fields[3]
            .split(',')
            .map(|s| T::from_f64(s.parse().unwrap()))
            .collect();
        let n: usize = fields[3].split(',').next().unwrap().parse().unwrap();
        let (e, tail) = a[3..].split_at(n.max(1));
        let (phi, tail) = tail.split_at(n.max(1).pow(2));
        let (gamma, force) = tail.split_at(n.max(1));
        let mut out = vec![[T::ONE; 2]; n + 1];
        let result = if fields[0] == "modal_force_frf" {
            modal_force_frf(e, phi, n, a[1], force, a[2], &mut out)
        } else {
            modal_ground_frf(
                ModalBasis {
                    omega2: e,
                    phi,
                    n,
                    gamma,
                },
                a[1],
                a[2],
                &mut out,
            )
        };
        if let Some(name) = fields[6].strip_prefix("InvalidInput:") {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}"
            );
            assert!(out.iter().all(|v| *v == [T::ONE; 2]));
            continue;
        }
        result.unwrap();
        assert_eq!(out[n], [T::ONE; 2]);
        let index: usize = fields[5].parse().unwrap();
        let y = out[index / 2][index % 2].to_f64();
        let v: Vec<f64> = fields[7..].iter().map(|s| s.parse().unwrap()).collect();
        let bound = v[2] * T::EPSILON.to_f64() * v[1];
        assert!((y - v[0]).abs() <= bound, "{line}: {y}");
        assert!(
            (y - v[3]).abs() <= bound + (v[3] - v[0]).abs(),
            "{line}: {y}"
        );
    }
}
#[test]
fn oracle_rows() {
    replay::<f64>(include_str!("data/modal_frf.tsv"));
    replay::<f32>(include_str!("data/modal_frf_f32.tsv"));
    common::replay::<f64, _>("harmonic_response", "-", |c| {
        harmonic_response(c.arg(0), c.arg(1)).map(Vec::from)
    });
}
