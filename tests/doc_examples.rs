//! Executable README and guide page examples, and checks of the public function index.
//!
//! Each README example is a `rust` block followed by a `text` block. A test here holds a copy of the
//! block. The test checks that the copy equals the README block, runs the copy and compares what it
//! prints with the `text` block after it.

mod common;

use common::Case;
use core::cell::RefCell;
use ricemath_dynamics::{Error, Float, Sdof};

const README: &str = include_str!("../README.md");

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Collects what an example prints, so that the test can compare it with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(&format!($($arg)*));
            printed.push('\n');
        })
    };
}

/// Gives each `rust` block of the README with the `text` block that follows it.
fn readme_examples() -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = README;
    while let Some((_, after)) = rest.split_once("```rust\n") {
        let (code, tail) = after.split_once("```").expect("end of rust block");
        let tail = tail.trim_start();
        let tail = tail
            .strip_prefix("```text\n")
            .expect("a text block follows a rust block");
        let (output, next) = tail.split_once("```").expect("end of text block");
        found.push((code.to_string(), output.to_string()));
        rest = next;
    }
    found
}

fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Checks example `index`: the copy equals the README block, and its output equals the text block.
fn check_example(index: usize, copy: &str, run: impl FnOnce()) {
    PRINTED.with(|printed| printed.borrow_mut().clear());
    run();
    let examples = readme_examples();
    let (code, output) = examples.get(index).expect("README example");
    assert_eq!(
        squeeze(code),
        squeeze(copy),
        "example {index}: copy differs from README"
    );
    let printed = PRINTED.with(|printed| printed.borrow().clone());
    assert_eq!(
        &printed, output,
        "example {index}: printed output differs from README"
    );
}

/// A test for a README example that is the body of a function returning `Result`.
macro_rules! body_example {
    ($index:expr, $name:ident, $($code:tt)*) => {
        #[test]
        fn $name() {
            check_example($index, stringify!($($code)*), || {
                let run = || -> Result<(), Error<f64>> { $($code)* };
                assert!(run().is_ok());
            });
        }
    };
}

/// A test for a README example that is a whole program with `fn main`.
macro_rules! program_example {
    ($index:expr, $name:ident, $($code:tt)*) => {
        #[test]
        fn $name() {
            check_example($index, stringify!($($code)*), || {
                $($code)*
                assert!(main().is_ok());
            });
        }
    };
}

/// A test for a README example that is a whole program with `fn main` that returns nothing.
macro_rules! plain_program_example {
    ($index:expr, $name:ident, $($code:tt)*) => {
        #[test]
        fn $name() {
            check_example($index, stringify!($($code)*), || {
                $($code)*
                main();
            });
        }
    };
}

#[rustfmt::skip]
program_example!(0, readme_quick1,
use ricemath_dynamics::{Error, Sdof, free_response};

fn main() -> Result<(), Error<f64>> {
    let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
    let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?;
    println!("u = {:.5} m, v = {:.5} m/s, a = {:.5} m/s2", u, v, a);
    Ok(())
}
);

#[rustfmt::skip]
plain_program_example!(1, readme_quick2,
use ricemath_dynamics::Sdof;

fn main() {
    match Sdof::new(-1.0_f64, 0.05) {
        Ok(sys) => println!("omega = {}", sys.omega),
        Err(error) => println!("Error: {}", error),
    }
}
);

#[rustfmt::skip]
body_example!(2, readme_sdof_new,
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::new(10.0_f64, 0.05)?;
println!("omega = {}, zeta = {}", sys.omega, sys.zeta);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(3, readme_sdof_from_period,
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::from_period(0.5_f64, 0.05)?;
println!("omega = {:.4}", sys.omega);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(4, readme_sdof_from_mass_stiffness,
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
println!("omega = {:.4}, zeta = {:.4}", sys.omega, sys.zeta);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(5, readme_sdof_period,
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::new(10.0_f64, 0.05)?;
println!("period = {:.4}", sys.period());
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(6, readme_sdof_damped_omega,
use ricemath_dynamics::{Error, Sdof};
let sys = Sdof::new(10.0_f64, 0.05)?;
println!("damped omega = {:.4}", sys.damped_omega());
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(7, readme_free_response,
use ricemath_dynamics::{Error, Sdof, free_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?;
println!("{:.6} {:.6} {:.6}", u, v, a);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(11, readme_harmonic_response,
use ricemath_dynamics::{Error, harmonic_response};
let [rd, phase, rv, ra, tr] = harmonic_response(0.05_f64, 0.9)?;
println!("{:.4} {:.4} {:.4} {:.4} {:.4}", rd, phase, rv, ra, tr);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(12, readme_resonance_peak,
use ricemath_dynamics::{Error, resonance_peak};
let [ratio, factor] = resonance_peak(0.05_f64)?;
println!("{:.4} {:.4}", ratio, factor);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(8, readme_step_response,
use ricemath_dynamics::{Error, Sdof, step_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v] = step_response(&sys, 0.5)?;
println!("{:.4} {:.4}", u, v);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(9, readme_rectangular_pulse_response,
use ricemath_dynamics::{Error, Sdof, rectangular_pulse_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v] = rectangular_pulse_response(&sys, 0.2, 0.5)?;
println!("{:.4} {:.4}", u, v);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(10, readme_ramp_step_response,
use ricemath_dynamics::{Error, Sdof, ramp_step_response};
let sys = Sdof::new(10.0_f64, 0.05)?;
let [u, v] = ramp_step_response(&sys, 0.3, 0.5)?;
println!("{:.4} {:.4}", u, v);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(15, readme_newmark,
use ricemath_dynamics::{Error, Sdof, newmark};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let mut out = [[0.0_f64; 3]; 5];
newmark(&sys, 0.5, 0.25, 0.1, &p, [0.0, 0.0], &mut out)?;
for row in &out {
    println!("{:.4?}", row);
}
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(16, readme_central_difference,
use ricemath_dynamics::{Error, Sdof, central_difference};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let mut out = [[0.0_f64; 3]; 5];
central_difference(&sys, 0.1, &p, [0.0, 0.0], &mut out)?;
for row in &out {
    println!("{:.4?}", row);
}
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(13, readme_piecewise_exact,
use ricemath_dynamics::{Error, Sdof, piecewise_exact};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let mut out = [[0.0_f64; 3]; 5];
piecewise_exact(&sys, 0.1, &p, [0.0, 0.0], &mut out)?;
for row in &out {
    println!("{:.4?}", row);
}
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(14, readme_piecewise_peak,
use ricemath_dynamics::{Error, Sdof, piecewise_peak};
let sys = Sdof::new(10.0_f64, 0.05)?;
let p = [0.0_f64, 1.0, 2.0, 1.0, 0.0];
let peak = piecewise_peak(&sys, 0.1, &p)?;
println!("{:.6}", peak);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(17, readme_response_spectrum,
use ricemath_dynamics::{Error, response_spectrum};
let ag = [0.0_f64, 0.2, -0.1, 0.0];
let periods = [0.2, 1.0, 2.0];
let mut out = [[0.0; 3]; 3];
response_spectrum(&ag, 0.01, 0.05, &periods, &mut out)?;
for row in &out {
    println!("{:.6?}", row);
}
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(18, readme_rayleigh_coefficients,
use ricemath_dynamics::{Error, rayleigh_coefficients};
let [a0, a1] = rayleigh_coefficients(5.0_f64, 20.0, 0.05, 0.05)?;
println!("{:.5} {:.5}", a0, a1);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(19, readme_rayleigh_ratio,
use ricemath_dynamics::{Error, rayleigh_ratio};
let zeta = rayleigh_ratio(0.4_f64, 0.002, 10.0)?;
println!("{:.4}", zeta);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(20, readme_zeta_from_decay,
use ricemath_dynamics::{Error, zeta_from_decay};
let zeta = zeta_from_decay(1.0_f64, 0.5, 5)?;
println!("{:.5}", zeta);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(21, readme_zeta_from_half_power,
use ricemath_dynamics::{Error, zeta_from_half_power};
let zeta = zeta_from_half_power(9.5_f64, 10.5)?;
println!("{:.5}", zeta);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(22, readme_modes_work_len,
use ricemath_dynamics::{Error, modes_work_len};
let len = modes_work_len(2);
println!("{}", len);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(23, readme_modes,
use ricemath_dynamics::{Error, modes};
let k = [1200.0_f64, -400.0, -400.0, 400.0];
let m = [2.0_f64, 0.0, 0.0, 1.0];
let mut omega2 = [0.0; 2];
let mut phi = [0.0; 4];
let mut work = [0.0; 12];
modes(&k, &m, 2, &mut omega2, &mut phi, &mut work)?;
println!("{:.4?}", omega2);
println!("{:.4?}", phi);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(24, readme_participation,
use ricemath_dynamics::{Error, participation};
let m = [2.0_f64, 0.0, 0.0, 1.0];
let phi = [0.3, 0.6];
let iota = [1.0, 1.0];
let [gamma, m_eff] = participation(&m, 2, &phi, &iota)?;
println!("{:.4} {:.4}", gamma, m_eff);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(25, readme_srss,
use ricemath_dynamics::{Error, srss};
let total = srss(&[3.0_f64, 4.0])?;
println!("{:.4}", total);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(26, readme_cqc_correlation,
use ricemath_dynamics::{Error, cqc_correlation};
let rho = cqc_correlation(0.95_f64, 0.05)?;
println!("{:.4}", rho);
Ok::<(), Error<f64>>(())
);

#[rustfmt::skip]
body_example!(27, readme_cqc,
use ricemath_dynamics::{Error, cqc};
let total = cqc(&[3.0_f64, 4.0], &[10.0, 10.5], 0.05)?;
println!("{:.4}", total);
Ok::<(), Error<f64>>(())
);

// Given the README, when its examples are counted, then each one has a tested copy above.
#[test]
fn readme_examples_are_all_tested() {
    assert_eq!(readme_examples().len(), 29);
    assert_eq!(README.matches("```rust\n").count(), 29);
}

// Given root re-exports, when the README is read, then each function has an index row and a section.
#[test]
fn readme_indexes_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let mut names = Vec::new();
    for export in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((_, list)) = export.rsplit_once("::") else {
            continue;
        };
        for name in list
            .trim_end_matches(';')
            .trim_matches(|c| c == '{' || c == '}')
            .split(", ")
        {
            if name.chars().next().is_some_and(char::is_lowercase) {
                names.push(name.to_string());
            }
        }
    }
    assert!(names.len() >= 21, "the root exports {names:?}");
    for name in &names {
        assert!(
            README.contains(&format!("\n- [`{name}`](#{name}): returns ")),
            "index item of {name}"
        );
        assert!(
            README.contains(&format!("\n### `{name}`\n")),
            "section of {name}"
        );
    }
    for method in [
        "new",
        "from_period",
        "from_mass_stiffness",
        "period",
        "damped_omega",
    ] {
        assert!(
            README.contains(&format!("\n### `Sdof::{method}`\n")),
            "section of Sdof::{method}"
        );
    }
    let mut sections = README.split("\n## ");
    for heading in [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Sources",
        "Release notes",
        "Help",
    ] {
        assert!(
            sections.any(|section| section.starts_with(heading)),
            "{heading}"
        );
    }
}

// Given the repository page, when the Rust examples run, then printed values match its text blocks.
#[test]
fn worked_examples_match_computed_results() {
    use core::fmt::Write as _;
    use ricemath_dynamics::{free_response, response_spectrum, zeta_from_decay};
    use std::path::Path;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        eprintln!("docs/pages is absent from unpacked crate; skipping worked page check");
        return;
    }
    let path = folder.join("examples.md");
    let page = std::fs::read_to_string(&path).expect("worked examples page is present");
    let expected_blocks = [
        "u = -0.00529 m, v = 0.06480 m/s, a = 1.98724 m/s2\n",
        "zeta = 0.03675 (3.7%)\n",
        "T = 0.5 s: SD = 0.004756 m, PSV = 0.059765 m/s, PSA = 0.751030 m/s2\nT = 1.0 s: SD = 0.006071 m, PSV = 0.038145 m/s, PSA = 0.239670 m/s2\n",
    ];
    let mut actual = String::new();
    let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0).unwrap();
    let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5).unwrap();
    let _ = writeln!(actual, "u = {u:.5} m, v = {v:.5} m/s, a = {a:.5} m/s2");
    let zeta = zeta_from_decay(1.0_f64, 0.5, 3).unwrap();
    let _ = writeln!(actual, "zeta = {zeta:.5} ({:.1}%)", zeta * 100.0);
    let ag = [0.0_f64, 0.5, 0.0, -0.5, 0.0];
    let periods = [0.5_f64, 1.0];
    let mut rows = [[0.0; 3]; 2];
    response_spectrum(&ag, 0.1, 0.05, &periods, &mut rows).unwrap();
    for (period, row) in periods.iter().zip(rows.iter()) {
        let _ = writeln!(
            actual,
            "T = {period:.1} s: SD = {:.6} m, PSV = {:.6} m/s, PSA = {:.6} m/s2",
            row[0], row[1], row[2]
        );
    }
    let text_blocks: Vec<&str> = page
        .split("```text\n")
        .skip(1)
        .map(|tail| {
            tail.split("\n```")
                .next()
                .expect("closed text block")
                .trim()
        })
        .collect();
    assert_eq!(text_blocks.len(), 3, "page has three printed result blocks");
    assert_eq!(text_blocks, expected_blocks.map(str::trim));
    assert_eq!(
        actual,
        expected_blocks.concat(),
        "computed output differs from page"
    );
    assert_eq!(page.matches("```rust\n").count(), 3);
    assert_eq!(page.matches("```python\n").count(), 3);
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

#[rustfmt::skip]
program_example!(28, readme_uncertainty,
use ricemath_dynamics::harmonic::resonance_peak_u;
use ricemath_dynamics::uncertain::{Measured, UncertainError};
use ricemath_dynamics::resonance_peak;

fn main() -> Result<(), UncertainError<f64>> {
    let [ratio, _] = resonance_peak(0.05_f64)?;
    let peak = resonance_peak_u(Measured::new(0.05_f64, 0.002)?)?;
    println!("plain: ratio = {:.4}", ratio);
    if let Ok(r) = peak.ratio {
        println!("uncertain: {:.4} +/- {:.4}", r.value, r.std_dev);
    }
    Ok(())
}
);

fn period<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![Sdof::from_period(c.arg(0), c.arg(1))?.omega])
}

#[test]
fn readme_system_constructor_fixture_replay() {
    common::replay::<f64, _>("sdof", "period", period);
    common::replay::<f32, _>("sdof", "period", period);
}
