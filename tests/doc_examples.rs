//! Executable README examples and checks of its public function index.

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

fn period<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    Ok(vec![Sdof::from_period(c.arg(0), c.arg(1))?.omega])
}

#[test]
fn readme_system_constructor_fixture_replay() {
    common::replay::<f64, _>("sdof", "period", period);
    common::replay::<f32, _>("sdof", "period", period);
}
