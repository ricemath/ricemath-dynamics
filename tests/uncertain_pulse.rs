//! The `_u` forms of the free vibration and the pulse responses: values, gradients, seams.

use ricemath_dynamics::free::{free_response_propagate, free_response_u};
use ricemath_dynamics::pulse::{
    half_sine_pulse_response, half_sine_pulse_response_propagate, half_sine_pulse_response_u,
    ramp_step_response_propagate, ramp_step_response_u, rectangular_pulse_response_propagate,
    rectangular_pulse_response_u, step_response_propagate, step_response_u,
    triangular_pulse_response_propagate, triangular_pulse_response_u,
};
use ricemath_dynamics::uncertain::{Measured, WarningKind};
use ricemath_dynamics::{
    Sdof, free_response, ramp_step_response, rectangular_pulse_response, step_response,
};

fn plain4(kind: usize, x: [f64; 4]) -> [f64; 2] {
    let sys = Sdof::new(x[0], x[1]).unwrap();
    match kind {
        0 => rectangular_pulse_response(&sys, x[2], x[3]).unwrap(),
        1 => ramp_step_response(&sys, x[2], x[3]).unwrap(),
        2 => half_sine_pulse_response(&sys, x[2], x[3]).unwrap(),
        _ => ricemath_dynamics::pulse::triangular_pulse_response(&sys, x[2], x[3]).unwrap(),
    }
}

fn prop4(
    kind: usize,
    x: [f64; 4],
    s: [f64; 4],
) -> ricemath_dynamics::uncertain::PropagatedMany<f64, 4, 2> {
    match kind {
        0 => rectangular_pulse_response_propagate(x, s, None),
        1 => ramp_step_response_propagate(x, s, None),
        2 => half_sine_pulse_response_propagate(x, s, None),
        _ => triangular_pulse_response_propagate(x, s, None),
    }
    .unwrap()
}

#[test]
fn gradients_match_central_differences_and_values_match_bits() {
    // Points away from every seam: t = 0.3 and 1.7 for a shape time of 1 (and 0.5 for the
    // triangular halves), so each branch is tested.
    for kind in 0..4 {
        for t in [0.3_f64, 0.7, 1.7] {
            let x = [6.0, 0.05, 1.0, t];
            let p = prop4(kind, x, [0.0; 4]);
            let plain = plain4(kind, x);
            for out in 0..2 {
                let f = p.outputs[out].unwrap();
                assert_eq!(f.value.to_bits(), plain[out].to_bits(), "kind {kind} t {t}");
                assert_eq!(f.std_dev, 0.0);
                for i in 0..4 {
                    let h = 1e-6 * x[i].max(1.0);
                    let (mut a, mut b) = (x, x);
                    a[i] += h;
                    b[i] -= h;
                    let fd = (plain4(kind, a)[out] - plain4(kind, b)[out]) / (2.0 * h);
                    let g = p.gradients[out][i];
                    assert!(
                        (g - fd).abs() <= 1e-6 * (1.0 + fd.abs()),
                        "kind {kind} t {t} out {out} input {i}: {g} vs {fd}"
                    );
                }
            }
        }
    }
}

#[test]
fn step_and_free_gradients_match_central_differences() {
    let sys = |w: f64, z: f64| Sdof::new(w, z).unwrap();
    let x = [6.0, 0.05, 0.9];
    let p = step_response_propagate(x, [0.0; 3], None).unwrap();
    for i in 0..3 {
        let h = 1e-6;
        let (mut a, mut b) = (x, x);
        a[i] += h;
        b[i] -= h;
        let f = |y: [f64; 3]| step_response(&sys(y[0], y[1]), y[2]).unwrap()[1];
        let fd = (f(a) - f(b)) / (2.0 * h);
        assert!(
            (p.gradients[1][i] - fd).abs() <= 1e-6 * (1.0 + fd.abs()),
            "step {i}"
        );
    }
    // The three branches of the free vibration: series, under-damped, over-damped.
    for (z, t) in [(0.05, 0.01), (0.05, 2.0), (2.0, 2.0)] {
        let x = [6.0, z, 1.0, 0.5, t];
        let p = free_response_propagate(x, [0.0; 5], None).unwrap();
        for (out, grad) in p.gradients.iter().enumerate() {
            for i in 0..5 {
                let h = 1e-6;
                let (mut a, mut b) = (x, x);
                a[i] += h;
                b[i] -= h;
                let f =
                    |y: [f64; 5]| free_response(&sys(y[0], y[1]), y[2], y[3], y[4]).unwrap()[out];
                let fd = (f(a) - f(b)) / (2.0 * h);
                let g = grad[i];
                assert!(
                    (g - fd).abs() <= 1e-5 * (1.0 + fd.abs()),
                    "free z {z} t {t} {out} {i}: {g} vs {fd}"
                );
            }
        }
    }
}

/// A fixed-seed xorshift generator and a normal deviate (Box-Muller).
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap()) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

#[test]
fn corner_std_dev_is_not_below_monte_carlo() {
    let sd = [0.0, 0.0, 0.02, 0.02];
    for kind in 0..4 {
        // The nominal point sits on the seam t = shape time (the triangular seam is t = td).
        let x = [6.0, 0.05, 1.0, 1.0];
        let p = prop4(kind, x, sd);
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        let n = 4000;
        let mut sums = [[0.0_f64; 2]; 2];
        for _ in 0..n {
            let mut y = x;
            for i in 2..4 {
                y[i] += sd[i] * rng.normal();
            }
            let f = plain4(kind, y);
            for k in 0..2 {
                sums[k][0] += f[k];
                sums[k][1] += f[k] * f[k];
            }
        }
        for k in 0..2 {
            let mean = sums[k][0] / f64::from(n);
            let mc = (sums[k][1] / f64::from(n) - mean * mean).max(0.0).sqrt();
            let o = p.outputs[k].unwrap();
            assert!(
                o.std_dev >= 0.97 * mc,
                "kind {kind} out {k}: {} vs mc {mc}",
                o.std_dev
            );
            assert_eq!(o.warning.unwrap().kind, WarningKind::NearLimit);
        }
    }
}

#[test]
fn near_limit_for_each_input_with_a_range() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = step_response_u(m(6.0, 0.1), m(0.05, 0.03), m(0.5, 0.01)).unwrap();
    assert_eq!(r.u.unwrap().warning.unwrap().input, "zeta");
    let r = step_response_u(m(6.0, 0.1), m(0.05, 0.001), m(0.5, 0.3)).unwrap();
    assert_eq!(r.u.unwrap().warning.unwrap().input, "t");
    let r =
        ramp_step_response_u(m(6.0, 0.1), m(0.05, 0.001), m(0.1, 0.06), m(0.05, 0.001)).unwrap();
    assert_eq!(r.u.unwrap().warning.unwrap().input, "tr");
    let r = rectangular_pulse_response_u(m(6.0, 4.0), m(0.05, 0.001), m(1.0, 0.0), m(0.5, 0.0))
        .unwrap();
    assert_eq!(r.v.unwrap().warning.unwrap().input, "omega");
    assert!(
        free_response_u(
            m(6.0, 0.1),
            m(0.05, 0.03),
            m(1.0, 0.0),
            m(0.0, 0.0),
            m(0.5, 0.0)
        )
        .unwrap()
        .a
        .unwrap()
        .warning
        .is_some()
    );
    assert!(
        half_sine_pulse_response_u(m(6.0, 0.1), m(0.05, 0.001), m(1.0, 0.01), m(0.4, 0.01)).is_ok()
    );
    assert!(
        triangular_pulse_response_u(m(6.0, 0.1), m(0.05, 0.001), m(1.0, 0.01), m(0.4, 0.01))
            .is_ok()
    );
}

#[test]
fn bad_inputs_and_the_half_sine_pole_are_refused() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    assert!(Measured::new(1.0_f64, f64::NAN).is_err());
    assert!(
        rectangular_pulse_response_propagate(
            [6.0, 0.05, 1.0, 0.5],
            [0.0, 0.0, 0.0, 0.0],
            Some(&[[1.0, 0.5, 0.0, 0.0]; 4])
        )
        .is_err()
    );
    // zeta = 0 and r = 1 (td = pi / omega): no single slope.
    let td = core::f64::consts::PI / 6.0;
    assert!(
        half_sine_pulse_response_u(m(6.0, 0.1), m(0.0, 0.01), m(td, 0.01), m(0.1, 0.0)).is_err()
    );
}
