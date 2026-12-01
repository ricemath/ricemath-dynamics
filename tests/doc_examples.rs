//! Executable README and guide page examples, and checks of the public function index.

mod common;

use common::Case;
use ricemath_dynamics::{Error, Float, Sdof};

#[test]
fn readme_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, response_spectrum};
    let ag = [0.0_f64, 0.2, -0.1, 0.0]; // Ground acceleration in m/s².
    let periods = [0.2, 1.0, 2.0]; // Natural periods in seconds.
    let mut spectrum = [[0.0; 3]; 3];
    // Sample interval: 0.01 s. Damping ratio: 0.05.
    response_spectrum(&ag, 0.01, 0.05, &periods, &mut spectrum)?;
    assert!(spectrum.iter().flatten().all(|x| x.is_finite()));
    assert!(spectrum.iter().flatten().all(|x| *x >= 0.0));
    // Each row holds [SD (m), PSV (m/s), PSA (m/s²)].
    Ok::<(), Error<f64>>(())
}

// Given root re-exports, when the README is read, then each function has an index row.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    for export in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((_, names)) = export.split_once("::{") else {
            if let Some((_, name)) = export.rsplit_once("::") {
                let name = name.trim_end_matches(';');
                if name.chars().next().is_some_and(char::is_lowercase) {
                    assert!(readme.contains(&format!("| `{name}` |")), "{name}");
                }
            }
            continue;
        };
        for name in names.trim_end_matches("};").split(", ") {
            assert!(readme.contains(&format!("| `{name}` |")), "{name}");
        }
    }
    let mut sections = readme.split("## ");
    for heading in [
        "What you can compute",
        "Install and compute an elastic response spectrum",
        "Function index",
        "Errors and input rules",
        "Accuracy and validation",
        "Citations and licence",
    ] {
        assert!(sections.any(|section| section.starts_with(heading)));
    }
    assert_eq!(readme.matches("```rust\n").count(), 1);
}

#[test]
fn free_vibration_of_damped_sdof_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, Sdof, free_response};
    let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?; // kg, N/m, N·s/m
    let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?; // m, m/s, s
    println!("u = {u} m, v = {v} m/s, a = {a} m/s^2");
    assert!(u.abs() < 0.01);
    Ok::<(), Error<f64>>(())
}

#[test]
fn harmonic_response_and_resonance_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, harmonic_response, resonance_peak};
    let zeta = 0.05_f64; // dimensionless
    let [rd, phase, rv, ra, tr] = harmonic_response(zeta, 1.0)?; // r = 1
    println!("Rd = {rd}, phase = {phase} rad, Rv = {rv}, Ra = {ra}, TR = {tr}");
    let [ratio, peak] = resonance_peak(zeta)?;
    println!("peak Rd = {peak} at r = {ratio}");
    assert!((rd - 10.0).abs() < 1e-12);
    assert!(ratio < 1.0 && peak > rd);
    Ok::<(), Error<f64>>(())
}

#[test]
fn step_pulse_and_ramp_response_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{
        Error, Sdof, ramp_step_response, rectangular_pulse_response, step_response,
    };
    let sys = Sdof::from_period(0.5_f64, 0.0)?; // period in s, zeta
    let u_static = 1000.0 / 20000.0; // p0 (N) / k (N/m) = m
    let [u, v] = step_response(&sys, 0.25)?; // t in s
    println!("step: u = {} m, v = {} m/s", u * u_static, v * u_static);
    let [up, _] = rectangular_pulse_response(&sys, 0.25, 0.25)?; // td, t in s
    let [ur, _] = ramp_step_response(&sys, 0.5, 0.25)?; // rise time, t in s
    println!("pulse: {} m, ramp: {} m", up * u_static, ur * u_static);
    assert!((u - 2.0).abs() < 1e-12 && (up - u).abs() < 1e-12);
    assert!(ur < u);
    Ok::<(), Error<f64>>(())
}

#[test]
fn time_history_from_sampled_loads_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, Sdof, central_difference, newmark, piecewise_exact};
    let sys = Sdof::from_period(1.0_f64, 0.05)?; // period in s, zeta
    let ag = [0.0, 0.5, 1.0, 0.5, 0.0, 0.0]; // m/s²
    let p = ag.map(|a| -a);
    let dt = 0.02; // s
    let start = [0.0, 0.0]; // [u0 (m), v0 (m/s)]
    let mut nm = [[0.0; 3]; 6];
    let mut cd = [[0.0; 3]; 6];
    let mut pe = [[0.0; 3]; 6];
    newmark(&sys, 0.5, 0.25, dt, &p, start, &mut nm)?; // average acceleration
    central_difference(&sys, dt, &p, start, &mut cd)?;
    piecewise_exact(&sys, dt, &p, start, &mut pe)?;
    for ((a, b), c) in nm.iter().zip(&cd).zip(&pe) {
        println!("newmark {} m, central {} m, exact {} m", a[0], b[0], c[0]);
        assert!((a[0] - c[0]).abs() < 1e-3 && (b[0] - c[0]).abs() < 1e-3);
    }
    Ok::<(), Error<f64>>(())
}

#[test]
fn elastic_earthquake_response_spectrum_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, response_spectrum};
    let ag = [0.0_f64, 0.2, -0.1, 0.0]; // m/s²
    let periods = [0.2, 1.0, 2.0]; // s
    let mut out = [[0.0; 3]; 3];
    response_spectrum(&ag, 0.01, 0.05, &periods, &mut out)?; // dt in s, zeta
    for (t, [sd, psv, psa]) in periods.iter().zip(out) {
        println!("T = {t} s: SD = {sd} m, PSV = {psv} m/s, PSA = {psa} m/s^2");
        assert!(sd >= 0.0 && psv >= 0.0 && psa >= 0.0);
    }
    Ok::<(), Error<f64>>(())
}

#[test]
fn damping_estimates_and_rayleigh_coefficients_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, zeta_from_decay, zeta_from_half_power};
    // Two peaks of the same sign, one period apart: the amplitude halves.
    let from_decay = zeta_from_decay(1.0_f64, 0.5, 1)?; // peaks in one unit, cycles
    // Half-power frequencies (peak amplitude / sqrt(2)), both in Hz.
    let from_width = zeta_from_half_power(0.9_f64, 1.1)?;
    println!("decay: zeta = {from_decay}, half power: zeta = {from_width}");
    assert!((from_decay - 0.1097).abs() < 1e-4);
    assert!((from_width - 0.0976).abs() < 1e-4);
    Ok::<(), Error<f64>>(())
}

#[test]
fn damping_estimates_and_rayleigh_coefficients_block_2() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, rayleigh_coefficients, rayleigh_ratio};
    let w1 = 2.0 * core::f64::consts::PI; // rad/s (1 Hz)
    let w2 = 5.0 * w1; // rad/s (5 Hz)
    let [a0, a1] = rayleigh_coefficients(w1, w2, 0.05, 0.05)?;
    println!("a0 = {a0} 1/s, a1 = {a1} s");
    let mid = rayleigh_ratio(a0, a1, 3.0 * w1)?;
    println!("zeta at 3 Hz = {mid}");
    assert!((rayleigh_ratio(a0, a1, w2)? - 0.05).abs() < 1e-12);
    assert!(mid < 0.05);
    Ok::<(), Error<f64>>(())
}

#[test]
fn natural_modes_and_modal_combination_block_1() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, modes, modes_work_len, participation};
    let k = [200.0_f64, -100.0, -100.0, 100.0]; // N/m
    let m = [1.0, 0.0, 0.0, 1.0]; // kg
    let mut omega2 = [0.0; 2]; // (rad/s)², rising
    let mut phi = [0.0; 4]; // phi[j * n + i]: component i of mode j
    let mut work = [0.0; modes_work_len(2)];
    modes(&k, &m, 2, &mut omega2, &mut phi, &mut work)?;
    let mut total = 0.0;
    for (w2, shape) in omega2.iter().zip(phi.chunks_exact(2)) {
        let [gamma, mass] = participation(&m, 2, shape, &[1.0, 1.0])?;
        println!(
            "omega = {} rad/s, gamma = {gamma}, mass = {mass} kg",
            w2.sqrt()
        );
        total += mass;
    }
    assert!((omega2[0] - 50.0 * (3.0 - 5.0_f64.sqrt())).abs() < 1e-9);
    assert!((total - 2.0).abs() < 1e-12);
    Ok::<(), Error<f64>>(())
}

#[test]
fn natural_modes_and_modal_combination_block_2() -> Result<(), Error<f64>> {
    use ricemath_dynamics::{Error, cqc, cqc_correlation, srss};
    let peaks = [3.0_f64, 4.0]; // one response quantity in one unit
    let omega = [10.0, 10.5]; // rad/s, close frequencies
    let by_srss = srss(&peaks)?;
    let by_cqc = cqc(&peaks, &omega, 0.05)?; // zeta
    let rho = cqc_correlation(omega[1] / omega[0], 0.05)?;
    println!("SRSS = {by_srss}, CQC = {by_cqc}, rho = {rho}");
    assert!((by_srss - 5.0).abs() < 1e-12);
    assert!(by_cqc > by_srss && rho > 0.0 && rho < 1.0);
    Ok::<(), Error<f64>>(())
}

fn period<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![Sdof::from_period(c.arg(0), c.arg(1))?.omega])
}

#[test]
fn readme_system_constructor_fixture_replay() {
    common::replay::<f64, _>("sdof", "period", period);
    common::replay::<f32, _>("sdof", "period", period);
}
