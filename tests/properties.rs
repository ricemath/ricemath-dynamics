//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_dynamics::central::central_difference;
use ricemath_dynamics::pulse::rectangular_pulse_response;
use ricemath_dynamics::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Damping: the Rayleigh coefficients give back the two ratios they were made from.
#[test]
fn rayleigh_coefficients_and_ratio_are_inverse_functions() {
    law(
        11,
        [(1.0, 10.0), (11.0, 60.0), (0.01, 0.2), (0.01, 0.2)],
        |[wi, wj, zi, zj]| {
            let [a0, a1] = rayleigh_coefficients(wi, wj, zi, zj).unwrap();
            close("zeta_i", rayleigh_ratio(a0, a1, wi).unwrap(), zi, 1e-9);
            close("zeta_j", rayleigh_ratio(a0, a1, wj).unwrap(), zj, 1e-9);
        },
    );
}

/// Damping: the decay of `n` cycles at ratio `zeta` gives back `zeta`.
#[test]
fn log_decrement_round_trip() {
    law(
        12,
        [(0.001, 0.5), (1.0, 10.0), (1.0, 8.0)],
        |[z, first, n]| {
            let cycles = n.floor();
            let delta = core::f64::consts::TAU * z / (1.0 - z * z).sqrt();
            let last = first * (-delta * cycles).exp();
            let count = (1..=8_u32).find(|&c| f64::from(c) == cycles).unwrap();
            close(
                "zeta",
                zeta_from_decay(first, last, count).unwrap(),
                z,
                1e-9,
            );
        },
    );
}

/// Free vibration: the response is linear in the initial state.
#[test]
fn free_response_is_linear_in_the_initial_state() {
    law(
        14,
        [
            (1.0, 30.0),
            (0.0, 0.5),
            (-2.0, 2.0),
            (-2.0, 2.0),
            (0.0, 5.0),
            (0.5, 20.0),
        ],
        |[w, z, u0, v0, t, scale]| {
            let s = Sdof::new(w, z).unwrap();
            let one = free_response(&s, u0, v0, t).unwrap();
            let many = free_response(&s, scale * u0, scale * v0, t).unwrap();
            for (a, b) in one.iter().zip(many) {
                let tolerance =
                    1e-12 * (b.abs() + scale * one.iter().map(|x| x.abs()).fold(0.0, f64::max));
                assert!(
                    (scale * a - b).abs() <= tolerance,
                    "scale law: {} and {b}",
                    scale * a
                );
            }
        },
    );
}

/// Harmonic response: the peak of the response is not smaller than the response at resonance of the same ratio.
#[test]
fn resonance_peak_is_not_exceeded() {
    law(15, [(0.01, 0.6), (0.0, 3.0)], |[z, r]| {
        let [ratio, peak] = resonance_peak(z).unwrap();
        let response = harmonic_response(z, r).unwrap();
        assert!(
            ratio.is_finite() && peak >= 1.0 - 1e-12,
            "peak {peak} at {z}"
        );
        assert!(
            response[0] <= peak * (1.0 + 1e-9),
            "{} above the peak {peak}",
            response[0]
        );
    });
}

/// Pulse: before the end of a rectangular pulse the response is the step response.
#[test]
fn rectangular_pulse_equals_step_response_while_it_lasts() {
    law(
        16,
        [(1.0, 30.0), (0.0, 0.5), (0.5, 3.0), (0.0, 1.0)],
        |[w, z, td, f]| {
            let s = Sdof::new(w, z).unwrap();
            let t = f * td;
            let pulse = rectangular_pulse_response(&s, td, t).unwrap();
            let step = step_response(&s, t).unwrap();
            for (a, b) in pulse.iter().zip(step) {
                assert!((a - b).abs() <= 1e-12 * (1.0 + b.abs()), "{a:e} and {b:e}");
            }
        },
    );
}

/// Modal: the square root of the sum of squares is homogeneous of degree 1, and the CQC of one mode is its absolute value.
#[test]
fn srss_scale_law_and_cqc_single_mode() {
    law(
        17,
        [
            (-5.0, 5.0),
            (-5.0, 5.0),
            (0.1, 100.0),
            (1.0, 20.0),
            (0.01, 0.2),
        ],
        |[a, b, k, w, z]| {
            close(
                "srss",
                srss(&[k * a, k * b]).unwrap(),
                k * srss(&[a, b]).unwrap(),
                1e-12,
            );
            close("cqc", cqc(&[a], &[w], z).unwrap(), a.abs(), 1e-12);
        },
    );
}

/// Modal: the correlation of equal frequencies is 1, and it is the same for a ratio and its inverse.
#[test]
fn cqc_correlation_is_symmetric() {
    law(18, [(0.2, 5.0), (0.01, 0.3)], |[beta, z]| {
        close("rho(1)", cqc_correlation(1.0, z).unwrap(), 1.0, 1e-12);
        close(
            "rho(1/b)",
            cqc_correlation(1.0 / beta, z).unwrap(),
            cqc_correlation(beta, z).unwrap(),
            1e-9,
        );
    });
}

/// Modes: each mode solves `K phi = omega2 M phi` for a two-degree system.
#[test]
fn modes_solve_the_eigen_equation() {
    law(
        19,
        [
            (1.0, 5.0),
            (1.0, 5.0),
            (10.0, 100.0),
            (10.0, 100.0),
            (-5.0, 5.0),
        ],
        |[m0, m1, k0, k1, kc]| {
            let k = [k0 + k1, -k1, -k1, k1 + 1.0];
            let m = [m0, 0.0, 0.0, m1];
            let mut omega2 = [0.0; 2];
            let mut phi = [0.0; 4];
            let mut work = [0.0; modes_work_len(2)];
            modes(&k, &m, 2, &mut omega2, &mut phi, &mut work).unwrap();
            assert!(omega2[0] <= omega2[1], "order of the frequencies");
            for (j, w2) in omega2.iter().enumerate() {
                for r in 0..2 {
                    let mut left = 0.0;
                    let mut scale = 0.0;
                    for c in 0..2 {
                        left += k[r * 2 + c] * phi[j * 2 + c];
                        scale += (k[r * 2 + c] * phi[j * 2 + c]).abs();
                    }
                    let right = w2 * m[r * 2 + r] * phi[j * 2 + r];
                    assert!(
                        (left - right).abs() <= 1e-9 * (scale + right.abs()),
                        "mode {j} row {r}: {left:e}, {right:e}"
                    );
                }
            }
        },
    );
}

/// Time stepping: the three step methods are linear in the load.
#[test]
fn time_stepping_is_linear_in_the_load() {
    law(
        20,
        [
            (2.0, 20.0),
            (0.0, 0.3),
            (-3.0, 3.0),
            (-3.0, 3.0),
            (0.5, 10.0),
        ],
        |[w, z, p0, p1, scale]| {
            let s = Sdof::new(w, z).unwrap();
            let dt = 0.01 / w;
            let load = [p0, p1, p0 - p1, 0.0];
            let scaled = load.map(|x| x * scale);
            type Step = fn(&Sdof<f64>, f64, &[f64], &mut [[f64; 3]]) -> Result<(), Error<f64>>;
            let steps: [Step; 3] = [
                |s, dt, p, out| newmark(s, 0.5, 0.25, dt, p, [0.0, 0.0], out),
                |s, dt, p, out| piecewise_exact(s, dt, p, [0.0, 0.0], out),
                |s, dt, p, out| central_difference(s, dt, p, [0.0, 0.0], out),
            ];
            for step in steps {
                let mut one = [[0.0; 3]; 4];
                let mut many = [[0.0; 3]; 4];
                step(&s, dt, &load, &mut one).unwrap();
                step(&s, dt, &scaled, &mut many).unwrap();
                let big = one.iter().flatten().fold(0.0_f64, |a, x| a.max(x.abs()));
                for (a, b) in one.iter().flatten().zip(many.iter().flatten()) {
                    assert!(
                        (scale * a - b).abs() <= 1e-10 * scale * (big + 1e-300),
                        "scale law"
                    );
                }
            }
        },
    );
}

/// Spectrum: the pseudo velocity is omega times the displacement, and the displacement is linear in the record.
#[test]
fn response_spectrum_scale_law() {
    law(
        21,
        [(-2.0, 2.0), (-2.0, 2.0), (0.2, 2.0), (0.5, 8.0)],
        |[a0, a1, period, scale]| {
            let ag = [a0, a1, 0.5 * a0, 0.0, -a1];
            let mut one = [[0.0; 3]; 1];
            let mut many = [[0.0; 3]; 1];
            response_spectrum(&ag, 0.01, 0.05, &[period], &mut one).unwrap();
            response_spectrum(&ag.map(|x| x * scale), 0.01, 0.05, &[period], &mut many).unwrap();
            let omega = core::f64::consts::TAU / period;
            let [sd, sv, _] = one[0];
            assert!(
                (sv - omega * sd).abs() <= 1e-12 * (sv.abs() + 1e-300),
                "Sv and Sd"
            );
            assert!(
                (scale * sd - many[0][0]).abs() <= 1e-10 * (many[0][0].abs() + 1e-300),
                "scale law"
            );
        },
    );
}
