//! Generalized eigenproblem replay and independent modal identities.
mod common;

use common::Case;
use ricemath_dynamics::modes::{modes, modes_work_len};
use ricemath_dynamics::{Error, Float};

fn run<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let n = c.count(0);
    let a = c.args::<T>(1);
    let k = a.get(..n * n).unwrap_or(&[]);
    let m = a.get(n * n..2 * n * n).unwrap_or(&[]);
    let mut values = vec![T::ZERO; n];
    let mut phi = vec![T::ZERO; n * n];
    let mut work = vec![T::ZERO; modes_work_len(n) - usize::from(c.short())];
    modes(k, m, n, &mut values, &mut phi, &mut work)?;
    if c.label == "shear3" && T::MANTISSA_DIGITS == 53 {
        for j in 0..n {
            for l in 0..n {
                let product = |matrix: &[T]| -> f64 {
                    let mut sum = 0.0;
                    for r in 0..n {
                        for s in 0..n {
                            sum += phi[j * n + r].to_f64()
                                * matrix[r * n + s].to_f64()
                                * phi[l * n + s].to_f64();
                        }
                    }
                    sum
                };
                let diagonal = if j == l { 1.0 } else { 0.0 };
                assert!((product(m) - diagonal).abs() < 1e-10);
                assert!(
                    (product(k) - diagonal * values[j].to_f64()).abs()
                        < 1e-10 * values[j].to_f64().abs()
                );
            }
        }
    }
    values.extend(phi);
    Ok(values)
}

#[test]
fn replay_modes_and_shear_building_identities() {
    let a = common::replay::<f64, _>("modes", "-", run);
    let b = common::replay::<f32, _>("modes", "-", run);
    assert_eq!((a.rows, a.error_rows), (66, 3));
    assert_eq!((b.rows, b.error_rows), (66, 3));
}

#[test]
fn diagonal_sorted_and_equal_modes_keep_order() {
    let k = [12.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 6.0];
    let m = [2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0];
    let mut values = [0.0_f64; 3];
    let mut phi = [0.0; 9];
    let mut work = [0.0; 27];
    modes(&k, &m, 3, &mut values, &mut phi, &mut work).unwrap();
    for (got, want) in values.iter().zip([2.0, 2.0, 6.0]) {
        assert!((got - want).abs() < 1e-14);
    }
    assert!(phi[1] > 0.0 && phi[5] > 0.0 && phi[6] > 0.0);
    assert_eq!(modes_work_len(3), 27);
}

#[test]
fn input_errors_and_indefinite_mass() {
    let mut values = [0.0_f64; 2];
    let mut phi = [0.0; 4];
    let mut work = [0.0; 12];
    let identity = [1.0, 0.0, 0.0, 1.0];
    assert!(matches!(
        modes(&[], &[], 0, &mut [], &mut [], &mut []),
        Err(Error::<f64>::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        modes(
            &identity,
            &[1.0, 2.0, 2.0, 1.0],
            2,
            &mut values,
            &mut phi,
            &mut work
        ),
        Err(Error::NotPositiveDefinite { column: 1 })
    ));
    assert!(matches!(
        modes(
            &identity,
            &identity,
            2,
            &mut values,
            &mut phi,
            &mut work[..11]
        ),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn validation_order_and_scalar_output_tails() {
    let mut values = [0.0_f64, 17.0];
    let mut phi = [0.0, 19.0];
    let mut work = [0.0; 4];
    for (k, m, out, shapes, scratch, name) in [
        (&[][..], &[][..], 0, 0, 0, "k"),
        (&[f64::NAN][..], &[][..], 0, 0, 0, "k"),
        (&[1.0][..], &[][..], 0, 0, 0, "m"),
        (&[1.0][..], &[f64::INFINITY][..], 0, 0, 0, "m"),
        (&[1.0][..], &[1.0][..], 0, 0, 0, "omega2"),
        (&[1.0][..], &[1.0][..], 1, 0, 0, "phi"),
        (&[1.0][..], &[1.0][..], 1, 1, 2, "work"),
    ] {
        assert!(matches!(modes(k, m, 1, &mut values[..out],
            &mut phi[..shapes], &mut work[..scratch]),
            Err(Error::InvalidInput { name: got, .. }) if got == name));
    }
    modes(&[8.0], &[2.0], 1, &mut values, &mut phi, &mut work).unwrap();
    assert!((values[0] - 4.0).abs() < 1e-14);
    assert!((2.0 * phi[0] * phi[0] - 1.0).abs() < 1e-14);
    assert!(phi[0] > 0.0);
    assert!((values[1] - 17.0).abs() < f64::EPSILON);
    assert!((phi[1] - 19.0).abs() < f64::EPSILON);
}
