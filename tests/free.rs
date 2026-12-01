//! Tests of the free vibration (seed): the replay of every fixture row with the routes O and X,
//! and route P properties.

mod common;

use common::Case;
use ricemath_dynamics::{Error, Float, Sdof, free_response};

/// One `free_response` row: `args` = `omega,zeta,u0,v0,t`; result `[u, v, a]`.
fn free<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(free_response(&s, c.arg(2), c.arg(3), c.arg(4))?.to_vec())
}

#[test]
fn free_response_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("free_response", "-", free);
    let b = common::replay::<f32, _>("free_response", "-", free);
    assert_eq!((a.rows, a.error_rows, a.x_rows), (605, 5, 600));
    assert_eq!((b.rows, b.error_rows, b.x_rows), (605, 5, 600));
}

#[test]
fn undamped_energy_is_constant() {
    let s = Sdof::new(3.0_f64, 0.0).unwrap();
    let e0 = 0.5 * 2.0_f64.powi(2) + 0.5 * 9.0 * 0.4_f64.powi(2);
    for t in [0.1, 1.0, 7.5, 40.0] {
        let [u, v, a] = free_response(&s, 0.4, 2.0, t).unwrap();
        let e = 0.5 * v * v + 0.5 * 9.0 * u * u;
        assert!((e - e0).abs() < 1e-13 * e0, "{t}");
        assert!((a + 9.0 * u).abs() < 1e-13);
    }
}

#[test]
fn critical_damping_is_continuous() {
    // zeta just below, at and just above 1 give nearly the same response.
    let at = |z: f64| {
        let s = Sdof::new(2.0, z).unwrap();
        free_response(&s, 1.0, -0.5, 1.3).unwrap()
    };
    let (lo, mid, hi) = (at(1.0 - 1e-9), at(1.0), at(1.0 + 1e-9));
    for j in 0..3 {
        assert!((lo[j] - mid[j]).abs() < 1e-8 && (hi[j] - mid[j]).abs() < 1e-8);
    }
}
