//! Numeric checks of the derivations in `docs/methods/`: each value is calculated from the formula
//! printed in the derivation, not from the crate.

use ricemath_dynamics::{
    Sdof, central_difference, cqc_correlation, free_response, modes, modes_work_len, newmark,
    piecewise_exact, step_response,
};

const W: f64 = 3.0;
const Z: f64 = 0.1;

/// `E`, `C`, `S` of the derivation of `free_response` for `0 < zeta < 1`.
fn ecs(t: f64) -> (f64, f64, f64) {
    let s = Z * W;
    let b = W * (1.0 - Z * Z).sqrt();
    ((-s * t).exp(), (b * t).cos(), (b * t).sin() / b)
}

#[test]
fn free_response_matches_derived_closed_form() {
    let (u0, v0, t) = (0.4, 2.0, 1.3);
    let s = Z * W;
    let (e, c, sn) = ecs(t);
    let u = e * (c * u0 + sn * (v0 + s * u0));
    let v = e * (c * v0 - sn * (s * v0 + W * W * u0));
    let a = -2.0 * s * v - W * W * u;
    let sys = Sdof::new(W, Z).unwrap();
    let got = free_response(&sys, u0, v0, t).unwrap();
    for (x, y) in got.iter().zip([u, v, a]) {
        assert!((x - y).abs() < 1e-12, "{x} {y}");
    }
}

#[test]
fn step_response_is_one_plus_free_part() {
    let sys = Sdof::new(W, Z).unwrap();
    let t = 0.9;
    let s = Z * W;
    let (e, c, sn) = ecs(t);
    let u = 1.0 + e * (-c - sn * s);
    let v = e * sn * W * W;
    let [gu, gv] = step_response(&sys, t).unwrap();
    assert!((gu - u).abs() < 1e-12, "{gu} {u}");
    assert!((gv - v).abs() < 1e-12, "{gv} {v}");
}

#[test]
fn half_sine_matches_particular_plus_free_part() {
    let sys = Sdof::new(W, Z).unwrap();
    let (td, t) = (1.0, 0.7);
    let w = core::f64::consts::PI / td;
    let r = w / W;
    let n = (1.0 - r * r).powi(2) + (2.0 * Z * r).powi(2);
    let (a, b) = ((1.0 - r * r) / n, -2.0 * Z * r / n);
    let s = Z * W;
    let (e, c, sn) = ecs(t);
    let (fu, fv) = (-b, -a * w);
    let uh = e * (c * fu + sn * (fv + s * fu));
    let vh = e * (c * fv - sn * (s * fv + W * W * fu));
    let u = a * (w * t).sin() + b * (w * t).cos() + uh;
    let v = w * (a * (w * t).cos() - b * (w * t).sin()) + vh;
    let [gu, gv] = ricemath_dynamics::pulse::half_sine_pulse_response(&sys, td, t).unwrap();
    assert!((gu - u).abs() < 1e-12, "{gu} {u}");
    assert!((gv - v).abs() < 1e-12, "{gv} {v}");
}

#[test]
fn piecewise_exact_constant_load_is_scaled_step() {
    let sys = Sdof::new(W, Z).unwrap();
    let dt = 0.1;
    let p = [2.0; 12];
    let mut out = [[0.0; 3]; 12];
    piecewise_exact(&sys, dt, &p, [0.0, 0.0], &mut out).unwrap();
    for (i, row) in (0_u32..).zip(out.iter()) {
        let (e, c, sn) = ecs(dt * f64::from(i));
        let want = 2.0 / (W * W) * (1.0 - e * (c + sn * Z * W));
        assert!((row[0] - want).abs() < 1e-12, "{i}");
    }
}

#[test]
fn central_difference_satisfies_the_equation_at_samples() {
    let sys = Sdof::new(W, Z).unwrap();
    let dt = 0.05;
    let p: Vec<f64> = (0..20_u32).map(|i| (0.3 * f64::from(i)).sin()).collect();
    let mut out = vec![[0.0; 3]; 20];
    central_difference(&sys, dt, &p, [0.1, -0.2], &mut out).unwrap();
    for i in 1..19 {
        let [u, v, a] = out[i];
        assert!((v - (out[i + 1][0] - out[i - 1][0]) / (2.0 * dt)).abs() < 1e-10);
        assert!((a + 2.0 * Z * W * v + W * W * u - p[i]).abs() < 1e-9, "{i}");
    }
}

#[test]
fn newmark_satisfies_scheme_relations() {
    let sys = Sdof::new(W, Z).unwrap();
    let (dt, gamma, beta) = (0.04, 0.6, 0.3);
    let p: Vec<f64> = (0..15_u32).map(|i| (0.2 * f64::from(i)).cos()).collect();
    let mut out = vec![[0.0; 3]; 15];
    newmark(&sys, gamma, beta, dt, &p, [0.0, 0.5], &mut out).unwrap();
    for i in 0..14 {
        let ([u0, v0, a0], [u1, v1, a1]) = (out[i], out[i + 1]);
        let ue = u0 + dt * v0 + dt * dt * ((0.5 - beta) * a0 + beta * a1);
        let ve = v0 + dt * ((1.0 - gamma) * a0 + gamma * a1);
        assert!((u1 - ue).abs() < 1e-11 && (v1 - ve).abs() < 1e-11, "{i}");
        assert!(
            (a1 + 2.0 * Z * W * v1 + W * W * u1 - p[i + 1]).abs() < 1e-9,
            "{i}"
        );
    }
}

#[test]
fn cqc_correlation_matches_printed_formula() {
    let (beta, zeta): (f64, f64) = (1.2, 0.05);
    let want = 8.0 * zeta * zeta * (1.0 + beta) * beta.powf(1.5)
        / ((1.0 - beta * beta).powi(2) + 4.0 * zeta * zeta * beta * (1.0 + beta).powi(2));
    let got = cqc_correlation(beta, zeta).unwrap();
    assert!((got - want).abs() < 1e-13 * want, "{got} {want}");
    assert!((cqc_correlation(1.0, zeta).unwrap() - 1.0).abs() < 1e-14);
}

#[test]
fn modes_are_mass_orthonormal_solutions_of_the_pencil() {
    let (k, m) = ([6.0, -2.0, -2.0, 4.0], [2.0, 0.5, 0.5, 1.0]);
    let (mut l, mut phi) = ([0.0; 2], [0.0; 4]);
    let mut work = vec![0.0; modes_work_len(2)];
    modes(&k, &m, 2, &mut l, &mut phi, &mut work).unwrap();
    for i in 0..2 {
        for j in 0..2 {
            let (x, y) = (&phi[i * 2..i * 2 + 2], &phi[j * 2..j * 2 + 2]);
            let (mut pm, mut pk) = (0.0_f64, 0.0_f64);
            for r in 0..2 {
                for c in 0..2 {
                    pm += x[r] * m[r * 2 + c] * y[c];
                    pk += x[r] * k[r * 2 + c] * y[c];
                }
            }
            let d: f64 = if i == j { 1.0 } else { 0.0 };
            assert!(
                (pm - d).abs() < 1e-12 && (pk - d * l[j]).abs() < 1e-11,
                "{i}{j}"
            );
        }
    }
}
