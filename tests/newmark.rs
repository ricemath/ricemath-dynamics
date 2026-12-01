//! Newmark fixture replay and independent energy, convergence, and input properties.

mod common;

use common::Case;
use ricemath_dynamics::newmark::newmark;
use ricemath_dynamics::{Error, Float, Sdof, free_response};

fn history<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let n = c.count(7);
    let p = c.record::<T>(n);
    let len = if c.short() { n.saturating_sub(1) } else { n };
    let mut out = vec![[T::ZERO; 3]; len];
    newmark(
        &s,
        c.arg(2),
        c.arg(3),
        c.arg(4),
        &p,
        [c.arg(5), c.arg(6)],
        &mut out,
    )?;
    Ok(out.iter().flatten().copied().collect())
}

#[test]
fn replay_average_and_linear_f64_and_f32() {
    for (method, rows, errors) in [("average", 132, 6), ("linear", 108, 0)] {
        let a = common::replay::<f64, _>("newmark", method, history);
        let b = common::replay::<f32, _>("newmark", method, history);
        assert_eq!((a.rows, a.error_rows), (rows, errors));
        assert_eq!((b.rows, b.error_rows), (rows, errors));
    }
}

#[test]
fn average_acceleration_conserves_undamped_energy() {
    let omega = core::f64::consts::TAU;
    let s = Sdof::new(omega, 0.0).unwrap();
    let p = [0.0; 1001];
    let mut out = vec![[0.0; 3]; 1001];
    newmark(&s, 0.5, 0.25, 0.01, &p, [1.0, 0.0], &mut out).unwrap();
    let e0 = omega * omega / 2.0;
    for [u, v, _] in out {
        let e = 0.5 * v * v + 0.5 * omega * omega * u * u;
        assert!(
            (e - e0).abs() <= 1e-12 * e0,
            "relative drift {}",
            (e - e0) / e0
        );
    }
}

#[test]
fn displacement_error_is_second_order() {
    let s = Sdof::new(3.0_f64, 0.05).unwrap();
    let exact = free_response(&s, 1.0, 0.0, 1.0).unwrap()[0];
    for beta in [0.25, 1.0 / 6.0] {
        let error = |dt, n| {
            let p = vec![0.0; n];
            let mut out = vec![[0.0; 3]; n];
            newmark(&s, 0.5, beta, dt, &p, [1.0, 0.0], &mut out).unwrap();
            (out[n - 1][0] - exact).abs()
        };
        let ratio = error(0.02, 51) / error(0.01, 101);
        assert!((3.5..=4.5).contains(&ratio), "beta {beta}: ratio {ratio}");
    }
}

#[test]
fn invalid_inputs_are_checked_before_output_is_written() {
    let s = Sdof::new(2.0_f64, 0.1).unwrap();
    type InvalidCase<'a> = (f64, f64, f64, &'a [f64], [f64; 2], usize, &'a str);
    let cases: &[InvalidCase<'_>] = &[
        (0.5, 0.25, 0.01, &[], [0.0, 0.0], 1, "p"),
        (0.5, 0.25, 0.01, &[0.0], [0.0, 0.0], 0, "out"),
        (0.5, 0.0, 0.01, &[0.0], [0.0, 0.0], 1, "beta"),
        (f64::NAN, 0.0, 0.0, &[], [f64::NAN; 2], 0, "gamma"),
        (0.5, f64::INFINITY, 0.0, &[], [0.0; 2], 0, "beta"),
        (0.5, 0.25, -0.01, &[0.0], [0.0; 2], 1, "dt"),
        (0.5, 0.25, 0.01, &[0.0, f64::NAN], [0.0; 2], 2, "p"),
        (0.5, 0.25, 0.01, &[0.0], [f64::INFINITY, 0.0], 1, "u0"),
        (0.5, 0.25, 0.01, &[0.0], [0.0, f64::NAN], 1, "v0"),
    ];
    for &(gamma, beta, dt, p, init, len, name) in cases {
        let mut out = vec![[123.0; 3]; len];
        let result = newmark(&s, gamma, beta, dt, p, init, &mut out);
        assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
        assert_eq!(out, vec![[123.0; 3]; len]);
    }
}

#[test]
fn one_sample_initializes_state_and_preserves_output_tail() {
    let s = Sdof::new(2.0_f64, 0.25).unwrap();
    let mut out = [[99.0; 3]; 2];
    newmark(&s, 0.5, 0.25, 0.01, &[7.0], [1.0, 2.0], &mut out).unwrap();
    assert_eq!(out, [[1.0, 2.0, 1.0], [99.0; 3]]);
}
