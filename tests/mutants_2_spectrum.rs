//! Tests that pin the behaviour of `src/spectrum.rs` at signs, operators and limits.
use ricemath_dynamics::spectrum::{
    constant_ductility_spectrum, ductility_demand, response_spectrum_total,
    yield_strength_for_ductility,
};
use ricemath_dynamics::{Error, Float, Sdof, piecewise_exact};

fn record<T: Float>(n: u32) -> Vec<T> {
    (0..n)
        .map(|i| {
            let x = f64::from(i);
            T::from_f64(0.4 + (0.37 * x).sin() + 0.5 * (1.3 * x).cos() * (0.05 * x).exp())
        })
        .collect()
}

fn name_of<T: Float, V>(r: Result<V, Error<T>>) -> &'static str {
    let text = match &r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(_) => "other-error",
        Ok(_) => "ok",
    };
    drop(r);
    text
}

#[test]
fn total_spectrum_matches_exact_history() {
    let dt = 0.02_f64;
    let zeta = 0.05;
    let ag = record::<f64>(40);
    let load: Vec<f64> = ag.iter().map(|g| -g).collect();
    let periods = [0.3, 0.8, 1.7];
    let mut work = vec![[0.0; 3]; ag.len()];
    let mut out = [[0.0; 2]; 3];
    response_spectrum_total(&ag, dt, zeta, &periods, &mut work, &mut out).unwrap();
    for (k, &period) in periods.iter().enumerate() {
        let sys = Sdof::from_period(period, zeta).unwrap();
        let mut hist = vec![[0.0; 3]; ag.len()];
        piecewise_exact(&sys, dt, &load, [0.0, 0.0], &mut hist).unwrap();
        let sv = hist.iter().fold(0.0_f64, |m, r| m.max(r[1].abs()));
        let sa = hist
            .iter()
            .zip(&ag)
            .fold(0.0_f64, |m, (r, g)| m.max((r[2] + g).abs()));
        assert!((out[k][0] - sv).abs() <= 1e-10 * sv.max(1.0), "sv {k}");
        assert!((out[k][1] - sa).abs() <= 1e-10 * sa.max(1.0), "sa {k}");
        if k == periods.len() - 1 {
            for (row, want) in work.iter().zip(&hist) {
                for c in 0..3 {
                    assert!((row[c] - want[c]).abs() <= 1e-10 * (1.0 + want[c].abs()));
                }
            }
        }
    }
}

#[test]
fn total_spectrum_buffer_limits() {
    let ag = record::<f64>(4);
    let mut out = [[0.0; 2]; 2];
    let mut exact = [[0.0; 3]; 4];
    assert!(response_spectrum_total(&ag, 0.01, 0.05, &[1.0, 2.0], &mut exact, &mut out).is_ok());
    let mut longer = [[0.0; 3]; 6];
    let mut more = [[0.0; 2]; 3];
    assert!(response_spectrum_total(&ag, 0.01, 0.05, &[1.0, 2.0], &mut longer, &mut more).is_ok());
    assert_eq!(longer[5], [0.0; 3]);
    let mut short = [[0.0; 3]; 3];
    let r = response_spectrum_total(&ag, 0.01, 0.05, &[1.0], &mut short, &mut out);
    assert_eq!(name_of(r), "work");
    let r = response_spectrum_total(&ag, 0.01, 0.05, &[1.0, 2.0], &mut exact, &mut out[..1]);
    assert_eq!(name_of(r), "out");
}

/// Documented contract: scan `f0 (1 - j/200)`, then bisect with 60 halvings or width `4 eps f0`.
fn reference_strength<T: Float>(
    sys: &Sdof<T>,
    mu: T,
    h: T,
    dt: T,
    ag: &[T],
    work: &mut [[T; 4]],
) -> T {
    let f0 = ductility_demand(sys, T::ONE, T::ONE, dt, ag, work).unwrap();
    let mut high = f0;
    for j in 1..200 {
        let mut low = f0 * (T::ONE - T::from_u32(j) / T::from_f64(200.0));
        if ductility_demand(sys, low, h, dt, ag, work).unwrap() >= mu {
            for _ in 0..60 {
                if high - low <= T::from_f64(4.0) * T::EPSILON * f0 {
                    break;
                }
                let mid = low + (high - low) * T::HALF;
                if ductility_demand(sys, mid, h, dt, ag, work).unwrap() >= mu {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            return low + (high - low) * T::HALF;
        }
        high = low;
    }
    panic!("no crossing");
}

fn strength_bits<T: Float>() {
    let ag = record::<T>(60);
    for (period, mu, h) in [(0.7, 2.0, 0.05), (1.1, 3.0, 0.0), (0.4, 1.5, 0.1)] {
        let sys = Sdof::from_period(T::from_f64(period), T::from_f64(0.05)).unwrap();
        let (mu, h, dt) = (T::from_f64(mu), T::from_f64(h), T::from_f64(0.02));
        let mut w1 = vec![[T::ZERO; 4]; ag.len()];
        let mut w2 = vec![[T::ZERO; 4]; ag.len()];
        let got = yield_strength_for_ductility(&sys, mu, h, dt, &ag, &mut w1).unwrap();
        let want = reference_strength(&sys, mu, h, dt, &ag, &mut w2);
        assert_eq!(got.to_f64(), want.to_f64(), "result bits");
        // The last trial left in `work` shows how many halvings ran.
        assert_eq!(w1, w2, "work after return");
    }
}

#[test]
fn strength_matches_documented_bisection_bits() {
    strength_bits::<f64>();
    strength_bits::<f32>();
}

#[test]
fn hardening_limits_in_spectrum() {
    let ag = record::<f64>(8);
    let mut work = [[0.0; 4]; 8];
    let mut out = [[0.0; 3]; 1];
    for h in [0.0, 1.0] {
        let r = constant_ductility_spectrum(&ag, 0.01, 0.05, 1.0, h, &[1.0], &mut work, &mut out);
        assert!(r.is_ok(), "hardening {h}");
    }
    // An out-of-range hardening is named before periods and buffers are looked at.
    for h in [-0.5, 1.5, 2.0, f64::NAN] {
        let r = constant_ductility_spectrum(&ag, 0.01, 0.05, 2.0, h, &[], &mut work, &mut out);
        assert_eq!(name_of(r), "hardening", "hardening {h}");
        let r = constant_ductility_spectrum(&ag, 0.01, 0.05, 2.0, h, &[1.0], &mut work, &mut []);
        assert_eq!(name_of(r), "hardening", "hardening {h}");
    }
}

#[test]
fn check_ductility_rules_and_order() {
    let sys = Sdof::new(3.0_f64, 0.05).unwrap();
    let ag = [0.0, 1.0, 0.5];
    let mut work = [[7.0; 4]; 3];
    for h in [-0.5, -1e-9, 1.5, 1.000_001, 2.0, f64::NAN, f64::INFINITY] {
        let r = ductility_demand(&sys, 1.0, h, 0.01, &ag, &mut work);
        assert_eq!(name_of(r), "hardening", "hardening {h}");
        let r = yield_strength_for_ductility(&sys, 2.0, h, 0.01, &ag, &mut work);
        assert_eq!(name_of(r), "hardening", "hardening {h}");
        // hardening is checked before dt, ag and work
        let r = ductility_demand(&sys, 1.0, h, 0.0, &[], &mut []);
        assert_eq!(name_of(r), "hardening", "hardening {h}");
        assert_eq!(work, [[7.0; 4]; 3]);
    }
    for h in [0.0, 1.0] {
        assert!(ductility_demand(&sys, 1.0, h, 0.01, &ag, &mut work).is_ok());
    }
    let r = ductility_demand(&sys, 1.0, 0.5, 0.0, &[], &mut []);
    assert_eq!(name_of(r), "dt");
    let r = ductility_demand(&sys, 1.0, 0.5, 0.01, &[], &mut []);
    assert_eq!(name_of(r), "ag");
    let mut work = [[7.0; 4]; 2];
    let r = ductility_demand(&sys, 1.0, 0.5, 0.01, &ag, &mut work);
    assert_eq!(name_of(r), "work");
    assert_eq!(work, [[7.0; 4]; 2]);
}
