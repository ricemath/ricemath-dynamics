//! Allocation-free conversion and evaluation for generated C number forms.

use ricemath_dynamics::ExactNumber;

use super::{Error, Fail, Float};

/// A ratio of signed 64-bit integers. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

fn invalid<T>(name: &'static str) -> Fail<T> {
    Fail::Core(Error::InvalidInput {
        name,
        reason: "must be a ratio with nonzero denominator or an integer exactly held by f64",
    })
}

fn ratio_value(value: RmRatio) -> Option<f64> {
    let fraction = (value.num, value.den).to_fraction()?;
    if fraction.denom() == 1 {
        let size = fraction.numer().unsigned_abs();
        let bits = 128 - size.leading_zeros();
        if bits > 53 + size.trailing_zeros() {
            return None;
        }
    }
    fraction.to_float::<f64>()
}

/// Converts a C ratio, refusing integer precision loss after reduction.
impl RmRatio {
    pub(super) fn real(self) -> Option<f64> {
        ratio_value(self)
    }
}

/// Evaluates all lanes before writing any output. Conversion errors preserve the outputs.
pub(super) fn evaluate<I: Copy, T: Float, const N: usize>(
    inputs: [(&[I], &'static str); N],
    out: &mut [T],
    convert: impl Fn(I) -> Option<T>,
    calculate: impl Fn([T; N]) -> Result<T, Error<T>>,
) -> Result<(), Fail<T>> {
    let lane = |index| {
        let mut values = [T::ZERO; N];
        for ((source, name), value) in inputs.iter().zip(&mut values) {
            *value = source
                .get(index)
                .copied()
                .and_then(&convert)
                .ok_or_else(|| invalid(name))?;
        }
        calculate(values).map_err(Fail::Core)
    };
    for index in 0..out.len() {
        lane(index)?;
    }
    for (index, value) in out.iter_mut().enumerate() {
        *value = lane(index)?;
    }
    Ok(())
}
