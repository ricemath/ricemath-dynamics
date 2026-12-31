//! SVERIF-2: fresh oracle points and the edge checks of docs/sverif/dod.md.
//! Given inputs that are not in the fixtures, when the crate runs, then it matches the oracle.

mod common;

use common::Case;
use ricemath_dynamics::damping::{
    rayleigh_coefficients, rayleigh_ratio, zeta_from_decay, zeta_from_half_power,
};
use ricemath_dynamics::pulse::step_response;
use ricemath_dynamics::{
    Error, Float, Sdof, central_difference, free_response, harmonic_response, newmark,
    resonance_peak, srss,
};

const POINTS: &str = include_str!("sverif/generated/fresh_points.tsv");

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse::<f64>().unwrap()).collect()
}

/// A whole number of cycles, written as a float in the tsv (`1` prints as `1`).
fn cycles(v: f64) -> u32 {
    v.to_string().parse().unwrap()
}

fn eval<T: Float>(f: &str, a: &[f64]) -> Result<Vec<T>, Error<T>> {
    let x = |i: usize| T::from_f64(a[i]);
    Ok(match f {
        "free_response" => free_response(&Sdof::new(x(0), x(1))?, x(2), x(3), x(4))?.to_vec(),
        "harmonic_response" => harmonic_response(x(0), x(1))?.to_vec(),
        "resonance_peak" => resonance_peak(x(0))?.to_vec(),
        "step_response" => step_response(&Sdof::new(x(0), x(1))?, x(2))?.to_vec(),
        "rectangular_pulse_response" => {
            rectangular_pulse_response(&Sdof::new(x(0), x(1))?, x(2), x(3))?.to_vec()
        }
        "ramp_step_response" => ramp_step_response(&Sdof::new(x(0), x(1))?, x(2), x(3))?.to_vec(),
        "rayleigh_ratio" => vec![rayleigh_ratio(x(0), x(1), x(2))?],
        "zeta_from_decay" => vec![zeta_from_decay(x(0), x(1), cycles(a[2]))?],
        "zeta_from_half_power" => vec![zeta_from_half_power(x(0), x(1))?],
        "rayleigh_coefficients" => rayleigh_coefficients(x(0), x(1), x(2), x(3))?.to_vec(),
        _ => panic!("unknown function {f}"),
    })
}

/// Route O bound `k eps scale`, k = 64, scale the largest absolute oracle value of the row.
fn fresh<T: Float>() -> usize {
    let mut rows = 0;
    for line in POINTS
        .lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').count() == 4)
    {
        let c: Vec<&str> = line.split('\t').collect();
        let (args, want) = (list(c[1]), list(c[2]));
        let mut scale = vec![want.iter().fold(0.0_f64, |m, v| m.max(v.abs())); want.len()];
        if c[0] == "free_response" {
            // The scale of spec/free.yaml: (|u0| + |v0| / omega)(1 + omega t) times 1, omega + 2 sigma, omega^2 + 2 sigma omega.
            let (w, z) = (args[0], args[1]);
            let base = (args[2].abs() + args[3].abs() / w) * (1.0 + w * args[4]);
            scale = vec![
                base,
                base * (w + 2.0 * z * w),
                base * (w * w + 2.0 * z * w * w),
            ];
        }
        // The oracle comes from f64 inputs that are exact in f32. rayleigh_coefficients takes
        // (omega_i, zeta_i, omega_j, zeta_j) in the file and (omega_i, omega_j, zeta_i, zeta_j) in the crate.
        let a = if c[0] == "rayleigh_coefficients" {
            vec![args[0], args[2], args[1], args[3]]
        } else {
            args
        };
        let got = eval::<T>(c[0], &a).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        for ((g, w), sc) in got.iter().zip(&want).zip(&scale) {
            let err = (g.to_f64() - w).abs();
            // A value below the smallest normal number of the type may round to zero.
            let bound = 64.0 * T::EPSILON.to_f64() * sc + T::MIN_POSITIVE.to_f64();
            assert!(
                err <= bound,
                "{} {:?}: got {} want {w} err {err} bound {bound}",
                c[0],
                a,
                g.to_f64()
            );
        }
        rows += 1;
    }
    rows
}

#[test]
fn fresh_points_header_and_count() {
    let first = POINTS.lines().next().unwrap();
    assert!(first.starts_with("# generator: tools/sverif/fresh_points.py 2026-"));
    assert!(first.contains(" mpmath 1."));
    assert!(POINTS.lines().filter(|l| !l.starts_with('#')).count() >= 30);
}

#[test]
fn fresh_points_f64() {
    assert_eq!(fresh::<f64>(), 170);
}

#[test]
fn fresh_points_f32() {
    assert_eq!(fresh::<f32>(), 170);
}

/// Given the fresh file, then each core function has ten rows, and `free_response` ten per zeta.
#[test]
fn fresh_points_ten_per_function() {
    let rows: Vec<Vec<&str>> = POINTS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() == 4)
        .collect();
    let count = |f: &dyn Fn(&[&str]) -> bool| rows.iter().filter(|c| f(c)).count();
    for name in [
        "harmonic_response",
        "resonance_peak",
        "step_response",
        "rectangular_pulse_response",
        "ramp_step_response",
        "rayleigh_ratio",
        "zeta_from_decay",
        "zeta_from_half_power",
        "rayleigh_coefficients",
    ] {
        assert!(count(&|c| c[0] == name) >= 10, "{name}");
    }
    // Group free_response by its damping ratio: eight ratios from 0 to 1e4, ten rows each.
    let mut by_zeta = std::collections::BTreeMap::new();
    for c in rows.iter().filter(|c| c[0] == "free_response") {
        *by_zeta.entry(list(c[1])[1].to_bits()).or_insert(0) += 1;
    }
    assert_eq!(by_zeta.len(), 8);
    assert!(by_zeta.values().all(|&n| n >= 10), "{by_zeta:?}");
    assert_eq!(
        by_zeta
            .keys()
            .map(|&b| f64::from_bits(b))
            .fold(0.0, f64::max),
        1e4
    );
}

fn scan_rows(name: &str) -> Vec<(Vec<f64>, Vec<f64>)> {
    let rows: Vec<_> = POINTS
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() == 5 && c[0] == name && c[4] == "scan")
        .map(|c| (list(c[1]), list(c[2])))
        .collect();
    assert_eq!(rows.len(), 10, "{name}");
    rows
}

fn near(got: f64, want: f64, bound: f64, what: &str) {
    let err = (got - want).abs();
    assert!(
        err <= bound,
        "{what}: got {got} want {want} err {err} bound {bound}"
    );
}

/// D4.3: a golden-section scan of the amplitude agrees with `resonance_peak`.
/// D4.4: a grid and golden-section scan of the step response agrees with `step_response`.
/// D4.9: a bisection scan for the half-power points agrees with `zeta_from_half_power`.
fn independent_scans<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let t = T::from_f64;
    for (a, v) in scan_rows("scan_peak") {
        let got = resonance_peak(t(a[0])).unwrap();
        near(got[0].to_f64(), v[0], 64.0 * eps * v[0], "D4.3 peak ratio");
        near(
            got[1].to_f64(),
            v[1],
            64.0 * eps * v[1],
            "D4.3 peak amplitude",
        );
    }
    for (a, v) in scan_rows("scan_step") {
        let (w, z) = (a[0], a[1]);
        let got = step_response(&Sdof::new(t(w), t(z)).unwrap(), t(v[0])).unwrap();
        // The scale of spec/free.yaml with u0 = -1, v0 = 0.
        let base = 1.0 + w * v[0];
        near(got[0].to_f64(), v[1], 64.0 * eps * base, "D4.4 overshoot");
        near(
            got[1].to_f64(),
            0.0,
            64.0 * eps * base * (w + 2.0 * z * w),
            "D4.4 velocity at the peak",
        );
        assert!(v[1] > 1.0, "D4.4 an underdamped step overshoots");
    }
    let col = if T::EPSILON.to_f64() > 1e-10 { 3 } else { 2 };
    for (a, v) in scan_rows("scan_half_power") {
        let got = zeta_from_half_power(t(v[0]), t(v[1])).unwrap().to_f64();
        near(
            got,
            v[col],
            64.0 * eps * v[col] + T::MIN_POSITIVE.to_f64(),
            "D4.9 half power",
        );
        // The scanned points give back the damping of the scan within the f64 rounding of r1, r2.
        near(v[2], a[0], 1e-12 * a[0] / (v[1] - v[0]), "D4.9 scan zeta");
    }
}

#[test]
fn independent_scans_f64() {
    independent_scans::<f64>();
}

#[test]
fn independent_scans_f32() {
    independent_scans::<f32>();
}

#[test]
fn fixture_replay_helper_runs() {
    let step = |c: &Case| -> Result<Vec<f64>, Error<f64>> {
        Ok(step_response(&Sdof::new(c.arg(0), c.arg(1))?, c.arg(2))?.to_vec())
    };
    assert!(common::replay::<f64, _>("step_response", "-", step).rows > 0);
}

fn name_of<T>(r: Result<impl Sized, Error<T>>) -> &'static str {
    match r.err() {
        Some(Error::InvalidInput { name, .. }) => name,
        Some(Error::Unstable { .. }) => "Unstable",
        Some(_) => "other",
        None => "ok",
    }
}

#[test]
fn time_zero_returns_initial_state_exactly() {
    let s = Sdof::new(3.0_f64, 0.1).unwrap();
    let [u, v, a] = free_response(&s, 0.7, -1.3, 0.0).unwrap();
    assert_eq!((u, v), (0.7, -1.3));
    let want = -2.0 * 0.1 * 3.0 * -1.3 - 9.0 * 0.7;
    assert!((a - want).abs() <= 16.0 * f64::EPSILON * want.abs());
}

#[test]
fn zero_damping_resonance_is_an_error() {
    assert_eq!(name_of(harmonic_response(0.0_f64, 1.0)), "r");
    assert!(harmonic_response(0.0_f64, 0.5).unwrap()[0].is_finite());
    assert_eq!(name_of(resonance_peak(0.0_f64)), "zeta");
}

#[test]
fn damping_helpers_reject_bad_inputs() {
    assert_eq!(
        name_of(rayleigh_coefficients(2.0_f64, 2.0, 0.05, 0.05)),
        "omega_j"
    );
    assert_eq!(name_of(zeta_from_decay(1.0_f64, 2.0, 1)), "u_last");
    assert_eq!(name_of(zeta_from_decay(1.0_f64, 0.0, 1)), "u_last");
    assert_eq!(name_of(zeta_from_decay(1.0_f64, 0.5, 0)), "cycles");
    assert_eq!(name_of(zeta_from_half_power(2.0_f64, 1.0)), "f2");
}

#[test]
fn constructors_at_the_ends() {
    assert!(Sdof::new(2.0_f64, 0.0).is_ok());
    assert!(Sdof::new(2.0_f64, 1e4).is_ok());
    assert_eq!(name_of(Sdof::new(f64::INFINITY, 0.1)), "omega");
    assert_eq!(name_of(Sdof::new(f64::NAN, 0.1)), "omega");
}

#[test]
fn subnormal_omega_is_rejected() {
    assert_eq!(name_of(Sdof::new(f64::MIN_POSITIVE / 2.0, 0.1)), "omega");
    assert_eq!(name_of(Sdof::new(f32::MIN_POSITIVE / 2.0, 0.1)), "omega");
}

#[test]
fn first_bad_argument_is_named() {
    let s = Sdof::new(1.0_f64, 0.1).unwrap();
    assert_eq!(name_of(free_response(&s, f64::NAN, f64::NAN, -1.0)), "u0");
    assert_eq!(name_of(free_response(&s, 0.0, f64::NAN, -1.0)), "v0");
    assert_eq!(name_of(harmonic_response(-1.0_f64, -1.0)), "zeta");
}

#[test]
fn central_difference_stability_boundary() {
    let s = Sdof::new(2.0_f64, 0.0).unwrap();
    let mut out = [[0.0; 3]; 3];
    let p = [0.0; 3];
    let below = 1.0 - f64::EPSILON;
    assert!(central_difference(&s, below, &p, [1.0, 0.0], &mut out).is_ok());
    match central_difference(&s, 1.0, &p, [1.0, 0.0], &mut out) {
        Err(Error::Unstable { limit }) => {
            assert!((limit - 1.0).abs() < 1e-12 || (limit - 2.0).abs() < 1e-12);
        }
        other => panic!("{other:?}"),
    }
    let above = 1.0 + f64::EPSILON;
    assert_eq!(
        name_of(central_difference(&s, above, &p, [1.0, 0.0], &mut out)),
        "Unstable"
    );
}

#[test]
fn time_history_one_sample_and_bad_out() {
    let s = Sdof::new(2.0_f64, 0.05).unwrap();
    let mut one = [[9.0; 3]];
    newmark(&s, 0.5, 0.25, 0.01, &[0.3], [0.2, 0.4], &mut one).unwrap();
    assert_eq!(one[0][..2], [0.2, 0.4]);
    let want = 0.3 - 2.0 * 0.05 * 2.0 * 0.4 - 4.0 * 0.2;
    assert!((one[0][2] - want).abs() < 1e-14);
    let mut small = [[7.0; 3]; 2];
    assert_eq!(
        name_of(newmark(
            &s,
            0.5,
            0.25,
            0.01,
            &[0.0; 3],
            [0.0, 0.0],
            &mut small
        )),
        "out"
    );
    assert_eq!(small, [[7.0; 3]; 2]);
    assert_eq!(
        name_of(newmark(&s, 0.5, 0.25, 0.01, &[], [0.0, 0.0], &mut small)),
        "p"
    );
    assert_eq!(small, [[7.0; 3]; 2]);
}

#[test]
fn srss_does_not_overflow_or_underflow_in_f32() {
    let big = srss(&[1e30_f32, 1e30]).unwrap();
    assert!((big / 1e30 - 2.0_f32.sqrt()).abs() < 1e-6, "{big}");
    let small = srss(&[1e-30_f32, 1e-30]).unwrap();
    assert!((small / 1e-30 - 2.0_f32.sqrt()).abs() < 1e-6, "{small}");
}

// F2 of docs/sverif/report.md: checks of the statements that SVERIF-2 skipped.
// Route P: each expected value is computed in the test from the closed form or the property.

use ricemath_dynamics::spectrum::yield_strength_for_ductility;
use ricemath_dynamics::{
    cqc, cqc_correlation, modes, modes_work_len, participation, piecewise_exact, piecewise_peak,
    ramp_step_response, rectangular_pulse_response, response_spectrum,
};

fn sdof(w: f64, z: f64) -> Sdof<f64> {
    Sdof::new(w, z).unwrap()
}

/// A deterministic generator in [0, 1) for the test systems (not an oracle value).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) / 4_294_967_296.0
    }
}

/// A symmetric positive definite `k` and `m` of order `n`, row by row.
fn system(n: usize, g: &mut Lcg) -> (Vec<f64>, Vec<f64>) {
    let mut spd = |shift: f64| {
        let b: Vec<f64> = (0..n * n).map(|_| g.next() - 0.5).collect();
        let mut a = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] = (0..n).map(|r| b[r * n + i] * b[r * n + j]).sum::<f64>();
            }
            a[i * n + i] += shift;
        }
        a
    };
    let k = spd(1.0);
    let m = spd(0.5);
    (k, m)
}

fn solve(k: &[f64], m: &[f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let (mut o, mut phi) = (vec![0.0; n], vec![0.0; n * n]);
    let mut work = vec![0.0; modes_work_len(n)];
    modes(k, m, n, &mut o, &mut phi, &mut work).unwrap();
    (o, phi)
}

fn mul(a: &[f64], x: &[f64], n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| (0..n).map(|j| a[i * n + j] * x[j]).sum())
        .collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / (a.abs().max(b.abs()).max(1e-300))
}

#[test]
fn d2_5_pulse_functions_match_step_superposition() {
    for &z in &[0.0, 0.05, 1.0, 2.0] {
        let s = sdof(3.0, z);
        for k in 1..=10 {
            let (td, t) = (0.4, 0.4 + 0.37 * f64::from(k));
            let rect = rectangular_pulse_response(&s, td, t).unwrap();
            let a = step_response(&s, t).unwrap();
            let b = step_response(&s, t - td).unwrap();
            assert!(
                (rect[0] - (a[0] - b[0])).abs() < 1e-12,
                "rect u z={z} t={t}"
            );
            assert!(
                (rect[1] - (a[1] - b[1])).abs() < 1e-12,
                "rect v z={z} t={t}"
            );
            // Before td the pulse is the step.
            let early = rectangular_pulse_response(&s, 5.0, 0.3 * f64::from(k)).unwrap();
            let step = step_response(&s, 0.3 * f64::from(k)).unwrap();
            assert!((early[0] - step[0]).abs() < 1e-12 && (early[1] - step[1]).abs() < 1e-12);
        }
    }
}

#[test]
fn d2_5_d2_8_ramp_equals_exact_piecewise_run_for_a_linear_load() {
    // The ramp load is linear between samples, so piecewise_exact is exact for it.
    for &z in &[0.0, 0.05, 1.0, 2.0] {
        let (w, tr) = (3.0, 1.0);
        let s = sdof(w, z);
        let dt = tr / 10.0;
        let p: Vec<f64> = (0..=30)
            .map(|i| w * w * (f64::from(i) * dt / tr).min(1.0))
            .collect();
        let mut out = vec![[0.0; 3]; p.len()];
        piecewise_exact(&s, dt, &p, [0.0, 0.0], &mut out).unwrap();
        for (i, row) in (0_u32..).zip(out.iter()).skip(1) {
            let r = ramp_step_response(&s, tr, f64::from(i) * dt).unwrap();
            assert!(
                (row[0] - r[0]).abs() < 1e-10,
                "z={z} i={i} {} {}",
                row[0],
                r[0]
            );
            assert!((row[1] - r[1]).abs() < 1e-9, "z={z} i={i} v");
        }
    }
}

#[test]
fn d2_8_piecewise_exact_undamped_linear_load_closed_form() {
    let (w, c, dt) = (2.0, 0.7, 0.1);
    let s = sdof(w, 0.0);
    let p: Vec<f64> = (0..40).map(|i| c * f64::from(i) * dt).collect();
    let mut out = vec![[0.0; 3]; p.len()];
    piecewise_exact(&s, dt, &p, [0.0, 0.0], &mut out).unwrap();
    for (i, row) in (0_u32..).zip(out.iter()) {
        let t = f64::from(i) * dt;
        let u = c / (w * w) * (t - (w * t).sin() / w);
        assert!((row[0] - u).abs() < 1e-12, "i={i}");
    }
}

/// The Newmark recurrence of the stub doc in incremental form, written for this test.
fn newmark_run(
    w: f64,
    z: f64,
    gam: f64,
    beta: f64,
    dt: f64,
    p: &[f64],
    init: [f64; 2],
) -> Vec<[f64; 2]> {
    let c = 2.0 * z * w;
    let (mut u, mut v) = (init[0], init[1]);
    let mut a = p[0] - c * v - w * w * u;
    let kh = w * w + gam / (beta * dt) * c + 1.0 / (beta * dt * dt);
    let mut res = vec![[u, v]];
    for &pi in &p[1..] {
        let ph = pi
            + (1.0 / (beta * dt * dt) + gam * c / (beta * dt)) * u
            + (1.0 / (beta * dt) + (gam / beta - 1.0) * c) * v
            + ((0.5 / beta - 1.0) + dt * c * (gam / (2.0 * beta) - 1.0)) * a;
        let un = ph / kh;
        let vn = gam / (beta * dt) * (un - u)
            + (1.0 - gam / beta) * v
            + dt * (1.0 - gam / (2.0 * beta)) * a;
        let an = (un - u) / (beta * dt * dt) - v / (beta * dt) - (0.5 / beta - 1.0) * a;
        (u, v, a) = (un, vn, an);
        res.push([u, v]);
    }
    res
}

#[test]
fn d2_6_newmark_equals_its_recurrence() {
    for &(gam, beta) in &[(0.5, 0.25), (0.5, 1.0 / 6.0), (0.6, 0.3)] {
        let (w, z, dt) = (2.5, 0.07, 0.05);
        let s = sdof(w, z);
        let mut g = Lcg(7);
        let p: Vec<f64> = (0..40).map(|_| g.next() - 0.5).collect();
        let mut out = vec![[0.0; 3]; p.len()];
        newmark(&s, gam, beta, dt, &p, [0.3, -0.2], &mut out).unwrap();
        assert!((out[0][2] - (p[0] + 0.2 * 2.0 * z * w - w * w * 0.3)).abs() < 1e-12);
        let want = newmark_run(w, z, gam, beta, dt, &p, [0.3, -0.2]);
        for (i, (row, w2)) in out.iter().zip(&want).enumerate() {
            assert!((row[0] - w2[0]).abs() < 1e-9, "{gam} {beta} i={i}");
            assert!((row[1] - w2[1]).abs() < 1e-8, "{gam} {beta} i={i}");
        }
    }
}

#[test]
fn d2_7_central_difference_start_value_and_recurrence() {
    let (w, dt) = (2.0, 0.1);
    let s = sdof(w, 0.0);
    let mut out = [[0.0; 3]; 12];
    central_difference(&s, dt, &[0.0; 12], [0.4, 0.9], &mut out).unwrap();
    assert!((out[0][2] - (-w * w * 0.4)).abs() < 1e-14);
    let sd = sdof(w, 0.1);
    let mut o2 = [[0.0; 3]; 3];
    central_difference(&sd, dt, &[0.5; 3], [0.4, 0.9], &mut o2).unwrap();
    assert!((o2[0][2] - (0.5 - 2.0 * 0.1 * w * 0.9 - w * w * 0.4)).abs() < 1e-14);
    for i in 1..11 {
        let next = 2.0 * out[i][0] - out[i - 1][0] + dt * dt * (-w * w * out[i][0]);
        assert!((out[i + 1][0] - next).abs() < 1e-12, "i={i}");
    }
}

#[test]
fn d2_9_piecewise_peak_is_the_maximum_of_exact_u() {
    for &z in &[0.0, 0.05, 1.0] {
        let s = sdof(4.0, z);
        let mut g = Lcg(11);
        let p: Vec<f64> = (0..60).map(|_| g.next() * 2.0 - 1.0).collect();
        let mut out = vec![[0.0; 3]; p.len()];
        piecewise_exact(&s, 0.05, &p, [0.0, 0.0], &mut out).unwrap();
        let peak = out.iter().fold(0.0_f64, |m, r| m.max(r[0].abs()));
        let got = piecewise_peak(&s, 0.05, &p).unwrap();
        assert!((got - peak).abs() <= 1e-12 * peak, "z={z}");
    }
}

#[test]
fn d2_10_response_spectrum_identities() {
    let mut g = Lcg(5);
    let ag: Vec<f64> = (0..200).map(|_| g.next() - 0.5).collect();
    let periods = [0.02, 0.1, 0.5, 1.0, 3.0, 10.0];
    let mut out = [[0.0; 3]; 6];
    response_spectrum(&ag, 0.01, 0.05, &periods, &mut out).unwrap();
    for (&t, row) in periods.iter().zip(&out) {
        let w = core::f64::consts::TAU / t;
        let sd = piecewise_peak(&sdof(w, 0.05), 0.01, &ag).unwrap();
        assert!((row[0] - sd).abs() <= 1e-12 * sd);
        assert!(rel(row[1], w * row[0]) < 1e-12 && rel(row[2], w * w * row[0]) < 1e-12);
    }
}

#[test]
fn d2_13_d3_17_d3_18_d4_5_modes_identities() {
    let mut g = Lcg(99);
    for n in 1..=6 {
        for _ in 0..4 {
            let (k, m) = system(n, &mut g);
            let (o, phi) = solve(&k, &m, n);
            for j in 0..n {
                let pj = &phi[j * n..(j + 1) * n];
                assert!(o[j] > 0.0 && (j == 0 || o[j] >= o[j - 1]), "order n={n}");
                let (kp, mp) = (mul(&k, pj, n), mul(&m, pj, n));
                let scale = kp.iter().fold(0.0_f64, |a, x| a.max(x.abs()));
                for i in 0..n {
                    assert!(
                        (kp[i] - o[j] * mp[i]).abs() <= 1e-9 * scale,
                        "residual n={n}"
                    );
                }
                for i in 0..n {
                    let pi = &phi[i * n..(i + 1) * n];
                    let (mm, kk) = (dot(pi, &mp), dot(pi, &kp));
                    let d = if i == j { 1.0 } else { 0.0 };
                    assert!((mm - d).abs() < 1e-9, "M-orth n={n}");
                    assert!((kk - o[j] * d).abs() < 1e-8 * o[j].max(1.0), "K-orth n={n}");
                }
                // The sign rule of D8.
                let big = pj.iter().fold(0.0_f64, |a, x| a.max(x.abs()));
                let first = pj.iter().find(|x| 2.0 * x.abs() >= big).unwrap();
                assert!(*first > 0.0, "sign rule n={n}");
            }
        }
    }
}

#[test]
fn d3_17_modes_n1_and_repeated_frequencies() {
    let (o, phi) = solve(&[8.0], &[2.0], 1);
    assert!(rel(o[0], 4.0) < 1e-14 && rel(phi[0], 1.0 / 2.0_f64.sqrt()) < 1e-14);
    // Identical stories: K = 3 I, M = 1.5 I gives a repeated omega2 and a diagonal K.
    let n = 3;
    let mut k = vec![0.0; 9];
    let mut m = vec![0.0; 9];
    for i in 0..n {
        k[i * n + i] = 3.0;
        m[i * n + i] = 1.5;
    }
    let (o, phi) = solve(&k, &m, n);
    assert!(o.iter().all(|&x| rel(x, 2.0) < 1e-14));
    for i in 0..n {
        for j in 0..n {
            let mm = dot(
                &phi[i * n..(i + 1) * n],
                &mul(&m, &phi[j * n..(j + 1) * n], n),
            );
            assert!((mm - if i == j { 1.0 } else { 0.0 }).abs() < 1e-13);
        }
    }
}

#[test]
fn d2_14_modes_work_length() {
    assert_eq!(modes_work_len(4), 48);
    let (k, m) = ([2.0, 0.0, 0.0, 3.0], [1.0, 0.0, 0.0, 1.0]);
    let (mut o, mut phi) = ([0.0; 2], [0.0; 4]);
    let mut work = vec![0.0; modes_work_len(2)];
    assert!(modes(&k, &m, 2, &mut o, &mut phi, &mut work).is_ok());
    let mut short = vec![0.0; modes_work_len(2) - 1];
    assert_eq!(
        name_of(modes(&k, &m, 2, &mut o, &mut phi, &mut short)),
        "work"
    );
}

#[test]
fn d2_15_d4_7_participation_and_completeness() {
    let mut g = Lcg(3);
    for n in 1..=5 {
        let (k, m) = system(n, &mut g);
        let (_, phi) = solve(&k, &m, n);
        let r: Vec<f64> = (0..n).map(|_| g.next() + 0.5).collect();
        let mut rebuilt = vec![0.0; n];
        let mut sum_g2 = 0.0;
        for j in 0..n {
            let pj = &phi[j * n..(j + 1) * n];
            let [gam, meff] = participation(&m, n, pj, &r).unwrap();
            let lj = dot(pj, &mul(&m, &r, n));
            assert!(rel(gam, lj / dot(pj, &mul(&m, pj, n))) < 1e-12);
            assert!(rel(meff, gam * lj) < 1e-12);
            sum_g2 += gam * gam;
            for i in 0..n {
                rebuilt[i] += gam * pj[i];
            }
        }
        for i in 0..n {
            assert!((rebuilt[i] - r[i]).abs() < 1e-9, "rebuild n={n}");
        }
        // phi^T M phi = 1, so the sum of Gamma^2 is r^T M r.
        assert!(rel(sum_g2, dot(&r, &mul(&m, &r, n))) < 1e-9);
    }
}

#[test]
fn d2_16_d4_10_d4_11_srss_cqc_correlation() {
    let r = [1.5, -0.7, 2.0, 0.3];
    let want = r.iter().map(|x| x * x).sum::<f64>().sqrt();
    assert!(rel(srss(&r).unwrap(), want) < 1e-14);
    let z: f64 = 0.05;
    for &b in &[0.3, 0.8, 1.0, 1.2, 2.5] {
        let rho = cqc_correlation(b, z).unwrap();
        let d = (1.0 - b * b).powi(2) + 4.0 * z * z * b * (1.0 + b).powi(2);
        let f = 8.0 * z * z * (1.0 + b) * b.powf(1.5) / d;
        assert!(rel(rho, f) < 1e-12 && (0.0..=1.0 + 1e-12).contains(&rho));
        assert!(rel(rho, cqc_correlation(1.0 / b, z).unwrap()) < 1e-12);
    }
    assert_eq!(cqc_correlation(1.0_f64, z).unwrap(), 1.0);
    // Equal frequencies: cqc is the absolute sum; well separated modes tend to srss.
    assert!(rel(cqc(&[1.0, 2.0], &[3.0, 3.0], z).unwrap(), 3.0) < 1e-12);
    let w = [1.0, 3.0, 9.0, 27.0];
    let c = cqc(&r, &w, 0.01).unwrap();
    assert!(rel(c, want) < 2e-3, "{c} {want}");
    // Order of the modes does not change either value; a scale a scales both by |a|.
    let (w2, r2) = ([27.0, 1.0, 9.0, 3.0], [0.3, 1.5, 2.0, -0.7]);
    assert!(rel(cqc(&r2, &w2, z).unwrap(), cqc(&r, &w, z).unwrap()) < 1e-12);
    assert!(rel(srss(&r2).unwrap(), want) < 1e-14);
    let scaled: Vec<f64> = r.iter().map(|x| -2.5 * x).collect();
    assert!(rel(srss(&scaled).unwrap(), 2.5 * want) < 1e-14);
    assert!(rel(cqc(&scaled, &w, z).unwrap(), 2.5 * cqc(&r, &w, z).unwrap()) < 1e-12);
}

#[test]
fn d3_6_modes_names_the_first_bad_column() {
    for (n, bad) in [(3, 0), (3, 1), (3, 2), (5, 4)] {
        let mut m = vec![0.0; n * n];
        let mut k = vec![0.0; n * n];
        for i in 0..n {
            m[i * n + i] = if i == bad { 0.0 } else { 1.0 };
            k[i * n + i] = 1.0;
        }
        let (mut o, mut phi, mut w) = (vec![0.0; n], vec![0.0; n * n], vec![0.0; 3 * n * n]);
        assert_eq!(
            modes(&k, &m, n, &mut o, &mut phi, &mut w),
            Err(Error::NotPositiveDefinite { column: bad })
        );
        m[bad * n + bad] = -1.0;
        assert_eq!(
            modes(&k, &m, n, &mut o, &mut phi, &mut w),
            Err(Error::NotPositiveDefinite { column: bad })
        );
    }
}

#[test]
fn d3_7_modes_converges_on_random_systems() {
    // No input that needs more than 30 sweeps was found: 300 systems, n up to 6, all Ok.
    let mut g = Lcg(2024);
    for i in 0..300 {
        let n = 1 + i % 6;
        let (k, m) = system(n, &mut g);
        let (mut o, mut phi) = (vec![0.0; n], vec![0.0; n * n]);
        let mut w = vec![0.0; modes_work_len(n)];
        assert!(
            modes(&k, &m, n, &mut o, &mut phi, &mut w).is_ok(),
            "system {i}"
        );
    }
}

#[test]
fn d3_8_each_error_variant_is_reachable() {
    let s = sdof(2.0, 0.1);
    assert!(matches!(
        free_response(&s, 0.0, 0.0, -1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    let mut out = [[0.0; 3]; 2];
    assert!(matches!(
        central_difference(&s, 5.0, &[0.0; 2], [0.0; 2], &mut out),
        Err(Error::Unstable { .. })
    ));
    let (mut o, mut phi, mut w) = ([0.0], [0.0], [0.0; 3]);
    assert!(matches!(
        modes(&[1.0], &[0.0], 1, &mut o, &mut phi, &mut w),
        Err(Error::NotPositiveDefinite { column: 0 })
    ));
    // A zero record gives a zero elastic response, so the yield search does not converge.
    let mut scratch = [[0.0; 4]; 3];
    assert!(matches!(
        yield_strength_for_ductility(&s, 2.0, 0.0, 0.01, &[0.0; 3], &mut scratch),
        Err(Error::NotConverged { .. })
    ));
}

#[test]
fn d3_9_free_response_is_continuous_across_critical_damping() {
    let zs = [1.0 - 2.0_f64.powi(-40), 1.0, 1.0 + 1e-9];
    for &t in &[0.3, 1.3, 4.0] {
        let r: Vec<[f64; 3]> = zs
            .iter()
            .map(|&z| free_response(&sdof(2.0, z), 0.7, -0.4, t).unwrap())
            .collect();
        for pair in r.windows(2) {
            for c in 0..3 {
                assert!(
                    (pair[0][c] - pair[1][c]).abs() < 1e-6,
                    "t={t} c={c} {pair:?}"
                );
            }
        }
    }
}

type Run = fn(&Sdof<f64>, &[f64], [f64; 2], &mut [[f64; 3]]) -> Result<(), Error<f64>>;

type Outcome = Result<Vec<f64>, Error<f64>>;

/// The scalar-input functions, each with its arguments `a` (four values).
fn scalar_calls(a: [f64; 4]) -> Vec<(&'static str, Outcome)> {
    let with = |f: &dyn Fn(&Sdof<f64>) -> Outcome| Sdof::new(a[0], a[1]).and_then(|s| f(&s));
    vec![
        (
            "free_response",
            with(&|s| free_response(s, a[2], a[3], 0.5).map(|v| v.to_vec())),
        ),
        (
            "step_response",
            with(&|s| step_response(s, a[2]).map(|v| v.to_vec())),
        ),
        (
            "rectangular_pulse_response",
            with(&|s| rectangular_pulse_response(s, a[2], a[3]).map(|v| v.to_vec())),
        ),
        (
            "ramp_step_response",
            with(&|s| ramp_step_response(s, a[2], a[3]).map(|v| v.to_vec())),
        ),
        (
            "harmonic_response",
            harmonic_response(a[1], a[2]).map(|v| v.to_vec()),
        ),
        ("resonance_peak", resonance_peak(a[1]).map(|v| v.to_vec())),
        (
            "rayleigh_ratio",
            rayleigh_ratio(a[0], a[1], a[2]).map(|v| vec![v]),
        ),
        (
            "zeta_from_half_power",
            zeta_from_half_power(a[2], a[3]).map(|v| vec![v]),
        ),
        (
            "cqc_correlation",
            cqc_correlation(a[1], a[2]).map(|v| vec![v]),
        ),
    ]
}

#[test]
fn d3_2_special_values_never_panic_or_give_nan() {
    let specials = [
        0.0,
        -1.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE / 2.0,
        f64::MAX,
    ];
    for &x in &specials {
        for pos in 0..4 {
            let mut a = [2.0, 0.1, 0.5, 1.2];
            a[pos] = x;
            for (name, r) in scalar_calls(a) {
                if let Ok(v) = r {
                    assert!(
                        v.iter().all(|y| y.is_finite()),
                        "{name} x={x} pos={pos} {v:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn d3_3_nan_in_any_scalar_input_is_invalid_input() {
    for pos in 0..4 {
        let mut a = [2.0, 0.1, 0.5, 1.2];
        a[pos] = f64::NAN;
        for (name, r) in scalar_calls(a) {
            // A function does not read every slot of `a`; only a read slot must be rejected.
            let read = match name {
                "free_response" | "rectangular_pulse_response" | "ramp_step_response" => true,
                "step_response" | "rayleigh_ratio" => pos <= 2,
                "harmonic_response" | "cqc_correlation" => (1..=2).contains(&pos),
                "resonance_peak" => pos == 1,
                _ => pos >= 2,
            };
            if read {
                assert!(
                    matches!(r, Err(Error::InvalidInput { .. })),
                    "{name} pos={pos} {r:?}"
                );
            }
        }
    }
}

#[test]
fn d3_3_nan_in_the_time_history_inputs_is_invalid_input() {
    let s = sdof(2.0, 0.1);
    let mut out = [[0.0; 3]; 2];
    for bad in [[f64::NAN, 0.0], [0.0, f64::NAN]] {
        assert!(matches!(
            newmark(&s, 0.5, 0.25, 0.01, &[0.0; 2], bad, &mut out),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            piecewise_exact(&s, 0.01, &[0.0; 2], bad, &mut out),
            Err(Error::InvalidInput { .. })
        ));
        assert!(matches!(
            central_difference(&s, 0.01, &[0.0; 2], bad, &mut out),
            Err(Error::InvalidInput { .. })
        ));
    }
    for (g, b, dt) in [
        (f64::NAN, 0.25, 0.01),
        (0.5, f64::NAN, 0.01),
        (0.5, 0.25, f64::NAN),
    ] {
        assert!(newmark(&s, g, b, dt, &[0.0; 2], [0.0; 2], &mut out).is_err());
    }
    assert!(piecewise_peak(&s, f64::NAN, &[0.0]).is_err());
    assert!(response_spectrum(&[f64::NAN], 0.01, 0.0, &[1.0], &mut out).is_err());
    assert!(response_spectrum(&[0.0], 0.01, f64::NAN, &[1.0], &mut out).is_err());
}

#[test]
fn d3_1_each_range_end_is_accepted_and_just_outside_is_rejected() {
    let s = sdof(2.0, 0.1);
    let tiny = f64::MIN_POSITIVE;
    assert!(Sdof::new(tiny, 0.0).is_ok());
    assert_eq!(name_of(Sdof::new(0.0, 0.1)), "omega");
    assert_eq!(name_of(Sdof::new(2.0, -tiny)), "zeta");
    assert!(free_response(&s, 1.0, 0.0, 0.0).is_ok());
    assert_eq!(name_of(free_response(&s, 1.0, 0.0, -tiny)), "t");
    assert!(harmonic_response(0.0_f64, 0.0).is_ok());
    assert_eq!(name_of(harmonic_response(-tiny, 0.5)), "zeta");
    assert_eq!(name_of(harmonic_response(0.1, -tiny)), "r");
    assert_eq!(name_of(resonance_peak(0.0_f64)), "zeta");
}

#[test]
fn d3_1_each_range_end_of_the_time_functions_is_checked() {
    let s = sdof(2.0, 0.1);
    let tiny = f64::MIN_POSITIVE;
    let mut out = [[0.0; 3]; 2];
    let (p, i0) = ([0.0; 2], [0.0; 2]);
    // A step this small overflows `1 / dt^2`: the result was NaN before and is an error now.
    assert_eq!(
        name_of(newmark(&s, 0.5, 0.25, tiny, &p, i0, &mut out)),
        "result"
    );
    assert_eq!(name_of(newmark(&s, 0.5, 0.25, 0.0, &p, i0, &mut out)), "dt");
    assert_eq!(
        name_of(newmark(&s, 0.0, 0.25, 0.01, &p, i0, &mut out)),
        "gamma"
    );
    assert_eq!(
        name_of(newmark(&s, 0.5, 0.0, 0.01, &p, i0, &mut out)),
        "beta"
    );
    assert!(step_response(&s, 0.0).is_ok());
    assert_eq!(name_of(step_response(&s, -tiny)), "t");
    assert_eq!(name_of(rectangular_pulse_response(&s, -tiny, 1.0)), "td");
    assert_eq!(name_of(ramp_step_response(&s, 0.0, 1.0)), "tr");
    assert!(response_spectrum(&[1.0], 0.01, 0.0, &[1.0], &mut out).is_ok());
    assert_eq!(
        name_of(response_spectrum(&[1.0], 0.01, -tiny, &[1.0], &mut out)),
        "zeta"
    );
    assert_eq!(
        name_of(response_spectrum(&[1.0], 0.01, 0.0, &[0.0], &mut out)),
        "periods"
    );
    assert_eq!(
        name_of(response_spectrum(&[1.0], 0.01, 0.0, &[1.0; 3], &mut out)),
        "out"
    );
}

fn energy(w: f64, u: f64, v: f64) -> f64 {
    0.5 * v * v + 0.5 * w * w * u * u
}

#[test]
fn d4_1_d4_2_energy_is_constant_undamped_and_falls_when_damped() {
    let w = 3.0;
    let e0 = energy(w, 0.8, -0.5);
    let undamped = sdof(w, 0.0);
    let damped = sdof(w, 0.1);
    let mut last = e0;
    for k in 1..=20 {
        let t = 0.35 * f64::from(k);
        let [u, v, _] = free_response(&undamped, 0.8, -0.5, t).unwrap();
        assert!(rel(energy(w, u, v), e0) < 1e-12, "t={t}");
        let [u, v, _] = free_response(&damped, 0.8, -0.5, t).unwrap();
        let e = energy(w, u, v);
        assert!(e < last * (1.0 + 1e-12), "t={t} {e} {last}");
        last = e;
    }
    assert!(last < 0.05 * e0);
}

#[test]
fn d4_3_harmonic_limits_and_peak_location() {
    for &z in &[0.05, 0.1, 0.2] {
        assert!((harmonic_response(z, 1e-6).unwrap()[0] - 1.0).abs() < 1e-9);
        assert!(harmonic_response(z, 1e6).unwrap()[0] < 1e-9);
        let (mut best, mut at) = (0.0, 0.0);
        for i in 0..4000 {
            let r = f64::from(i) * 0.0005;
            let rd = harmonic_response(z, r).unwrap()[0];
            if rd > best {
                (best, at) = (rd, r);
            }
        }
        let want = (1.0 - 2.0 * z * z).sqrt();
        assert!((at - want).abs() < 1e-3, "z={z} {at} {want}");
        let [rp, rdp] = resonance_peak(z).unwrap();
        assert!(rel(rp, want) < 1e-12 && rel(rdp, best) < 1e-6);
    }
}

#[test]
fn d4_4_step_response_overshoot_and_limit() {
    for &z in &[0.05, 0.2, 0.5] {
        let w = 3.0;
        let s = sdof(w, z);
        assert!((step_response(&s, 60.0 / (z * w)).unwrap()[0] - 1.0).abs() < 1e-12);
        let wd = w * (1.0 - z * z).sqrt();
        let u = step_response(&s, core::f64::consts::PI / wd).unwrap()[0];
        let want = 1.0 + (-core::f64::consts::PI * z / (1.0 - z * z).sqrt()).exp();
        assert!((u - want).abs() < 1e-12, "z={z} {u} {want}");
        for i in 0..2000 {
            assert!(step_response(&s, f64::from(i) * 0.01).unwrap()[0] <= want + 1e-12);
        }
    }
}

#[test]
fn d4_6_mass_and_stiffness_scaling() {
    let mut g = Lcg(8);
    let n = 3;
    let (k, m) = system(n, &mut g);
    let (o, phi) = solve(&k, &m, n);
    let a = 4.0;
    let ma: Vec<f64> = m.iter().map(|x| a * x).collect();
    let (om, pm) = solve(&k, &ma, n);
    let ka: Vec<f64> = k.iter().map(|x| a * x).collect();
    let (ok, pk) = solve(&ka, &m, n);
    for j in 0..n {
        assert!(rel(om[j], o[j] / a) < 1e-10 && rel(ok[j], o[j] * a) < 1e-10);
    }
    for (x, y) in phi.iter().zip(&pm) {
        assert!((x / a.sqrt() - y).abs() < 1e-10);
    }
    for (x, y) in phi.iter().zip(&pk) {
        assert!((x - y).abs() < 1e-10);
    }
}

#[test]
fn d4_8_damping_round_trips() {
    let (wi, zi, wj, zj) = (2.0, 0.03, 9.0, 0.08);
    let [a0, a1] = rayleigh_coefficients(wi, wj, zi, zj).unwrap();
    assert!(rel(rayleigh_ratio(a0, a1, wi).unwrap(), zi) < 1e-12);
    assert!(rel(rayleigh_ratio(a0, a1, wj).unwrap(), zj) < 1e-12);
    // Decay: u at whole damped periods is exp(-zeta omega t) times u0 when v0 = 0.
    for &z in &[0.01, 0.05, 0.2] {
        let w = 2.0;
        let td = core::f64::consts::TAU / (w * (1.0 - z * z).sqrt());
        for cycles in [1_u32, 3, 7] {
            let last = free_response(&sdof(w, z), 1.0, 0.0, f64::from(cycles) * td).unwrap()[0];
            let got = zeta_from_decay(1.0, last, cycles).unwrap();
            assert!(rel(got, z) < 1e-9, "z={z} n={cycles} {got}");
        }
    }
}

#[test]
fn d4_9_half_power_bandwidth_gives_zeta() {
    for &z in &[0.01, 0.02, 0.05] {
        let peak = resonance_peak(z).unwrap()[1];
        let target = peak / 2.0_f64.sqrt();
        let f = |r: f64| harmonic_response(z, r).unwrap()[0] - target;
        let (rp, _) = (resonance_peak(z).unwrap()[0], 0);
        let bisect = |mut lo: f64, mut hi: f64| {
            let rising = f(lo) < 0.0;
            for _ in 0..100 {
                let mid = f64::midpoint(lo, hi);
                if (f(mid) < 0.0) == rising {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            f64::midpoint(lo, hi)
        };
        let (f1, f2) = (bisect(0.5, rp), bisect(rp, 1.5));
        let got = zeta_from_half_power(f1, f2).unwrap();
        assert!(rel(got, z) < 0.01, "z={z} {got}");
    }
}

#[test]
fn d4_12_linearity_of_the_time_history_functions() {
    let s = sdof(3.0, 0.06);
    let mut g = Lcg(21);
    let p1: Vec<f64> = (0..30).map(|_| g.next() - 0.5).collect();
    let p2: Vec<f64> = (0..30).map(|_| g.next() - 0.5).collect();
    let (i1, i2, a) = ([0.2, -0.1], [-0.3, 0.4], -2.5);
    let runs: [Run; 3] = [
        |s, p, i, o| newmark(s, 0.5, 0.25, 0.05, p, i, o),
        |s, p, i, o| piecewise_exact(s, 0.05, p, i, o),
        |s, p, i, o| central_difference(s, 0.05, p, i, o),
    ];
    for run in runs {
        let go = |p: &[f64], i: [f64; 2]| {
            let mut o = vec![[0.0; 3]; p.len()];
            run(&s, p, i, &mut o).unwrap();
            o
        };
        let (o1, o2) = (go(&p1, i1), go(&p2, i2));
        let ps: Vec<f64> = p1.iter().zip(&p2).map(|(x, y)| x + y).collect();
        let sum = go(&ps, [i1[0] + i2[0], i1[1] + i2[1]]);
        let scaled: Vec<f64> = p1.iter().map(|x| a * x).collect();
        let sc = go(&scaled, [a * i1[0], a * i1[1]]);
        for r in 0..30 {
            for c in 0..3 {
                assert!(
                    (sum[r][c] - o1[r][c] - o2[r][c]).abs() < 1e-10,
                    "sum r={r} c={c}"
                );
                assert!((sc[r][c] - a * o1[r][c]).abs() < 1e-10, "scale r={r} c={c}");
            }
        }
    }
}

#[test]
fn d4_13_methods_agree_and_newmark_is_second_order() {
    // Newmark (1/2, 1/4) against the exact free vibration at t = 1: the error ratio is near 4.
    let s = sdof(2.0, 0.0);
    let err = |steps: u32| {
        let dt = 1.0 / f64::from(steps);
        let steps = usize::try_from(steps).unwrap();
        let mut out = vec![[0.0; 3]; steps + 1];
        newmark(
            &s,
            0.5,
            0.25,
            dt,
            &vec![0.0; steps + 1],
            [1.0, 0.0],
            &mut out,
        )
        .unwrap();
        (out[steps][0] - free_response(&s, 1.0, 0.0, 1.0).unwrap()[0]).abs()
    };
    let (e1, e2, e3) = (err(10), err(20), err(40));
    assert!(
        (3.5..4.5).contains(&(e1 / e2)) && (3.5..4.5).contains(&(e2 / e3)),
        "{e1} {e2} {e3}"
    );
    // With a smooth load, newmark and piecewise_exact converge to the same u as dt falls.
    let sd = sdof(2.0, 0.05);
    let gap = |n: u32| {
        let dt = 1.0 / f64::from(n);
        let steps = usize::try_from(n).unwrap();
        let p: Vec<f64> = (0..=n).map(|i| (3.0 * f64::from(i) * dt).sin()).collect();
        let (mut a, mut b) = (vec![[0.0; 3]; steps + 1], vec![[0.0; 3]; steps + 1]);
        newmark(&sd, 0.5, 0.25, dt, &p, [0.0; 2], &mut a).unwrap();
        piecewise_exact(&sd, dt, &p, [0.0; 2], &mut b).unwrap();
        (a[steps][0] - b[steps][0]).abs()
    };
    let (g1, g2) = (gap(50), gap(100));
    assert!(g1 < 1e-3 && g2 < g1 / 3.0, "{g1} {g2}");
}

#[test]
fn d4_14_newmark_average_acceleration_is_stable_and_central_difference_is_not() {
    let s = sdof(50.0, 0.0);
    let steps = 400;
    let mut out = vec![[0.0; 3]; steps];
    // omega dt = 50, far beyond the limit of the explicit method.
    newmark(&s, 0.5, 0.25, 1.0, &vec![0.0; steps], [1.0, 0.0], &mut out).unwrap();
    assert!(out.iter().all(|r| r[0].abs() <= 1.0 + 1e-9));
    assert!(matches!(
        central_difference(&s, 1.0, &vec![0.0; steps], [1.0, 0.0], &mut out),
        Err(Error::Unstable { .. })
    ));
}

#[test]
fn huge_finite_inputs_have_no_nan() {
    let r = [
        harmonic_response(f64::MAX, 0.5).map(|v| v.to_vec()),
        cqc_correlation(f64::MAX, 0.5).map(|v| vec![v]),
    ];
    assert!(
        r.iter().flatten().flatten().all(|y| y.is_finite()),
        "harmonic_response, cqc_correlation: {r:?}"
    );
}

fn core_eval<T: Float>(function: &str, args: &[f64]) -> Vec<T> {
    let a: Vec<T> = args.iter().map(|v| T::from_f64(*v)).collect();
    if function == "piecewise_exact" {
        let sys = Sdof::new(a[0], a[1]).unwrap();
        let mut out = vec![[T::ZERO; 3]; a.len() - 5];
        piecewise_exact(&sys, a[2], &a[5..], [a[3], a[4]], &mut out).unwrap();
        return out.into_iter().flatten().collect();
    }
    let periods = [a[2]];
    if function == "response_spectrum" {
        let mut out = [[T::ZERO; 3]];
        response_spectrum(&a[3..], a[0], a[1], &periods, &mut out).unwrap();
        out.into_iter().flatten().collect()
    } else {
        assert_eq!(function, "response_spectrum_total");
        let mut out = [[T::ZERO; 2]];
        let mut work = vec![[T::ZERO; 3]; a.len() - 3];
        ricemath_dynamics::spectrum::response_spectrum_total(
            &a[3..],
            a[0],
            a[1],
            &periods,
            &mut work,
            &mut out,
        )
        .unwrap();
        out.into_iter().flatten().collect()
    }
}

/// Given independent affine-load rows, when each precision runs, then compare every value.
fn core_replay<T: Float>(function: &str) {
    let precision = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    let mut rows = 0;
    let mut failures = 0;
    let mut worst = 0.0_f64;
    let mut max_k = 0.0_f64;
    let mut scaled_error = 0.0_f64;
    for line in POINTS.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 7 || c[0] != function || c[6] != precision {
            continue;
        }
        let (args, oracle, external, scales) = (list(c[1]), list(c[2]), list(c[3]), list(c[4]));
        let factors = list(c[5]);
        let got = core_eval::<T>(function, &args);
        assert_eq!(got.len(), oracle.len());
        assert_eq!(got.len(), external.len());
        assert_eq!(got.len(), scales.len());
        assert_eq!(got.len(), factors.len());
        for ((((value, want), upstream), scale), k) in got
            .iter()
            .zip(&oracle)
            .zip(&external)
            .zip(&scales)
            .zip(&factors)
        {
            assert!(*k >= 16.0 && k.log2().fract() == 0.0);
            let value = value.to_f64();
            assert!(value.is_finite() && want.is_finite() && scale.is_finite() && *scale > 0.0);
            max_k = max_k.max(*k);
            scaled_error = scaled_error.max((value - want).abs() / scale);
            let bound = k * T::EPSILON.to_f64() * scale;
            let ratio = (value - want).abs() / bound;
            worst = worst.max(ratio);
            if ratio > 1.0 {
                failures += 1;
                println!(
                    "BOUND GAP {function} {precision} {:?}: {value} vs {want}, ratio={ratio:e}",
                    &args[..3]
                );
            }
            assert!(upstream.is_finite());
            assert!((upstream - want).abs() <= 1e-6 * scale);
            if ratio <= 1.0 {
                assert!((value - upstream).abs() <= bound + (upstream - want).abs());
            }
        }
        rows += 1;
    }
    println!(
        "CORE {function} {precision}: rows={rows} max_error/bound={worst:e} max_k={max_k:e} max_error/scale={scaled_error:e} failed_values={failures}"
    );
    assert_eq!(rows, if function == "piecewise_exact" { 9 } else { 30 });
    assert_eq!(failures, 0);
}

#[test]
fn d3_15_independent_extreme_steps_f64() {
    core_replay::<f64>("piecewise_exact");
}

#[test]
fn d3_15_independent_extreme_steps_f32() {
    core_replay::<f32>("piecewise_exact");
}

#[test]
fn d3_16_independent_endpoint_spectra_f64() {
    core_replay::<f64>("response_spectrum");
}

#[test]
fn d3_16_independent_endpoint_spectra_f32() {
    core_replay::<f32>("response_spectrum");
}

#[test]
fn independent_total_spectrum_values_f64() {
    core_replay::<f64>("response_spectrum_total");
}

#[test]
fn independent_total_spectrum_values_f32() {
    core_replay::<f32>("response_spectrum_total");
}

fn history_edges<T: Float>() {
    let sys = Sdof::new(T::TWO, T::from_f64(0.05)).unwrap();
    for method in 0..3 {
        let run = |p: &[T], out: &mut [[T; 3]]| match method {
            0 => newmark(
                &sys,
                T::HALF,
                T::from_f64(0.25),
                T::from_f64(0.01),
                p,
                [T::ONE, -T::ONE],
                out,
            ),
            1 => central_difference(&sys, T::from_f64(0.01), p, [T::ONE, -T::ONE], out),
            _ => piecewise_exact(&sys, T::from_f64(0.01), p, [T::ONE, -T::ONE], out),
        };
        let marker = [T::from_f64(7.0); 3];
        let mut out = [marker; 2];
        run(&[T::HALF], &mut out).unwrap();
        assert_eq!(out[0][0], T::ONE);
        assert_eq!(out[0][1], -T::ONE);
        let want = T::HALF + T::from_f64(0.2) - T::from_f64(4.0);
        assert!((out[0][2] - want).abs() <= T::from_f64(16.0) * T::EPSILON);
        assert_eq!(out[1], marker);
        for (load, name) in [(vec![], "p"), (vec![T::ONE; 3], "out")] {
            out.fill(marker);
            assert_eq!(name_of(run(&load, &mut out)), name);
            assert_eq!(out, [marker; 2]);
        }
    }
    for magnitude in [1e30, 1e-30] {
        let value = T::from_f64(magnitude);
        let got = cqc(&[value, value], &[T::ONE, T::ONE], T::from_f64(0.05)).unwrap();
        assert!(got.is_finite() && got > T::ZERO);
        assert!((got / value - T::TWO).abs() <= T::from_f64(16.0) * T::EPSILON);
    }
}

#[test]
fn d3_12_d3_14_history_edges_and_cqc_both_types() {
    history_edges::<f32>();
    history_edges::<f64>();
}

fn total_errors<T: Float>() {
    for invalid in 0..7 {
        let mut ground = vec![T::ONE; 3];
        let mut dt = T::from_f64(0.01);
        let mut zeta = T::ZERO;
        let mut periods = [T::ONE];
        let mut work_len = 3;
        let mut out_len = 1;
        let name = match invalid {
            0 => {
                ground.clear();
                "ag"
            }
            1 => {
                ground[1] = T::from_f64(f64::NAN);
                "ag"
            }
            2 => {
                dt = T::ZERO;
                "dt"
            }
            3 => {
                zeta = -T::ONE;
                "zeta"
            }
            4 => {
                periods[0] = T::ZERO;
                "periods"
            }
            5 => {
                work_len = 2;
                "work"
            }
            _ => {
                out_len = 0;
                "out"
            }
        };
        let mut work = [[T::from_f64(7.0); 3]; 3];
        let mut out = [[T::from_f64(7.0); 2]];
        let result = ricemath_dynamics::spectrum::response_spectrum_total(
            &ground,
            dt,
            zeta,
            &periods,
            &mut work[..work_len],
            &mut out[..out_len],
        );
        assert_eq!(name_of(result), name);
        assert_eq!(work, [[T::from_f64(7.0); 3]; 3]);
        assert_eq!(out, [[T::from_f64(7.0); 2]]);
    }
}

#[test]
fn total_spectrum_errors_preserve_buffers_both_types() {
    total_errors::<f32>();
    total_errors::<f64>();
}

/// One outcome of an omega-square overflow call: `Ok(true)` when every value is finite,
/// `Ok(false)` when a value is not finite, or the name of the documented error.
fn overflow_outcome<T: Float>(r: Result<Vec<T>, Error<T>>) -> Result<bool, &'static str> {
    match r {
        Ok(v) => Ok(v.iter().all(|x| x.is_finite())),
        Err(Error::InvalidInput { name, .. }) => Err(name),
        Err(Error::Unstable { .. }) => Err("Unstable"),
        Err(Error::NotPositiveDefinite { .. }) => Err("NotPositiveDefinite"),
        Err(Error::NotConverged { .. }) => Err("NotConverged"),
        Err(_) => Err("other"),
    }
}

/// One named call result of the omega-square overflow matrix.
type Call<T> = (&'static str, Result<Vec<T>, Error<T>>);

fn omega_square_overflow<T: Float>(omegas: &[f64]) -> Vec<(String, Result<bool, &'static str>)> {
    let mut seen = Vec::new();
    for &w in omegas {
        let omega = T::from_f64(w);
        assert!(
            omega.is_finite() && !(omega * omega).is_finite(),
            "omega {w} must overflow"
        );
        let sys = Sdof::new(omega, T::from_f64(0.05)).unwrap();
        let dt = T::from_f64(0.01);
        let small = T::ONE / (omega * T::from_f64(4.0));
        let p = [T::ONE, T::HALF, T::ZERO];
        let init = [T::ONE, -T::ONE];
        let hist = |r: Result<(), Error<T>>, out: [[T; 3]; 3]| {
            r.map(|()| out.iter().flatten().copied().collect::<Vec<T>>())
        };
        let mut calls: Vec<Call<T>> = Vec::new();
        calls.push((
            "free_response t=0",
            free_response(&sys, T::ONE, -T::ONE, T::ZERO).map(|a| a.to_vec()),
        ));
        calls.push((
            "free_response t=dt",
            free_response(&sys, T::ONE, -T::ONE, dt).map(|a| a.to_vec()),
        ));
        calls.push((
            "free_response u0=0",
            free_response(&sys, T::ZERO, T::ZERO, dt).map(|a| a.to_vec()),
        ));
        let mut out = [[T::ZERO; 3]; 3];
        let r = newmark(&sys, T::HALF, T::from_f64(0.25), dt, &p, init, &mut out);
        calls.push(("newmark", hist(r, out)));
        let mut out = [[T::ZERO; 3]; 3];
        let r = central_difference(&sys, dt, &p, init, &mut out);
        calls.push(("central_difference", hist(r, out)));
        let mut out = [[T::ZERO; 3]; 3];
        let r = central_difference(&sys, small, &p, init, &mut out);
        calls.push(("central_difference small dt", hist(r, out)));
        let mut out = [[T::ZERO; 3]; 3];
        let r = piecewise_exact(&sys, dt, &p, init, &mut out);
        calls.push(("piecewise_exact", hist(r, out)));
        calls.push((
            "piecewise_peak",
            piecewise_peak(&sys, dt, &p).map(|v| vec![v]),
        ));
        let mut out = [[T::ZERO; 3]];
        let period = [T::from_f64(core::f64::consts::TAU) / omega];
        let r = response_spectrum(&p, dt, T::from_f64(0.05), &period, &mut out);
        calls.push(("response_spectrum", r.map(|()| out[0].to_vec())));
        calls.push((
            "cqc",
            cqc(&[T::ONE, T::ONE], &[omega, omega], T::from_f64(0.05)).map(|v| vec![v]),
        ));
        for (name, r) in calls {
            seen.push((format!("{name} omega={w:e}"), overflow_outcome(r)));
        }
    }
    seen
}

fn overflow_rows() -> Vec<(String, Result<bool, &'static str>)> {
    let mut rows = Vec::new();
    for (name, outcome) in omega_square_overflow::<f32>(&[1.0e20, 3.0e38]) {
        rows.push((format!("f32 {name}"), outcome));
    }
    for (name, outcome) in omega_square_overflow::<f64>(&[1.0e160, 1.0e300]) {
        rows.push((format!("f64 {name}"), outcome));
    }
    rows
}

/// D3.14: given omega whose square overflows, when each omega-dependent core call runs in
/// both precisions, then it gives a documented error or only finite values.
#[test]
fn d3_14_omega_square_overflow_both_types() {
    let rows = overflow_rows();
    assert_eq!(rows.len(), 40);
    for (name, outcome) in &rows {
        println!("{name}: {outcome:?}");
        assert_ne!(
            *outcome,
            Ok(false),
            "{name}: Ok with a value that is not finite"
        );
    }
}

/// D3.14 strict form: every omega-square overflow call gives a documented error or only
/// finite values.
#[test]
fn d3_14_omega_square_overflow_strict() {
    let bad: Vec<String> = overflow_rows()
        .into_iter()
        .filter(|(_, outcome)| *outcome == Ok(false))
        .map(|(name, _)| name)
        .collect();
    assert!(bad.is_empty(), "non-finite Ok results: {bad:?}");
}

// ---- Scope added since 2026-12-07: the `_propagate` and `_u` forms (statements D1.12 and later).

/// One output of a `_propagate` call as [value, sigma], or None when it is unavailable.
fn pair<T: Float>(
    f: &Result<
        ricemath_dynamics::uncertain::Uncertain<T>,
        ricemath_dynamics::uncertain::Unavailable,
    >,
) -> Option<[f64; 3]> {
    f.as_ref().ok().map(|u| {
        [
            u.value.to_f64(),
            u.std_dev.to_f64(),
            f64::from(u8::from(u.warning.is_some())),
        ]
    })
}

/// Value and sigma of each output, from the crate, for one tsv row of `unc` type.
fn unc_eval<T: Float>(name: &str, a: &[f64]) -> Vec<Option<[f64; 3]>> {
    use ricemath_dynamics::damping::{
        rayleigh_ratio_propagate, zeta_from_decay_propagate, zeta_from_half_power_propagate,
    };
    use ricemath_dynamics::free::free_response_propagate;
    use ricemath_dynamics::harmonic::harmonic_response_propagate;
    use ricemath_dynamics::modal::cqc_correlation_propagate;
    use ricemath_dynamics::pulse::step_response_propagate;
    let x = |i: usize| T::from_f64(a[i]);
    let one = |p: ricemath_dynamics::uncertain::Propagated<T, 2>| {
        vec![Some([
            p.output.value.to_f64(),
            p.output.std_dev.to_f64(),
            f64::from(u8::from(p.output.warning.is_some())),
        ])]
    };
    match name {
        "period_propagate" => {
            one(Sdof::<T>::period_propagate([x(0), x(1)], [x(2), x(3)], None).unwrap())
        }
        "damped_omega_propagate" => {
            one(Sdof::<T>::damped_omega_propagate([x(0), x(1)], [x(2), x(3)], None).unwrap())
        }
        "cqc_correlation_propagate" => {
            one(cqc_correlation_propagate([x(0), x(1)], [x(2), x(3)], None).unwrap())
        }
        "zeta_from_half_power_propagate" => {
            one(zeta_from_half_power_propagate([x(0), x(1)], [x(2), x(3)], None).unwrap())
        }
        "zeta_from_decay_propagate" => {
            one(zeta_from_decay_propagate([x(0), x(1)], [x(2), x(3)], cycles(a[4]), None).unwrap())
        }
        "rayleigh_ratio_propagate" => {
            let p = rayleigh_ratio_propagate([x(0), x(1), x(2)], [x(3), x(4), x(5)], None).unwrap();
            vec![Some([
                p.output.value.to_f64(),
                p.output.std_dev.to_f64(),
                f64::from(u8::from(p.output.warning.is_some())),
            ])]
        }
        "step_response_propagate" => {
            let p = step_response_propagate([x(0), x(1), x(2)], [x(3), x(4), x(5)], None).unwrap();
            p.outputs.iter().map(pair).collect()
        }
        "free_response_propagate" => {
            let v = [x(0), x(1), x(2), x(3), x(4)];
            let s = [x(5), x(6), x(7), x(8), x(9)];
            free_response_propagate(v, s, None)
                .unwrap()
                .outputs
                .iter()
                .map(pair)
                .collect()
        }
        "harmonic_response_propagate" => {
            harmonic_response_propagate([x(0), x(1)], [x(2), x(3)], None)
                .unwrap()
                .outputs
                .iter()
                .map(pair)
                .collect()
        }
        other => unc_eval_remaining::<T>(other, a),
    }
}

fn unc_eval_remaining<T: Float>(name: &str, a: &[f64]) -> Vec<Option<[f64; 3]>> {
    let x = |i: usize| T::from_f64(a[i]);
    match name {
        "new_propagate" | "from_period_propagate" => {
            let f = if name == "new_propagate" {
                Sdof::<T>::new_propagate
            } else {
                Sdof::<T>::from_period_propagate
            };
            f([x(0), x(1)], [x(2), x(3)], None)
                .unwrap()
                .outputs
                .iter()
                .map(pair)
                .collect()
        }
        "from_mass_stiffness_propagate" => {
            Sdof::<T>::from_mass_stiffness_propagate([x(0), x(1), x(2)], [x(3), x(4), x(5)], None)
                .unwrap()
                .outputs
                .iter()
                .map(pair)
                .collect()
        }
        "rayleigh_coefficients_propagate" => {
            ricemath_dynamics::damping::rayleigh_coefficients_propagate(
                [x(0), x(1), x(2), x(3)],
                [x(4), x(5), x(6), x(7)],
                None,
            )
            .unwrap()
            .outputs
            .iter()
            .map(pair)
            .collect()
        }
        "resonance_peak_propagate" => {
            ricemath_dynamics::harmonic::resonance_peak_propagate([x(0)], [x(1)], None)
                .unwrap()
                .outputs
                .iter()
                .map(pair)
                .collect()
        }
        "rectangular_pulse_response_propagate"
        | "ramp_step_response_propagate"
        | "half_sine_pulse_response_propagate"
        | "triangular_pulse_response_propagate" => {
            use ricemath_dynamics::pulse::*;
            let f = match name {
                "rectangular_pulse_response_propagate" => rectangular_pulse_response_propagate,
                "ramp_step_response_propagate" => ramp_step_response_propagate,
                "half_sine_pulse_response_propagate" => half_sine_pulse_response_propagate,
                _ => triangular_pulse_response_propagate,
            };
            f([x(0), x(1), x(2), x(3)], [x(4), x(5), x(6), x(7)], None)
                .unwrap()
                .outputs
                .iter()
                .map(pair)
                .collect()
        }
        other => panic!("unknown row {other}"),
    }
}

/// Given the `unc` rows of the fresh file (mpmath value, sigma from an mpmath derivative), when
/// each runs in `T`, then each value and sigma is within k eps of its scale.
fn unc_replay<T: Float>() {
    let mut rows = 0;
    let mut bad = Vec::new();
    for line in POINTS.lines().filter(|s| !s.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() != 7 || !c[6].starts_with("unc") {
            continue;
        }
        let (args, want, scales, k) = (list(c[1]), list(c[2]), list(c[4]), list(c[5]));
        let got = unc_eval::<T>(c[0], &args);
        assert_eq!(got.len() * 2, want.len(), "{}", c[0]);
        for (i, g) in got.iter().enumerate() {
            let g = g.unwrap_or_else(|| panic!("{} output {i} unavailable at {args:?}", c[0]));
            for j in 0..2 {
                let n = 2 * i + j;
                let bound = k[n] * T::EPSILON.to_f64() * scales[n];
                // A seam row: the crate sigma is the wider seam sigma and has a warning.
                let wider = c[6] == "unc-seam" && j == 1 && g[1] >= want[n] - bound && g[2] > 0.5;
                if (g[j] - want[n]).abs() > bound && !wider {
                    bad.push(format!("{} {args:?} #{n}: {} vs {}", c[0], g[j], want[n]));
                }
            }
        }
        rows += 1;
    }
    assert!(rows >= 40, "{rows}");
    assert!(bad.is_empty(), "{} of {rows} rows: {bad:#?}", bad.len());
}

#[test]
fn d2_20_propagate_forms_match_mpmath_f64() {
    unc_replay::<f64>();
}

#[test]
fn d2_20_propagate_forms_match_mpmath_f32() {
    unc_replay::<f32>();
}

/// Given `free_response_propagate` near critical damping, when its zeta gradient is compared with
/// a central difference of the plain `free_response`, then they agree (D4.22).
#[test]
fn d4_22_free_response_zeta_gradient_near_critical_damping() {
    use ricemath_dynamics::free::free_response_propagate;
    for z in [0.999_023_437_5_f64, 1.000_976_562_5, 0.5, 2.0] {
        let v = [2.0, z, 1.0, 0.5, 1.0];
        let g = free_response_propagate(v, [0.0; 5], None)
            .unwrap()
            .gradients;
        let h = 1e-6;
        let at = |zz: f64| free_response(&Sdof::new(2.0, zz).unwrap(), 1.0, 0.5, 1.0).unwrap();
        let (hi, lo) = (at(z + h), at(z - h));
        for k in 0..3 {
            let fd = (hi[k] - lo[k]) / (2.0 * h);
            println!(
                "z={z} out {k}: gradient {} central difference {fd}",
                g[k][1]
            );
            assert!(
                (g[k][1] - fd).abs() <= 1e-6 * fd.abs().max(1e-3),
                "z={z} out {k}"
            );
        }
    }
}

// ---- Edges and properties of the new forms (D3.21 to D3.24, D4.23 to D4.25).
use ricemath_dynamics::batch::{
    BatchError, batch_kernel, cqc_correlation_batch, rayleigh_ratio_batch,
};
use ricemath_dynamics::damping::{rayleigh_ratio_propagate, zeta_from_decay_propagate};
use ricemath_dynamics::modal::{cqc_correlation_propagate, cqc_correlation_u};
use ricemath_dynamics::pulse::step_response_propagate;
use ricemath_dynamics::uncertain::{Measured, UncertainError};

/// Given a bad standard deviation, then each form refuses it and names the input (D3.21).
#[test]
fn d3_21_bad_std_dev_is_refused_by_name() {
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let r = Sdof::<f64>::period_propagate([2.0, 0.1], [bad, 0.0], None);
        assert!(
            matches!(r, Err(UncertainError::BadStdDev { input: "omega" })),
            "{bad} {r:?}"
        );
        let r = step_response_propagate([2.0, 0.1, 1.0], [0.0, 0.0, bad], None);
        assert!(
            matches!(r, Err(UncertainError::BadStdDev { input: "t" })),
            "{bad} {r:?}"
        );
        let r = cqc_correlation_propagate([1.0, 0.05], [0.0, bad], None);
        assert!(
            matches!(r, Err(UncertainError::BadStdDev { input: "zeta" })),
            "{bad} {r:?}"
        );
    }
}

/// Given a non-finite or out-of-range value, then the form gives the error of the plain call (D3.22).
#[test]
fn d3_22_bad_values_give_the_plain_error() {
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        assert!(
            Sdof::<f64>::period_propagate([bad, 0.1], [0.0; 2], None).is_err(),
            "{bad}"
        );
        assert!(
            Sdof::<f64>::damped_omega_propagate([2.0, bad], [0.0; 2], None).is_err() || bad == 0.0
        );
        assert!(
            rayleigh_ratio_propagate([0.1, 0.1, bad], [0.0; 3], None).is_err(),
            "{bad}"
        );
        assert!(
            zeta_from_decay_propagate([bad, 1.0], [0.0; 2], 2, None).is_err(),
            "{bad}"
        );
    }
    assert!(zeta_from_decay_propagate([2.0, 1.0], [0.0; 2], 0, None).is_err());
}

/// Given a zero standard deviation, then sigma is 0 and the value has the bits of the plain call (D4.23).
#[test]
fn d4_23_zero_std_dev_gives_the_plain_value() {
    let p = Sdof::<f64>::period_propagate([3.7_f64, 0.3], [0.0; 2], None).unwrap();
    assert_eq!(p.output.std_dev, 0.0);
    assert_eq!(
        p.output.value.to_bits(),
        Sdof::new(3.7_f64, 0.3).unwrap().period().to_bits()
    );
    let z = zeta_from_decay_propagate([2.5_f64, 1.5], [0.0; 2], 3, None).unwrap();
    assert_eq!(z.output.std_dev, 0.0);
    assert_eq!(
        z.output.value.to_bits(),
        zeta_from_decay(2.5_f64, 1.5, 3).unwrap().to_bits()
    );
}

/// Given the `_u` form and the `_propagate` form, then value and sigma are equal (D5.18).
#[test]
fn d5_18_u_form_equals_propagate_form() {
    let m = |v, s| Measured::new(v, s).unwrap();
    let u = cqc_correlation_u(m(1.2_f64, 0.01), m(0.05, 0.005)).unwrap();
    let p = cqc_correlation_propagate([1.2_f64, 0.05], [0.01, 0.005], None).unwrap();
    assert_eq!(u.value.to_bits(), p.output.value.to_bits());
    assert_eq!(u.std_dev.to_bits(), p.output.std_dev.to_bits());
}

/// Given an identity correlation matrix, then the result equals that of no matrix; a matrix that is
/// not symmetric is refused (D4.24).
#[test]
fn d4_24_identity_correlation_and_bad_matrix() {
    let (v, s) = ([1.2_f64, 0.05], [0.01, 0.005]);
    let a = cqc_correlation_propagate(v, s, None).unwrap();
    let b = cqc_correlation_propagate(v, s, Some(&[[1.0, 0.0], [0.0, 1.0]])).unwrap();
    assert!((a.output.std_dev - b.output.std_dev).abs() <= 1e-15 * a.output.std_dev);
    let bad = cqc_correlation_propagate(v, s, Some(&[[1.0, 0.3], [0.1, 1.0]]));
    assert!(
        matches!(bad, Err(UncertainError::BadCorrelation { .. })),
        "{bad:?}"
    );
    let bad = cqc_correlation_propagate(v, s, Some(&[[1.0, 1.5], [1.5, 1.0]]));
    assert!(
        matches!(bad, Err(UncertainError::BadCorrelation { .. })),
        "{bad:?}"
    );
}

/// Given the batch forms, then each lane equals the scalar function and a bad lane is NaN (D2.21, D3.23).
#[test]
fn d3_23_batch_lanes_equal_scalar_and_bad_lane_is_nan() {
    let a0 = [0.2, 0.1, 0.0, 3.0, 1e-3];
    let a1 = [0.01, 0.0, 0.5, 1e-4, 0.2];
    let w = [2.0, 4.0, 0.5, 40.0, 7.0];
    let mut out = [0.0_f64; 5];
    rayleigh_ratio_batch(&a0, &a1, &w, &mut out).unwrap();
    for i in 0..5 {
        assert_eq!(
            out[i],
            rayleigh_ratio(a0[i], a1[i], w[i]).unwrap(),
            "lane {i}"
        );
    }
    let (b, z) = ([0.5, 1.0, 2.0, f64::NAN], [0.05, 0.02, 0.5, 0.05]);
    let mut c = [0.0_f64; 4];
    let r = cqc_correlation_batch(&b, &z, &mut c);
    assert!(matches!(r, Err(BatchError::Lane { .. })), "{r:?}");
    assert!(c[3].is_nan() && c[..3].iter().all(|v| v.is_finite()));
    let short = cqc_correlation_batch(&b, &z[..3], &mut c);
    assert!(matches!(short, Err(BatchError::Length { .. })));
    assert_ne!(batch_kernel(), "");
}

/// Given sigma of `period_propagate`, then it equals the first-order value 2 pi s / omega^2 and
/// does not depend on the damping ratio (D4.25).
#[test]
fn d4_25_period_sigma_is_first_order_in_omega_only() {
    let p = Sdof::<f64>::period_propagate([4.0, 0.2], [0.1, 0.05], None).unwrap();
    let want = 2.0 * core::f64::consts::PI * 0.1 / 16.0;
    assert!((p.output.std_dev - want).abs() <= 1e-14 * want);
    assert_eq!(p.gradient[1], 0.0);
}

/// Given the largest finite and the smallest subnormal inputs, then no form returns NaN as a value (D3.24).
#[test]
fn d3_24_extreme_inputs_are_errors_or_finite() {
    for w in [f64::MAX, f64::MIN_POSITIVE, 5e-324] {
        if let Ok(p) = Sdof::<f64>::period_propagate([w, 0.1], [0.0; 2], None) {
            assert!(
                !p.output.value.is_nan() && !p.output.std_dev.is_nan(),
                "omega {w}"
            );
        }
        if let Ok(p) = rayleigh_ratio_propagate([0.1, 0.1, w], [0.0; 3], None) {
            assert!(
                !p.output.value.is_nan() && !p.output.std_dev.is_nan(),
                "omega {w}"
            );
        }
        if let Ok(p) = cqc_correlation_propagate([w, 0.05], [0.0; 2], None) {
            assert!(
                !p.output.value.is_nan() && !p.output.std_dev.is_nan(),
                "beta {w}"
            );
        }
    }
}

/// Recheck 4 of the closed findings F1, F3 and F4, each on two inputs that no earlier test used.
#[test]
fn recheck4_closed_findings_hold_on_other_inputs() {
    // F1: a subnormal omega is refused by name.
    assert_eq!(name_of(Sdof::new(2.0e-310_f64, 0.1)), "omega");
    assert_eq!(name_of(Sdof::new(1.0e-40_f32, 0.1)), "omega");
    // F3: a huge finite input gives an error or finite values, never NaN.
    for v in [1.0e200_f64, f64::MAX / 4.0] {
        if let Ok(h) = harmonic_response(v, 0.3) {
            assert!(h.iter().all(|y| !y.is_nan()), "harmonic {v}");
        }
        if let Ok(c) = cqc_correlation(v, 0.3) {
            assert!(!c.is_nan(), "cqc {v}");
        }
    }
    // F4: omega whose square overflows gives an error or finite values in both types.
    for (name, outcome) in omega_square_overflow::<f32>(&[1.0e25, 2.0e19]) {
        assert_ne!(outcome, Ok(false), "f32 {name}");
    }
    for (name, outcome) in omega_square_overflow::<f64>(&[1.0e200, 5.0e155]) {
        assert_ne!(outcome, Ok(false), "f64 {name}");
    }
}

/// Given all 18 uncertainty families, when fresh rows are counted, then none is absent and the cap holds.
#[test]
fn fresh_uncertainty_covers_every_family_without_dropping_old_rows() {
    let rows: Vec<_> = POINTS.lines().filter(|s| !s.starts_with('#')).collect();
    assert!(rows.len() <= 400);
    for name in [
        "new",
        "from_period",
        "from_mass_stiffness",
        "period",
        "damped_omega",
        "free_response",
        "harmonic_response",
        "resonance_peak",
        "step_response",
        "rectangular_pulse_response",
        "ramp_step_response",
        "half_sine_pulse_response",
        "triangular_pulse_response",
        "rayleigh_ratio",
        "rayleigh_coefficients",
        "zeta_from_decay",
        "zeta_from_half_power",
        "cqc_correlation",
    ] {
        assert!(
            rows.iter()
                .any(|row| row.starts_with(&format!("{name}_propagate\t"))),
            "missing fresh uncertainty family {name}"
        );
    }
    assert_eq!(rows.len(), 400);
}

fn many<T: Float, const N: usize>(
    p: ricemath_dynamics::uncertain::Propagated<T, N>,
) -> ricemath_dynamics::uncertain::PropagatedMany<T, N, 1> {
    ricemath_dynamics::uncertain::PropagatedMany {
        outputs: [Ok(p.output)],
        gradients: [p.gradient],
    }
}

/// Shared D3.21/22/24, D4.22/23/24 and D5.18 checks, in each caller's precision.
fn audit_uncertainty<T: Float, const N: usize, const K: usize>(
    name: &str,
    values: [f64; N],
    plain: impl Fn([T; N]) -> Result<[T; K], Error<T>>,
    propagate: impl Fn(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<
        ricemath_dynamics::uncertain::PropagatedMany<T, N, K>,
        UncertainError<T>,
    >,
    measured: impl Fn(
        [Measured<T>; N],
    ) -> Result<[ricemath_dynamics::uncertain::Field<T>; K], UncertainError<T>>,
) {
    use ricemath_dynamics::uncertain::Measured;
    let x = values.map(T::from_f64);
    let zero = [T::ZERO; N];
    let std = values.map(|v| T::from_f64(v.abs().max(0.1) / 100.0));
    let exact = propagate(x, zero, None).unwrap();
    let expected = plain(x).unwrap();
    for (output, value) in exact.outputs.iter().zip(expected) {
        let output = output.unwrap();
        assert_eq!(
            output.value.to_f64().to_bits(),
            value.to_f64().to_bits(),
            "{name}"
        );
        assert_eq!(output.std_dev, T::ZERO, "{name}");
    }
    let independent = propagate(x, std, None).unwrap();
    let inputs = core::array::from_fn(|i| Measured::new(x[i], std[i]).unwrap());
    assert_eq!(independent.outputs, measured(inputs).unwrap(), "{name}");
    let identity =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { T::ONE } else { T::ZERO }));
    assert_eq!(
        independent.outputs,
        propagate(x, std, Some(&identity)).unwrap().outputs,
        "{name}"
    );
    audit_uncertainty_errors(name, x, std, &plain, &propagate);
    for i in 0..N {
        // Central differences at h and h/2 estimate truncation error. The second term
        // bounds cancellation/roundoff by 64 eps times the sampled value scale / h.
        let h = T::from_f64(T::EPSILON.to_f64().cbrt() * values[i].abs().max(1.0));
        let diff = |h: T| {
            let (mut a, mut b) = (x, x);
            a[i] = a[i] + h;
            b[i] = b[i] - h;
            let (fa, fb) = (plain(a).unwrap(), plain(b).unwrap());
            core::array::from_fn::<_, K, _>(|k| {
                (
                    (fa[k] - fb[k]).to_f64() / (2.0 * h.to_f64()),
                    fa[k].abs().to_f64() + fb[k].abs().to_f64(),
                )
            })
        };
        let (coarse, fine) = (diff(h), diff(h / T::from_f64(2.0)));
        for k in 0..K {
            let (d, scale) = fine[k];
            let bound =
                8.0 * (coarse[k].0 - d).abs() + 64.0 * T::EPSILON.to_f64() * scale / h.to_f64();
            assert!(
                (exact.gradients[k][i].to_f64() - d).abs() <= bound,
                "{name} gradient output {k} input {i}: {} vs {d}, bound {bound}",
                exact.gradients[k][i].to_f64()
            );
        }
    }
}

fn audit_uncertainty_errors<T: Float, const N: usize, const K: usize>(
    name: &str,
    x: [T; N],
    std: [T; N],
    plain: &impl Fn([T; N]) -> Result<[T; K], Error<T>>,
    propagate: &impl Fn(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<
        ricemath_dynamics::uncertain::PropagatedMany<T, N, K>,
        UncertainError<T>,
    >,
) {
    let zero = [T::ZERO; N];
    audit_bad_correlations(name, x, std, &propagate);
    for i in 0..N {
        for bad in [T::from_f64(-1.0), T::NAN, T::INFINITY] {
            let mut s = std;
            s[i] = bad;
            assert!(
                matches!(propagate(x, s, None), Err(UncertainError::BadStdDev { .. })),
                "{name} std {i}"
            );
        }
        for bad in [T::NAN, T::INFINITY, T::from_f64(-1.0), T::ZERO] {
            let mut v = x;
            v[i] = bad;
            if let Err(expected) = plain(v) {
                assert!(
                    matches!(propagate(v, zero, None), Err(UncertainError::Plain(e)) if e == expected),
                    "{name} value {i}"
                );
            }
        }
        for extreme in [T::MAX, T::MIN_POSITIVE, T::MIN_POSITIVE * T::EPSILON] {
            let mut v = x;
            v[i] = extreme;
            if let Ok(p) = propagate(v, zero, None) {
                for output in p.outputs.iter().flatten() {
                    assert!(
                        !output.value.is_nan() && !output.std_dev.is_nan(),
                        "{name} extreme {i}"
                    );
                }
            }
        }
    }
}

fn audit_bad_correlations<T: Float, const N: usize, const K: usize>(
    name: &str,
    x: [T; N],
    std: [T; N],
    propagate: &impl Fn(
        [T; N],
        [T; N],
        Option<&[[T; N]; N]>,
    ) -> Result<
        ricemath_dynamics::uncertain::PropagatedMany<T, N, K>,
        UncertainError<T>,
    >,
) {
    let identity =
        core::array::from_fn(|i| core::array::from_fn(|j| if i == j { T::ONE } else { T::ZERO }));
    let mut bad_corr = identity;
    bad_corr[0][0] = T::ZERO;
    assert!(
        matches!(
            propagate(x, std, Some(&bad_corr)),
            Err(UncertainError::BadCorrelation { .. })
        ),
        "{name}"
    );
    if N > 1 {
        bad_corr = identity;
        bad_corr[0][1] = T::from_f64(0.25);
        assert!(
            matches!(
                propagate(x, std, Some(&bad_corr)),
                Err(UncertainError::BadCorrelation { .. })
            ),
            "{name}"
        );
        bad_corr[1][0] = T::from_f64(1.5);
        bad_corr[0][1] = T::from_f64(1.5);
        assert!(
            matches!(
                propagate(x, std, Some(&bad_corr)),
                Err(UncertainError::BadCorrelation { .. })
            ),
            "{name}"
        );
    }
}

fn all_uncertainty_families<T: Float>() {
    let sys = |w, z| Sdof::new(w, z);
    macro_rules! constructor {
        ($name:literal, $plain:ident, $prop:ident, $u:ident) => {
            audit_uncertainty::<T, 2, 2>(
                $name,
                [3.25, 0.125],
                |[a, b]| Sdof::$plain(a, b).map(|s| [s.omega, s.zeta]),
                Sdof::$prop,
                |[a, b]| Sdof::$u(a, b),
            );
        };
    }
    constructor!("new", new, new_propagate, new_u);
    constructor!(
        "from_period",
        from_period,
        from_period_propagate,
        from_period_u
    );
    audit_uncertainty::<T, 3, 2>(
        "from_mass_stiffness",
        [1.75, 8.5, 0.375],
        |[m, k, c]| Sdof::from_mass_stiffness(m, k, c).map(|s| [s.omega, s.zeta]),
        Sdof::<T>::from_mass_stiffness_propagate,
        |[m, k, c]| Sdof::from_mass_stiffness_u(m, k, c),
    );
    macro_rules! query {
        ($name:literal, $plain:ident, $prop:ident, $u:ident) => {
            audit_uncertainty::<T, 2, 1>(
                $name,
                [3.25, 0.125],
                |[w, z]| sys(w, z).map(|s| [s.$plain()]),
                |v, s, r| Sdof::$prop(v, s, r).map(many),
                |[w, z]| Sdof::$u(w, z).map(|o| [Ok(o)]),
            );
        };
    }
    query!("period", period, period_propagate, period_u);
    query!(
        "damped_omega",
        damped_omega,
        damped_omega_propagate,
        damped_omega_u
    );
    history_uncertainty_families::<T>();
    scalar_uncertainty_families::<T>();
}

fn history_uncertainty_families<T: Float>() {
    use ricemath_dynamics::free::*;
    use ricemath_dynamics::pulse::*;
    let sys = |w, z| Sdof::new(w, z);
    audit_uncertainty::<T, 5, 3>(
        "free_response",
        [3.25, 0.125, 0.75, -0.375, 0.625],
        |[w, z, u, v, t]| free_response(&sys(w, z)?, u, v, t),
        free_response_propagate,
        |[w, z, u, v, t]| free_response_u(w, z, u, v, t).map(|o| [o.u, o.v, o.a]),
    );
    audit_uncertainty::<T, 3, 2>(
        "step_response",
        [3.25, 0.125, 0.625],
        |[w, z, t]| step_response(&sys(w, z)?, t),
        step_response_propagate,
        |[w, z, t]| step_response_u(w, z, t).map(|o| [o.u, o.v]),
    );
    macro_rules! pulse {
        ($name:literal, $plain:ident, $prop:ident, $u:ident) => {
            audit_uncertainty::<T, 4, 2>(
                $name,
                [3.25, 0.125, 1.25, 0.375],
                |[w, z, td, t]| $plain(&sys(w, z)?, td, t),
                $prop,
                |[w, z, td, t]| $u(w, z, td, t).map(|o| [o.u, o.v]),
            );
        };
    }
    pulse!(
        "rectangle",
        rectangular_pulse_response,
        rectangular_pulse_response_propagate,
        rectangular_pulse_response_u
    );
    pulse!(
        "ramp",
        ramp_step_response,
        ramp_step_response_propagate,
        ramp_step_response_u
    );
    pulse!(
        "half_sine",
        half_sine_pulse_response,
        half_sine_pulse_response_propagate,
        half_sine_pulse_response_u
    );
    pulse!(
        "triangle",
        triangular_pulse_response,
        triangular_pulse_response_propagate,
        triangular_pulse_response_u
    );
}

fn scalar_uncertainty_families<T: Float>() {
    use ricemath_dynamics::damping::*;
    use ricemath_dynamics::harmonic::*;
    use ricemath_dynamics::modal::cqc_correlation_propagate;
    audit_uncertainty::<T, 2, 5>(
        "harmonic",
        [0.125, 0.75],
        |[z, r]| harmonic_response(z, r),
        harmonic_response_propagate,
        |[z, r]| harmonic_response_u(z, r).map(|o| [o.rd, o.phase, o.rv, o.ra, o.tr]),
    );
    audit_uncertainty::<T, 1, 2>(
        "resonance_peak",
        [0.1875],
        |[z]| resonance_peak(z),
        resonance_peak_propagate,
        |[z]| resonance_peak_u(z).map(|o| [o.ratio, o.amplification]),
    );
    audit_uncertainty::<T, 4, 2>(
        "rayleigh_coefficients",
        [3.25, 9.5, 0.0625, 0.09375],
        |[wi, wj, zi, zj]| rayleigh_coefficients(wi, wj, zi, zj),
        rayleigh_coefficients_propagate,
        |[wi, wj, zi, zj]| rayleigh_coefficients_u(wi, wj, zi, zj).map(|o| [o.a0, o.a1]),
    );
    audit_uncertainty::<T, 3, 1>(
        "rayleigh_ratio",
        [0.5, 0.0625, 3.25],
        |[a, b, w]| rayleigh_ratio(a, b, w).map(|o| [o]),
        |v, s, r| rayleigh_ratio_propagate(v, s, r).map(many),
        |[a, b, w]| rayleigh_ratio_u(a, b, w).map(|o| [Ok(o)]),
    );
    audit_uncertainty::<T, 2, 1>(
        "decay",
        [3.25, 0.75],
        |[a, b]| zeta_from_decay(a, b, 3).map(|o| [o]),
        |v, s, r| zeta_from_decay_propagate(v, s, 3, r).map(many),
        |[a, b]| zeta_from_decay_u(a, b, 3).map(|o| [Ok(o)]),
    );
    audit_uncertainty::<T, 2, 1>(
        "half_power",
        [3.25, 4.75],
        |[a, b]| zeta_from_half_power(a, b).map(|o| [o]),
        |v, s, r| zeta_from_half_power_propagate(v, s, r).map(many),
        |[a, b]| zeta_from_half_power_u(a, b).map(|o| [Ok(o)]),
    );
    audit_uncertainty::<T, 2, 1>(
        "cqc_correlation",
        [1.25, 0.125],
        |[b, z]| cqc_correlation(b, z).map(|o| [o]),
        |v, s, r| cqc_correlation_propagate(v, s, r).map(many),
        |[b, z]| cqc_correlation_u(b, z).map(|o| [Ok(o)]),
    );
}

/// Given all uncertainty families, when their values, gradients, errors and forms are compared, then their contracts hold.
#[test]
fn every_uncertainty_family_contract_f64() {
    all_uncertainty_families::<f64>();
}

#[test]
fn every_uncertainty_family_contract_f32() {
    all_uncertainty_families::<f32>();
}

/// Given a large finite slope and small uncertainty, when correlation is identity,
/// then scaling before multiplying slopes keeps the finite sigma and uncorrelated bits.
#[test]
fn identity_correlation_scales_large_gradients_before_products() {
    let x = [1e-100_f64, 0.125];
    let s = [1e-210_f64, 0.0];
    let a = Sdof::period_propagate(x, s, None).unwrap();
    let b = Sdof::period_propagate(x, s, Some(&[[1.0, 0.0], [0.0, 1.0]])).unwrap();
    assert_eq!(a, b);
    let expected = core::f64::consts::TAU * (s[0] / (x[0] * x[0]));
    let bound = 64.0 * f64::EPSILON * expected;
    assert!((a.output.std_dev - expected).abs() <= bound);
    assert!(a.output.std_dev > 0.0 && a.output.std_dev.is_finite());
}

/// Given supplemental independent values, both types must check every component and case count.
#[test]
fn closure_points_f64() {
    closure_replay::<f64>();
}

#[test]
fn closure_points_f32() {
    closure_replay::<f32>();
}

fn closure_eval<T: Float>(name: &str, a: &[f64]) -> Vec<T> {
    let x = |i: usize| T::from_f64(a[i]);
    let load: Vec<T> = a.iter().map(|v| T::from_f64(*v)).collect();
    match name {
        "system" => {
            let s = Sdof::from_mass_stiffness(x(0), x(1), x(2)).unwrap();
            let p = Sdof::from_period(s.period(), s.zeta).unwrap();
            vec![s.omega, s.zeta, s.period(), s.damped_omega(), p.omega]
        }
        "modes" => {
            let n: usize = a[0].to_string().parse().unwrap();
            let mut values = vec![T::ZERO; n];
            let mut vectors = vec![T::ZERO; n * n];
            modes(
                &load[1..=n * n],
                &load[1 + n * n..],
                n,
                &mut values,
                &mut vectors,
                &mut vec![T::ZERO; 3 * n * n],
            )
            .unwrap();
            values.extend(vectors);
            values
        }
        "participation" => participation(&load[..4], 2, &load[4..6], &load[6..])
            .unwrap()
            .to_vec(),
        "srss" => vec![srss(&load).unwrap()],
        "cqc" => vec![cqc(&load[1..4], &load[4..], x(0)).unwrap()],
        "cqc_correlation" => vec![cqc_correlation(x(0), x(1)).unwrap()],
        "half_sine_pulse_response" => ricemath_dynamics::pulse::half_sine_pulse_response(
            &Sdof::new(x(0), x(1)).unwrap(),
            x(2),
            x(3),
        )
        .unwrap()
        .to_vec(),
        "triangular_pulse_response" => ricemath_dynamics::pulse::triangular_pulse_response(
            &Sdof::new(x(0), x(1)).unwrap(),
            x(2),
            x(3),
        )
        .unwrap()
        .to_vec(),
        "newmark" | "central_difference" | "piecewise_exact" => {
            let s = Sdof::new(x(0), x(1)).unwrap();
            let mut out = vec![[T::ZERO; 3]; a.len() - 7];
            match name {
                "newmark" => newmark(&s, x(5), x(6), x(2), &load[7..], [x(3), x(4)], &mut out),
                "central_difference" => {
                    central_difference(&s, x(2), &load[7..], [x(3), x(4)], &mut out)
                }
                _ => piecewise_exact(&s, x(2), &load[7..], [x(3), x(4)], &mut out),
            }
            .unwrap();
            out.into_iter().flatten().collect()
        }
        _ => eval::<T>(name, a).unwrap(),
    }
}

fn closure_replay<T: Float>() {
    let mut counts = std::collections::BTreeMap::new();
    let mut worst = std::collections::BTreeMap::<&str, f64>::new();
    for line in include_str!("sverif/generated/closure_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let c: Vec<_> = line.split('\t').collect();
        assert_eq!(c.len(), 8);
        if c[7] != "both"
            && c[7]
                != if T::EPSILON.to_f64() > 1e-10 {
                    "f32"
                } else {
                    "f64"
                }
        {
            continue;
        }
        let (args, want, scales) = (list(c[1]), list(c[2]), list(c[3]));
        let factors = list(if T::EPSILON.to_f64() > 1e-10 {
            c[4]
        } else {
            c[5]
        });
        let got = closure_eval::<T>(c[0], &args);
        assert_eq!(got.len(), want.len());
        assert_eq!(scales.len(), want.len());
        assert_eq!(factors.len(), want.len());
        for (((g, w), scale), k) in got.iter().zip(want).zip(scales).zip(factors) {
            assert!(k >= 16.0 && k.log2().fract() == 0.0 && scale > 0.0);
            let ratio = (g.to_f64() - w).abs() / (k * T::EPSILON.to_f64() * scale);
            assert!(
                ratio <= 1.0,
                "{} {:?}: {} want {w}, ratio {ratio}",
                c[0],
                args,
                g.to_f64()
            );
            let m = worst.entry(c[0]).or_default();
            *m = m.max(ratio);
        }
        *counts.entry(c[0]).or_insert(0) += 1;
    }
    for (name, minimum) in [
        ("modes", 1000),
        ("system", 10),
        ("free_response", 30),
        ("newmark", 10),
        ("central_difference", 5),
        ("piecewise_exact", 5),
        ("participation", 10),
        ("srss", 10),
        ("cqc", 10),
        ("cqc_correlation", 10),
        ("half_sine_pulse_response", 10),
        ("triangular_pulse_response", 10),
    ] {
        assert!(
            counts.get(name).copied().unwrap_or(0) >= minimum,
            "{name}: {counts:?}"
        );
    }
    eprintln!("closure maximum error/bound: {worst:?}");
}

fn extension_history_edges<T: Float>() {
    use ricemath_dynamics::newmark::newmark_bilinear;
    use ricemath_dynamics::piecewise::energy_history;
    let f = T::from_f64;
    let s = Sdof::new(f(2.0), f(0.05)).unwrap();
    // These extensions start from rest; a ground record has initial relative acceleration -ag[0].
    let mut bilinear = [[f(123.0); 4]; 2];
    newmark_bilinear(&s, f(1.0), f(0.1), f(0.1), &[f(0.5)], &mut bilinear).unwrap();
    assert_eq!(bilinear[0], [T::ZERO, T::ZERO, f(0.5), T::ZERO]);
    assert_eq!(bilinear[1], [f(123.0); 4]);
    let mut energy = [[f(123.0); 4]; 2];
    energy_history(&s, f(0.1), &[f(0.5)], &mut energy).unwrap();
    assert_eq!(energy[0], [T::ZERO; 4]);
    assert_eq!(energy[1], [f(123.0); 4]);
    for empty in [false, true] {
        let load: &[T] = if empty { &[] } else { &[T::ONE, T::ONE] };
        let mut out = [[f(123.0); 4]; 1];
        assert!(
            matches!(newmark_bilinear(&s, T::ONE, f(0.1), f(0.1), load, &mut out), Err(Error::InvalidInput { name, .. }) if name == if empty { "p" } else { "out" })
        );
        assert_eq!(out, [[f(123.0); 4]; 1]);
        assert!(
            matches!(energy_history(&s, f(0.1), load, &mut out), Err(Error::InvalidInput { name, .. }) if name == if empty { "ag" } else { "out" })
        );
        assert_eq!(out, [[f(123.0); 4]; 1]);
    }
}

fn extension_modal_edges<T: Float>() {
    use ricemath_dynamics::modal::{ModalBasis, modal_time_history};
    let f = T::from_f64;
    let eig = [f(4.0)];
    let one = [T::ONE];
    let basis = || ModalBasis {
        n: 1,
        omega2: &eig,
        phi: &one,
        gamma: &one,
    };
    let (mut work, mut out) = ([[f(123.0); 3]; 2], [f(123.0); 2]);
    modal_time_history(basis(), f(0.05), &[f(0.5)], f(0.1), 0, &mut work, &mut out).unwrap();
    assert_eq!(out, [T::ZERO, f(123.0)]);
    assert_eq!(work[0], [T::ZERO, T::ZERO, f(0.5)]);
    assert_eq!(work[1], [f(123.0); 3]);
    for (record, wlen, olen, field) in [(0, 2, 2, "ag"), (2, 2, 1, "out"), (2, 1, 2, "work")] {
        let (mut w, mut o) = ([[f(123.0); 3]; 2], [f(123.0); 2]);
        assert!(
            matches!(modal_time_history(basis(), f(0.05), &[T::ONE; 2][..record], f(0.1), 0, &mut w[..wlen], &mut o[..olen]), Err(Error::InvalidInput { name, .. }) if name == field)
        );
        assert_eq!(w, [[f(123.0); 3]; 2]);
        assert_eq!(o, [f(123.0); 2]);
    }
}

fn extension_mdof_edges<T: Float>() {
    use ricemath_dynamics::newmark::{MdofMatrices, newmark_mdof, newmark_mdof_work_len};
    let f = T::from_f64;
    let mut w = vec![f(123.0); newmark_mdof_work_len(1) + 1];
    let mut o = [f(123.0); 4];
    newmark_mdof(
        MdofMatrices {
            m: &[T::ONE],
            c: &[f(0.25)],
            k: &[f(4.0)],
        },
        1,
        f(0.1),
        &[f(0.5)],
        [&[f(0.25)], &[f(-0.5)]],
        &mut w,
        &mut o,
    )
    .unwrap();
    assert_eq!(o, [f(0.25), f(-0.5), f(-0.375), f(123.0)]);
    assert_eq!(*w.last().unwrap(), f(123.0));
    for (record, olen, field) in [(0, 4, "p"), (2, 4, "out")] {
        let mut o = [f(123.0); 6];
        let mut w = vec![f(123.0); newmark_mdof_work_len(1)];
        assert!(
            matches!(newmark_mdof(MdofMatrices { m: &[T::ONE], c: &[f(0.25)], k: &[f(4.0)] }, 1, f(0.1), &[T::ONE; 2][..record], [&[T::ZERO], &[T::ZERO]], &mut w, &mut o[..olen]), Err(Error::InvalidInput { name, .. }) if name == field)
        );
        assert_eq!(o, [f(123.0); 6]);
        assert!(w.iter().all(|&v| v == f(123.0)));
    }
}

#[test]
fn extension_one_sample_and_errors_preserve_buffers_both_types() {
    extension_history_edges::<f64>();
    extension_history_edges::<f32>();
    extension_modal_edges::<f64>();
    extension_modal_edges::<f32>();
    extension_mdof_edges::<f64>();
    extension_mdof_edges::<f32>();
}

fn post_pulse_and_harmonic<T: Float>() {
    type Pulse<T> = fn(&Sdof<T>, T, T) -> Result<[T; 2], Error<T>>;
    let f = T::from_f64;
    let s = Sdof::new(f(3.0), f(0.05)).unwrap();
    let pulses: [Pulse<T>; 3] = [
        rectangular_pulse_response,
        ricemath_dynamics::pulse::half_sine_pulse_response,
        ricemath_dynamics::pulse::triangular_pulse_response,
    ];
    for pulse in pulses {
        for duration in [0.25, 0.5, 1.0] {
            let at_end = pulse(&s, f(duration), f(duration)).unwrap();
            for elapsed in [0.125, 0.5, 2.0] {
                let propagated = free_response(&s, at_end[0], at_end[1], f(elapsed)).unwrap();
                let got = pulse(&s, f(duration), f(duration + elapsed)).unwrap();
                let scale = at_end[0].abs() + at_end[1].abs() / s.omega;
                for (i, (g, w)) in got.into_iter().zip(propagated).enumerate() {
                    // The free-state spec scale, including the velocity's natural frequency.
                    let natural = if i == 0 {
                        T::ONE
                    } else {
                        s.omega + T::TWO * s.zeta * s.omega
                    };
                    assert!(
                        (g - w).abs()
                            <= f(64.0)
                                * T::EPSILON
                                * scale
                                * (T::ONE + s.omega * f(elapsed))
                                * natural
                    );
                }
            }
        }
    }
    let samples: u32 = 8001;
    let step = f(core::f64::consts::TAU / 200.0);
    let ag: Vec<T> = (0..samples)
        .map(|i| (f(f64::from(i)) * step).sin())
        .collect();
    let mut out = [[T::ZERO; 3]; 1];
    response_spectrum(&ag, step, f(0.05), &[f(core::f64::consts::TAU)], &mut out).unwrap();
    let expected = f(10.0); // Resonant Rd = 1/(2 zeta), spec/harmonic.yaml.
    // Linear interpolation of sin has error <= dt^2/8; transient decays as exp(-zeta*t).
    let interpolation = expected * step * step / f(8.0);
    let transient = expected * (-f(0.05) * step * f(f64::from(samples - 1))).exp();
    let roundoff = f(64.0) * T::EPSILON * expected * (T::ONE + step * f(f64::from(samples)));
    assert!((out[0][2] - expected).abs() <= interpolation + transient + roundoff);
}

#[test]
fn post_pulse_free_state_and_harmonic_spectrum_both_types() {
    post_pulse_and_harmonic::<f64>();
    post_pulse_and_harmonic::<f32>();
}
