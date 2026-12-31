//! Tests of the system type `Sdof` (seed): the replay of every fixture row of its
//! constructors with route O.

mod common;

use common::Case;
use ricemath_dynamics::{Error, Float, Sdof};

/// One `sdof mks` row: `args` = `m,k,c`; result `[omega, zeta, period, damped_omega]`.
fn mks<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::from_mass_stiffness(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![s.omega, s.zeta, s.period(), s.damped_omega()])
}

/// One `sdof period` row: `args` = `period,zeta`; result `[omega]`.
fn period<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::from_period(c.arg(0), c.arg(1))?;
    Ok(vec![s.omega])
}

#[test]
fn sdof_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("sdof", "mks", mks);
    let b = common::replay::<f32, _>("sdof", "mks", mks);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (36, 4, 36, 4));
    let a = common::replay::<f64, _>("sdof", "period", period);
    let b = common::replay::<f32, _>("sdof", "period", period);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (6, 2, 6, 2));
}

#[test]
fn round_trip_of_the_constructors() {
    let s = Sdof::from_period(0.5_f64, 0.05).unwrap();
    assert!((s.period() - 0.5).abs() < 1e-16);
    let n = Sdof::new(s.omega, s.zeta).unwrap();
    assert_eq!(n, s);
}

/// Given public Sdof methods, when the spec checker scans them, then it includes impl items.
#[test]
fn spec_checker_includes_public_methods() {
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy; m = runpy.run_path('tools/check_specs.py'); names = m['ITEM'].findall('    pub fn new_u(\\n    pub fn period_propagate(\\n'); assert names == ['new_u', 'period_propagate'], names",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Given the ten uncertainty methods, when the system spec is read, then each is listed with a signature.
#[test]
fn system_spec_lists_uncertainty_methods() {
    let text =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/spec/system.yaml")).unwrap();
    let items = text
        .lines()
        .find(|line| line.starts_with("items:"))
        .unwrap();
    let items: Vec<_> = items
        .trim_start_matches("items: [")
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .collect();
    for name in [
        "new_u",
        "new_propagate",
        "from_period_u",
        "from_period_propagate",
        "from_mass_stiffness_u",
        "from_mass_stiffness_propagate",
        "period_u",
        "period_propagate",
        "damped_omega_u",
        "damped_omega_propagate",
    ] {
        assert!(items.contains(&name), "missing {name} in items");
        assert!(
            text.contains(&format!("pub fn {name}(")),
            "missing signature of {name}"
        );
    }
}
