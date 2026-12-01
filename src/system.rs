//! The linear single-degree-of-freedom (SDOF) system.
//!
//! Design point D2 (`PLAN.md`). The equation of motion per unit mass is
//! `u'' + 2 zeta omega u' + omega^2 u = p(t)`, with `p` the force per unit mass (or `-ag` for
//! a ground acceleration `ag`). Every function of the crate takes the system as [`Sdof`].

use crate::error::{Error, check_nonnegative, check_positive};
use crate::float::Float;

/// A linear SDOF system: the natural circular frequency and the damping ratio.
///
/// Make it with [`Sdof::new`], [`Sdof::from_period`] or [`Sdof::from_mass_stiffness`]; they
/// check the inputs, so every `Sdof` has `omega` finite and greater than 0 and `zeta` finite
/// and not negative.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Sdof<T> {
    /// The natural circular frequency `omega` (radians per unit time), finite and > 0.
    pub omega: T,
    /// The damping ratio `zeta` (1 is critical damping), finite and >= 0.
    pub zeta: T,
}

impl<T: Float> Sdof<T> {
    /// The system with natural circular frequency `omega` and damping ratio `zeta`.
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"omega"` when `omega` is not finite and > 0; `"zeta"` when `zeta` is
    /// not finite and >= 0.
    pub fn new(omega: T, zeta: T) -> Result<Self, Error<T>> {
        check_positive("omega", omega)?;
        check_nonnegative("zeta", zeta)?;
        Ok(Self { omega, zeta })
    }

    /// The system with natural period `period` (`omega = 2 pi / period`) and damping ratio
    /// `zeta`.
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"period"` when `period` is not finite and > 0; `"zeta"` as in
    /// [`Sdof::new`]; `"omega"` when `2 pi / period` overflows.
    pub fn from_period(period: T, zeta: T) -> Result<Self, Error<T>> {
        check_positive("period", period)?;
        check_nonnegative("zeta", zeta)?;
        Self::new(T::TAU / period, zeta)
    }

    /// The system of mass `m`, stiffness `k` and viscous damping coefficient `c`:
    /// `omega = sqrt(k / m)`, `zeta = c / (2 (sqrt(k) sqrt(m)))`.
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"m"` or `"k"` when the value is not finite and > 0; `"c"` when `c` is
    /// not finite and >= 0; `"omega"` or `"zeta"` when a result is not finite.
    pub fn from_mass_stiffness(m: T, k: T, c: T) -> Result<Self, Error<T>> {
        check_positive("m", m)?;
        check_positive("k", k)?;
        check_nonnegative("c", c)?;
        let omega = (k / m).sqrt();
        let zeta = c / (T::TWO * (k.sqrt() * m.sqrt()));
        Self::new(omega, zeta)
    }

    /// The natural period `2 pi / omega`.
    #[must_use]
    pub fn period(&self) -> T {
        T::TAU / self.omega
    }

    /// The damped circular frequency `omega sqrt((1 - zeta) (1 + zeta))` for `zeta < 1`, and 0
    /// for `zeta >= 1` (no oscillation).
    #[must_use]
    pub fn damped_omega(&self) -> T {
        if self.zeta < T::ONE {
            self.omega * ((T::ONE - self.zeta) * (T::ONE + self.zeta)).sqrt()
        } else {
            T::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Sdof;
    use crate::error::Error;

    #[test]
    fn constructors_and_checks() {
        let s = Sdof::new(2.0_f64, 0.1).unwrap();
        assert_eq!(s.omega.to_bits(), 2.0_f64.to_bits());
        assert!(matches!(
            Sdof::new(0.0_f64, 0.1),
            Err(Error::InvalidInput { name: "omega", .. })
        ));
        assert!(matches!(
            Sdof::new(1.0_f32, -0.1),
            Err(Error::InvalidInput { name: "zeta", .. })
        ));
        let p = Sdof::from_period(1.0_f64, 0.0).unwrap();
        assert_eq!(p.omega.to_bits(), core::f64::consts::TAU.to_bits());
        assert_eq!(p.period().to_bits(), 1.0_f64.to_bits());
        assert!(matches!(
            Sdof::from_period(f64::NAN, 0.0),
            Err(Error::InvalidInput { name: "period", .. })
        ));
        let m = Sdof::from_mass_stiffness(1.0_f64, 4.0, 2.0).unwrap();
        assert_eq!(m.omega.to_bits(), 2.0_f64.to_bits());
        assert_eq!(m.zeta.to_bits(), 0.5_f64.to_bits());
        assert!(matches!(
            Sdof::from_mass_stiffness(1.0_f64, 1.0, -1.0),
            Err(Error::InvalidInput { name: "c", .. })
        ));
        assert!(matches!(
            Sdof::from_period(1e-40_f32, 0.0),
            Err(Error::InvalidInput { .. })
        ));
    }

    #[test]
    fn damped_omega() {
        let s = Sdof::new(2.0_f64, 0.6).unwrap();
        assert!((s.damped_omega() - 1.6).abs() < 1e-15);
        assert_eq!(Sdof::new(2.0_f64, 1.0).unwrap().damped_omega().to_bits(), 0);
        assert_eq!(Sdof::new(2.0_f32, 3.0).unwrap().damped_omega().to_bits(), 0);
    }
}
