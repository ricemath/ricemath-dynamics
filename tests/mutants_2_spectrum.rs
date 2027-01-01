//! Tests that pin the behaviour of `src/spectrum.rs` at signs, operators and limits.
mod common;

use common::Case;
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
        assert!(
            (out[k][0] - sv).abs()
                <= 64.0 * f64::EPSILON * sv * (1.0 + sys.omega * dt * f64::from(40)),
            "sv {k}"
        );
        assert!(
            (out[k][1] - sa).abs()
                <= 64.0 * f64::EPSILON * sa * (1.0 + sys.omega * dt * f64::from(40)),
            "sa {k}"
        );
        if k == periods.len() - 1 {
            for (row, want) in work.iter().zip(&hist) {
                for c in 0..3 {
                    assert!(
                        (row[c] - want[c]).abs()
                            <= 64.0
                                * f64::EPSILON
                                * hist.iter().map(|r| r[c].abs()).fold(0.0_f64, f64::max)
                                * (1.0 + sys.omega * dt * f64::from(40))
                    );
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

fn elastic_rows<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let ag = c.record::<T>(c.count(2));
    let mut out = vec![[T::ZERO; 3]; usize::from(!c.short())];
    ricemath_dynamics::spectrum::response_spectrum(&ag, c.arg(0), c.arg(1), &[c.arg(3)], &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

#[test]
fn elastic_fixture_routes() {
    assert_eq!(
        common::replay::<f64, _>("response_spectrum", "-", elastic_rows).rows,
        53
    );
    assert_eq!(
        common::replay::<f32, _>("response_spectrum", "-", elastic_rows).rows,
        53
    );
}

fn strength_boundary<T: Float>() {
    // Given omega=1, dt=2, zero damping and loads [0,2], the single
    // average-acceleration step has u=2-fy after yielding (force balance).
    // Ductility 3 therefore has the exact crossing fy=1/2, and f0=1.
    let sys = Sdof::new(T::ONE, T::ZERO).unwrap();
    let ag = [T::ZERO, T::TWO];
    let mut work = [[T::ZERO; 4]; 2];
    let fy = yield_strength_for_ductility(&sys, T::from_f64(3.0), T::ZERO, T::TWO, &ag, &mut work)
        .unwrap();
    // When the width limit is reached, the midpoint stays above the exact
    // crossing; running all 60 halvings would round down to the crossing.
    assert!(fy > T::HALF);
    assert!(fy - T::HALF <= T::TWO * T::EPSILON);
    let trial = work[1][3];
    assert!(trial > fy, "scratch retains the final upper-side trial");
    assert!(trial - T::HALF <= T::from_f64(8.0) * T::EPSILON);
}

#[test]
fn strength_stops_at_width_limit() {
    strength_boundary::<f64>();
    strength_boundary::<f32>();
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

fn initial_rest<T: Float>() {
    // Given one nonzero ground sample, there is no elapsed time to respond.
    let ground = T::from_f64(3.0);
    let sentinel = T::from_f64(7.0);
    let mut work = [[sentinel; 3]; 2];
    let mut out = [[sentinel; 2]; 2];
    response_spectrum_total(
        &[ground],
        T::HALF,
        T::from_f64(0.2),
        &[T::TWO],
        &mut work,
        &mut out,
    )
    .unwrap();
    // Then initial relative acceleration balances the ground, peaks are zero,
    // and oversized caller buffers retain their unused rows.
    assert_eq!(work[0], [T::ZERO, T::ZERO, -ground]);
    assert_eq!(out[0], [T::ZERO; 2]);
    assert_eq!(work[1], [sentinel; 3]);
    assert_eq!(out[1], [sentinel; 2]);
}

#[test]
fn total_spectrum_starts_at_rest_and_preserves_buffer_tails() {
    initial_rest::<f32>();
    initial_rest::<f64>();
}
