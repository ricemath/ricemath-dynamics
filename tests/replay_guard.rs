//! Proof that the replay helper rejects wrong results: the oracle value passes, and a value
//! moved by more than the bound, a wrong error, and a missing error each fail.

mod common;

use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use common::Case;
use ricemath_dynamics::{Error, Float, Sdof, free_response};

/// The oracle value of the row (and the stated error of an error row), in a vector long
/// enough for the index.
fn oracle<T: Float>(c: &Case) -> Result<Vec<T>, Error<T>> {
    if c.error != "-" {
        let s = Sdof::new(c.arg(0), c.arg(1))?;
        return free_response(&s, c.arg(2), c.arg(3), c.arg(4)).map(|r| r.to_vec());
    }
    let mut v = vec![T::ZERO; c.index + 1];
    v[c.index] = T::from_f64(c.o);
    Ok(v)
}

#[test]
fn oracle_values_pass() {
    let r = common::replay::<f64, _>("free_response", "-", oracle);
    assert_eq!(r.rows, 605);
    let r = common::replay::<f32, _>("free_response", "-", oracle);
    assert_eq!(r.rows, 605);
}

#[test]
fn moved_value_fails() {
    let res = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f64, _>("free_response", "-", |c: &Case| {
            let mut v = oracle::<f64>(c)?;
            if c.label == "f7" && c.index == 0 {
                v[0] = c.o + 1e-6 * (1.0 + c.o.abs());
            }
            Ok(v)
        })
    }));
    assert!(res.is_err());
}

#[test]
fn wrong_or_missing_error_fails() {
    let wrong = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f64, _>("free_response", "-", |c: &Case| {
            if c.error == "-" {
                oracle::<f64>(c)
            } else {
                Err(Error::Unstable { limit: 1.0 })
            }
        })
    }));
    assert!(wrong.is_err());
    let missing = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f32, _>("free_response", "-", |c: &Case| {
            let mut v = vec![0.0_f32; c.index + 1];
            v[c.index] = <f32 as Float>::from_f64(c.o);
            Ok(v)
        })
    }));
    assert!(missing.is_err());
}
