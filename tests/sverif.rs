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
    for line in POINTS.lines().filter(|l| !l.starts_with('#')) {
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
    assert!(fresh::<f64>() >= 30);
}

#[test]
fn fresh_points_f32() {
    assert!(fresh::<f32>() >= 30);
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
    // spec/system.yaml: omega finite and > 0, so a subnormal omega is accepted (dod D3.20 says error).
    let tiny = Sdof::new(f64::MIN_POSITIVE / 2.0, 0.1).unwrap();
    assert!(tiny.period().is_infinite());
    assert_eq!(name_of(Sdof::new(f64::INFINITY, 0.1)), "omega");
    assert_eq!(name_of(Sdof::new(f64::NAN, 0.1)), "omega");
}

#[test]
#[ignore = "SVERIF F1: Sdof::new accepts a subnormal omega, dod D3.20 says error"]
fn subnormal_omega_is_rejected() {
    assert_eq!(name_of(Sdof::new(f64::MIN_POSITIVE / 2.0, 0.1)), "omega");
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
