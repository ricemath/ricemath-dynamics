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
    let [r_peak, rd_peak] = resonance_peak(zeta)?;
    println!("peak Rd = {rd_peak} at r = {r_peak}");
    assert!((rd - 10.0).abs() < 1e-12);
    assert!(r_peak < 1.0 && rd_peak > rd);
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

fn period<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![Sdof::from_period(c.arg(0), c.arg(1))?.omega])
}

#[test]
fn readme_system_constructor_fixture_replay() {
    common::replay::<f64, _>("sdof", "period", period);
    common::replay::<f32, _>("sdof", "period", period);
}
