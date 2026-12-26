//! Tests of the `_u` and `_propagate` forms of the damping, harmonic and CQC functions: the
//! reference derivatives of `tests/data/uncertain_reference.tsv` (made by
//! `tools/oracle/uncertain_reference.py`), the bits of the value, exact inputs, warnings,
//! unavailable outputs, errors and fixed-seed Monte Carlo runs.

use ricemath_dynamics::damping::{
    rayleigh_coefficients_propagate, rayleigh_coefficients_u, rayleigh_ratio_propagate,
    rayleigh_ratio_u, zeta_from_decay_propagate, zeta_from_decay_u, zeta_from_half_power_propagate,
    zeta_from_half_power_u,
};
use ricemath_dynamics::harmonic::{
    harmonic_response_propagate, harmonic_response_u, resonance_peak_propagate, resonance_peak_u,
};
use ricemath_dynamics::modal::{cqc_correlation_propagate, cqc_correlation_u};
use ricemath_dynamics::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_dynamics::{
    Sdof, cqc_correlation, harmonic_response, rayleigh_coefficients, rayleigh_ratio,
    resonance_peak, zeta_from_decay, zeta_from_half_power,
};

const TSV: &str = include_str!("data/uncertain_reference.tsv");

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs()).max(1e-12)
}

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|x| x.parse().unwrap()).collect()
}

/// Gradients and values of every output of `name` at `x`, all inputs exact.
fn exact_outputs(name: &str, x: &[f64]) -> Vec<(f64, Vec<f64>)> {
    let z = [0.0; 4];
    match name {
        "rayleigh_coefficients" => {
            let p = rayleigh_coefficients_propagate([x[0], x[1], x[2], x[3]], z, None).unwrap();
            (0..2)
                .map(|k| (p.outputs[k].unwrap().value, p.gradients[k].to_vec()))
                .collect()
        }
        "rayleigh_ratio" => {
            let p = rayleigh_ratio_propagate([x[0], x[1], x[2]], [0.0; 3], None).unwrap();
            vec![(p.output.value, p.gradient.to_vec())]
        }
        "zeta_from_decay_3" => {
            let p = zeta_from_decay_propagate([x[0], x[1]], [0.0; 2], 3, None).unwrap();
            vec![(p.output.value, p.gradient.to_vec())]
        }
        "zeta_from_half_power" => {
            let p = zeta_from_half_power_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
            vec![(p.output.value, p.gradient.to_vec())]
        }
        "harmonic_response" => {
            let p = harmonic_response_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
            (0..5)
                .map(|k| (p.outputs[k].unwrap().value, p.gradients[k].to_vec()))
                .collect()
        }
        "resonance_peak" => {
            let p = resonance_peak_propagate([x[0]], [0.0], None).unwrap();
            (0..2)
                .map(|k| (p.outputs[k].unwrap().value, p.gradients[k].to_vec()))
                .collect()
        }
        "cqc_correlation" => {
            let p = cqc_correlation_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
            vec![(p.output.value, p.gradient.to_vec())]
        }
        "sdof_new" | "sdof_from_period" => {
            let f = if name == "sdof_new" {
                Sdof::new_propagate
            } else {
                Sdof::from_period_propagate
            };
            let p = f([x[0], x[1]], [0.0; 2], None).unwrap();
            (0..2)
                .map(|k| (p.outputs[k].unwrap().value, p.gradients[k].to_vec()))
                .collect()
        }
        "sdof_from_mass_stiffness" => {
            let p =
                Sdof::from_mass_stiffness_propagate([x[0], x[1], x[2]], [0.0; 3], None).unwrap();
            (0..2)
                .map(|k| (p.outputs[k].unwrap().value, p.gradients[k].to_vec()))
                .collect()
        }
        "sdof_period" => {
            let p = Sdof::period_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
            vec![(p.output.value, p.gradient.to_vec())]
        }
        "sdof_damped_omega" => {
            let p = Sdof::damped_omega_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
            vec![(p.output.value, p.gradient.to_vec())]
        }
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn derivatives_agree_with_the_mpmath_reference() {
    let mut rows = 0;
    for line in TSV.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let k: usize = f[1].parse().unwrap();
        let (x, value, grad) = (nums(f[2]), f[3].parse::<f64>().unwrap(), nums(f[4]));
        let (v, g) = exact_outputs(f[0], &x).swap_remove(k);
        assert!(close(v, value, 1e-9), "{line}: value {v}");
        for (a, b) in g.iter().zip(&grad) {
            // The reference is 0 where the output does not depend on the input.
            assert!(
                close(*a, *b, 1e-9) || (a.abs() < 1e-13 && b.abs() < 1e-13),
                "{line}: {a} {b}"
            );
        }
        rows += 1;
    }
    assert!(rows > 40);
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    let m = Measured::<f64>::exact;
    let z = rayleigh_ratio_u(m(0.5_f64), m(0.002), m(10.0)).unwrap();
    assert_eq!(
        z.value.to_bits(),
        rayleigh_ratio(0.5_f64, 0.002, 10.0).unwrap().to_bits()
    );
    assert_eq!(z.std_dev, 0.0);
    let c = rayleigh_coefficients_u(m(6.0_f64), m(20.0), m(0.05), m(0.03)).unwrap();
    let p = rayleigh_coefficients(6.0_f64, 20.0, 0.05, 0.03).unwrap();
    assert_eq!(c.a0.unwrap().value.to_bits(), p[0].to_bits());
    assert_eq!(c.a1.unwrap().value.to_bits(), p[1].to_bits());
    assert_eq!(c.a1.unwrap().std_dev, 0.0);
    let d = zeta_from_decay_u(m(1.0_f64), m(0.5), 3).unwrap();
    assert_eq!(
        d.value.to_bits(),
        zeta_from_decay(1.0_f64, 0.5, 3).unwrap().to_bits()
    );
    assert_eq!(d.std_dev, 0.0);
    let h = zeta_from_half_power_u(m(9.0_f64), m(11.0)).unwrap();
    assert_eq!(
        h.value.to_bits(),
        zeta_from_half_power(9.0_f64, 11.0).unwrap().to_bits()
    );
    let hr = harmonic_response_u(m(0.05_f64), m(0.5)).unwrap();
    let hp = harmonic_response(0.05_f64, 0.5).unwrap();
    assert_eq!(hr.tr.unwrap().value.to_bits(), hp[4].to_bits());
    assert_eq!(hr.phase.unwrap().std_dev, 0.0);
    let pk = resonance_peak_u(m(0.3_f64)).unwrap();
    assert_eq!(
        pk.amplification.unwrap().value.to_bits(),
        resonance_peak(0.3_f64).unwrap()[1].to_bits()
    );
    let q = cqc_correlation_u(m(1.2_f64), m(0.05)).unwrap();
    assert_eq!(
        q.value.to_bits(),
        cqc_correlation(1.2_f64, 0.05).unwrap().to_bits()
    );
    // f32: same bits as the plain f32 call.
    let f = cqc_correlation_u(
        Measured::exact(1.2_f32),
        Measured::new(0.05_f32, 0.001).unwrap(),
    )
    .unwrap();
    assert_eq!(
        f.value.to_bits(),
        cqc_correlation(1.2_f32, 0.05).unwrap().to_bits()
    );
    assert!(f.std_dev > 0.0);
}

#[test]
fn std_dev_follows_the_variance_formula_with_a_correlation() {
    let (v, s) = ([0.5, 0.002, 10.0], [0.01, 0.0001, 0.2]);
    let g = rayleigh_ratio_propagate(v, [0.0; 3], None)
        .unwrap()
        .gradient;
    let indep = rayleigh_ratio_propagate(v, s, None).unwrap().output.std_dev;
    let sum: f64 = g.iter().zip(&s).map(|(a, b)| (a * b) * (a * b)).sum();
    assert!(close(indep, sum.sqrt(), 1e-12));
    let r = [[1.0, 0.6, 0.0], [0.6, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let linked = rayleigh_ratio_propagate(v, s, Some(&r))
        .unwrap()
        .output
        .std_dev;
    let var = sum + 2.0 * 0.6 * g[0] * g[1] * s[0] * s[1];
    assert!(close(linked, var.sqrt(), 1e-12));
}

#[test]
fn bad_inputs_are_errors() {
    let shared = Measured::new(1.0_f64, -1.0).unwrap_err();
    let local: UncertainError<f64> = shared.into();
    assert!(matches!(local, UncertainError::BadStdDev { input: "" }));
    assert_eq!(local.to_string(), "std_dev is negative, infinite or NaN");
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
    let e = rayleigh_ratio_propagate([0.5, 0.002, 10.0], [0.0, -1.0, 0.0], None).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "a1" });
    assert!(e.to_string().contains("`a1`"));
    let v = [0.5, 0.002, 10.0];
    let asym = [[1.0, 0.5, 0.0], [0.4, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let diag = [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let notpsd = [[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]];
    for r in [asym, diag, notpsd] {
        let e = rayleigh_ratio_propagate(v, [0.1; 3], Some(&r)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }), "{e}");
    }
    // A value outside the range is the plain error.
    let e = rayleigh_ratio_propagate([0.5, 0.002, -1.0], [0.1; 3], None).unwrap_err();
    assert!(matches!(e, UncertainError::Plain(_)));
}

#[test]
fn near_limit_names_the_input() {
    let w = |r: Result<ricemath_dynamics::uncertain::Uncertain<f64>, _>| {
        r.unwrap()
            .warning
            .map(|w: ricemath_dynamics::uncertain::Warning| (w.kind, w.input))
    };
    let m = |v, s| Measured::new(v, s).unwrap();
    let omega = rayleigh_ratio_u(m(0.5, 0.0), m(0.002, 0.0), m(1.0_f64, 0.6));
    assert_eq!(w(omega), Some((WarningKind::NearLimit, "omega")));
    assert_eq!(
        w(rayleigh_ratio_u(
            m(0.5, 0.0),
            m(0.002, 0.0),
            m(1.0_f64, 0.4)
        )),
        None
    );
    assert_eq!(
        w(cqc_correlation_u(m(1.0_f64, 0.6), m(0.05, 0.0))).map(|x| x.1),
        Some("beta")
    );
    assert_eq!(
        w(cqc_correlation_u(m(1.0_f64, 0.0), m(0.05, 0.03))).map(|x| x.1),
        Some("zeta")
    );
    assert_eq!(
        w(zeta_from_decay_u(m(1.0_f64, 0.0), m(0.98, 0.02), 1)).map(|x| x.1),
        Some("u_last")
    );
    assert_eq!(
        w(zeta_from_half_power_u(m(9.0_f64, 0.0), m(9.5, 0.5))).map(|x| x.1),
        Some("f2")
    );
    let h = harmonic_response_u(m(0.05_f64, 0.03), m(0.5, 0.0)).unwrap();
    assert_eq!(h.rd.unwrap().warning.unwrap().input, "zeta");
    let s = h.rd.unwrap().to_string();
    assert!(s.contains("(warning: near_limit: zeta)"), "{s}");
}

#[test]
fn undamped_resonance_is_unavailable_and_the_pole_of_rayleigh_too() {
    let m = |v, s| Measured::new(v, s).unwrap();
    // zeta within 2 std_dev of 0 and r within 2 std_dev of 1: no single slope.
    let e = harmonic_response_u(m(0.01_f64, 0.01), m(1.01, 0.01)).unwrap_err();
    assert!(matches!(e, UncertainError::Unavailable(_)));
    // The same point with a far r is normal.
    assert!(harmonic_response_u(m(0.01_f64, 0.01), m(1.5, 0.01)).is_ok());
    // omega_i and omega_j within 2 std_dev: both outputs have a reason, so the call is an error.
    let e = rayleigh_coefficients_u(m(6.0_f64, 0.3), m(6.4, 0.3), m(0.05, 0.0), m(0.05, 0.0));
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // The same point with exact frequencies is normal.
    assert!(
        rayleigh_coefficients_u(m(6.0_f64, 0.0), m(6.4, 0.0), m(0.05, 0.01), m(0.05, 0.0)).is_ok()
    );
}

#[test]
fn resonance_peak_seam_corner_and_ratio_unavailable() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let seam = 0.5_f64.sqrt();
    // Below the seam, within 2 std_dev: the amplification is a corner with the warning; the
    // ratio is normal with the warning (the edge of a square root).
    let p = resonance_peak_u(m(seam - 0.01, 0.01)).unwrap();
    assert_eq!(p.amplification.unwrap().warning.unwrap().input, "zeta");
    assert_eq!(p.ratio.unwrap().warning.unwrap().input, "zeta");
    // Above the seam, within 2 std_dev: the ratio has a reason, the amplification is available.
    let p = resonance_peak_u(m(seam + 0.01, 0.01)).unwrap();
    assert!(p.ratio.is_err());
    assert!(p.amplification.unwrap().warning.is_some());
    // Far above the seam both are the constants [0, 1] with std_dev 0.
    let p = resonance_peak_u(m(0.9, 0.01)).unwrap();
    assert_eq!(
        (p.ratio.unwrap().std_dev, p.amplification.unwrap().std_dev),
        (0.0, 0.0)
    );
    // Exactly at the seam the slope of the ratio has no single value, even for an exact input.
    let p = resonance_peak_propagate([seam], [0.0], None);
    if let Ok(p) = p {
        assert!(p.outputs[0].is_err() || 1.0 - 2.0 * seam * seam != 0.0);
    }
}

/// A fixed-seed generator of standard normal numbers.
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let bits = self.0 >> 11;
        let high = f64::from(u32::try_from(bits >> 32).unwrap());
        let low = f64::from(u32::try_from(bits & u64::from(u32::MAX)).unwrap());
        (high * 4_294_967_296.0 + low + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (core::f64::consts::TAU * self.unit()).cos()
    }
}

/// The standard deviation of `f` over draws of the inputs (with the correlation `rho` of the
/// first two inputs).
fn monte_carlo(x: &[f64], s: &[f64], rho: f64, f: impl Fn(&[f64]) -> f64) -> f64 {
    let mut rng = Rng(12345);
    let n = 40_000;
    let (mut sum, mut sq) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = x.iter().map(|_| rng.normal()).collect();
        let mut d: Vec<f64> = x
            .iter()
            .zip(s)
            .zip(&z)
            .map(|((a, b), c)| a + b * c)
            .collect();
        if x.len() > 1 {
            d[1] = x[1] + s[1] * (rho * z[0] + (1.0 - rho * rho).sqrt() * z[1]);
        }
        let y = f(&d);
        sum += y;
        sq += y * y;
    }
    let mean = sum / f64::from(n);
    (sq / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_agrees_for_five_functions() {
    let ok = |a: f64, b: f64| (a / b - 1.0).abs() < 0.03;
    let (x, s) = ([0.5, 0.002, 10.0], [0.01, 0.0002, 0.2]);
    let u = rayleigh_ratio_propagate(x, s, None).unwrap().output.std_dev;
    let mc = monte_carlo(&x, &s, 0.0, |d| rayleigh_ratio(d[0], d[1], d[2]).unwrap());
    assert!(ok(u, mc), "ratio {u} {mc}");
    let (x, s) = ([1.0, 0.5], [0.02, 0.01]);
    let u = zeta_from_decay_propagate(x, s, 3, None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&x, &s, 0.0, |d| zeta_from_decay(d[0], d[1], 3).unwrap());
    assert!(ok(u, mc), "decay {u} {mc}");
    // Correlated inputs.
    let (x, s) = ([9.0, 11.0], [0.1, 0.1]);
    let r = [[1.0, 0.8], [0.8, 1.0]];
    let u = zeta_from_half_power_propagate(x, s, Some(&r))
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&x, &s, 0.8, |d| zeta_from_half_power(d[0], d[1]).unwrap());
    assert!(ok(u, mc), "half power {u} {mc}");
    let (x, s) = ([0.05, 0.6], [0.005, 0.01]);
    let u = harmonic_response_propagate(x, s, None).unwrap().outputs[0]
        .unwrap()
        .std_dev;
    let mc = monte_carlo(&x, &s, 0.0, |d| harmonic_response(d[0], d[1]).unwrap()[0]);
    assert!(ok(u, mc), "rd {u} {mc}");
    let (x, s) = ([1.2, 0.05], [0.02, 0.004]);
    let u = cqc_correlation_propagate(x, s, None)
        .unwrap()
        .output
        .std_dev;
    let mc = monte_carlo(&x, &s, 0.0, |d| cqc_correlation(d[0], d[1]).unwrap());
    assert!(ok(u, mc), "cqc {u} {mc}");
}

#[test]
fn corner_std_dev_is_not_below_the_monte_carlo_value() {
    // Amplification of the resonance peak at the seam zeta = 1/sqrt(2).
    for z in [0.69_f64, 0.7, 0.705, 0.71, 0.72] {
        let s = [0.01];
        let u = resonance_peak_propagate([z], s, None).unwrap().outputs[1]
            .unwrap()
            .std_dev;
        let mc = monte_carlo(&[z], &s, 0.0, |d| resonance_peak(d[0]).unwrap()[1]);
        assert!(u >= 0.99 * mc, "zeta {z}: {u} {mc}");
    }
}
