//! Regression tests for modal arithmetic and free-response boundary mutations.
mod common;

use common::Case;
use ricemath_dynamics::{Error, Float, Sdof, free_response, modes, participation};

fn replay_participation<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    let n = c.count(0);
    let args = c.args(1);
    let (mass, rest) = args.split_at(n * n);
    let (phi, influence) = rest.split_at(n);
    Ok(participation(mass, n, phi, influence)?.to_vec())
}

#[test]
fn participation_fixtures_and_nonunit_influence() {
    common::replay::<f64, _>("participation", "-", replay_participation);
    common::replay::<f32, _>("participation", "-", replay_participation);
    // A single mass 3 moving with influence 2 has effective mass 3 * 2^2.
    assert_eq!(
        participation(&[3.0_f64], 1, &[4.0], &[2.0]).unwrap(),
        [0.5, 12.0]
    );
    assert_eq!(
        participation(&[3.0_f32], 1, &[4.0], &[2.0]).unwrap(),
        [0.5, 12.0]
    );
}

#[test]
fn overflow_is_an_error_even_when_displacement_and_velocity_are_finite() {
    let sys = Sdof::new(1e154_f64, 1.0).unwrap();
    // At t=0, u=0 and v=1e154 are finite but the damping acceleration overflows.
    assert!(matches!(
        free_response(&sys, 0.0, 1e154, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    // The stiffness term overflows while displacement remains finite.
    let sys = Sdof::new(1e154_f64, 0.0).unwrap();
    assert!(matches!(
        free_response(&sys, 4.0, 0.0, 0.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
}

fn dense_mass_identities<T: Float>() {
    // M = L L^T, with integer L rows (1,0,0), (1,2,0), (2,1,1).
    let mass = [1.0, 1.0, 2.0, 1.0, 5.0, 4.0, 2.0, 4.0, 6.0].map(T::from_f64);
    for stiffness in [
        mass,
        [2.0, 4.0, 5.0, 4.0, 18.0, 17.0, 5.0, 17.0, 25.0].map(T::from_f64),
    ] {
        let (mut values, mut phi, mut work) = ([T::ZERO; 3], [T::ZERO; 9], [T::ZERO; 27]);
        modes(&stiffness, &mass, 3, &mut values, &mut phi, &mut work).unwrap();
        let tolerance = 512.0 * T::EPSILON.to_f64();
        for (j, shape) in phi.chunks_exact(3).enumerate() {
            for (row_m, row_k) in mass.chunks_exact(3).zip(stiffness.chunks_exact(3)) {
                let dot = |row: &[T]| {
                    row.iter()
                        .zip(shape)
                        .map(|(x, y)| x.to_f64() * y.to_f64())
                        .sum::<f64>()
                };
                let (mp, kp) = (dot(row_m), dot(row_k));
                assert!((kp - values[j].to_f64() * mp).abs() < tolerance * (1.0 + kp.abs()));
            }
            for (q, other) in phi.chunks_exact(3).enumerate() {
                let product: f64 = mass
                    .chunks_exact(3)
                    .zip(shape)
                    .map(|(row, x)| {
                        x.to_f64()
                            * row
                                .iter()
                                .zip(other)
                                .map(|(m, y)| m.to_f64() * y.to_f64())
                                .sum::<f64>()
                    })
                    .sum();
                let want = f64::from(j == q);
                assert!((product - want).abs() < tolerance);
            }
        }
    }
}

#[test]
fn dense_mass_preserves_eigen_equations_and_mass_orthogonality() {
    dense_mass_identities::<f64>();
    dense_mass_identities::<f32>();
}

#[test]
fn repeated_eigenvalues_preserve_coordinate_order() {
    let (mut values, mut phi, mut work) = ([0.0_f64; 3], [0.0; 9], [0.0; 27]);
    let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    modes(&identity, &identity, 3, &mut values, &mut phi, &mut work).unwrap();
    assert_eq!(values, [1.0; 3]);
    assert_eq!(phi, identity);
}

#[test]
fn equality_at_positive_and_negative_yield_keeps_the_elastic_state() {
    use ricemath_dynamics::newmark::newmark_bilinear;
    let sys = Sdof::new(1.0_f64, 0.0).unwrap();
    for sign in [-1.0, 1.0] {
        let mut out = [[0.0; 4]; 3];
        // With dt=2 the first displacement is load/2: exactly at yield.
        // The exact state is u=fs=7/2, v=7/2, a=7/2, with the load's sign.
        newmark_bilinear(&sys, 3.5, 0.3, 2.0, &[0.0, sign * 7.0, 0.0], &mut out).unwrap();
        assert_eq!(out[1].map(f64::to_bits), [sign * 3.5; 4].map(f64::to_bits));
    }
}

#[test]
fn overdamped_fast_eigenmotion_at_the_series_boundary() {
    // Characteristic roots are exactly -1/2 and -2. Initial velocity -2
    // selects the pure fast motion u(t)=exp(-2t), independently of transition.
    let sys = Sdof::new(1.0_f64, 1.25).unwrap();
    let [u, _, _] = free_response(&sys, 1.0, -2.0, 1.0 / 3.0).unwrap();
    assert_eq!(u.to_bits(), libm::exp(-2.0 / 3.0).to_bits());
}

#[test]
fn scalar_stiffness_near_the_type_limit_stays_finite() {
    // A unit mass has eigenvalue K itself. A one-by-one matrix needs no
    // off-diagonal symmetrization, which would overflow if applied to K.
    let (mut values, mut phi, mut work) = ([0.0_f64], [0.0], [0.0; 3]);
    modes(&[f64::MAX], &[1.0], 1, &mut values, &mut phi, &mut work).unwrap();
    assert_eq!(values[0].to_bits(), f64::MAX.to_bits());
    assert_eq!(phi[0].to_bits(), 1.0_f64.to_bits());
}
