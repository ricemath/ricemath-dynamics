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
///
/// ```
/// use ricemath_dynamics::Sdof;
/// let sys = Sdof::new(2.0_f64, 0.05)?;
/// assert_eq!((sys.omega, sys.zeta), (2.0, 0.05));
/// # Ok::<(), ricemath_dynamics::Error<f64>>(())
/// ```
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
    /// Use it to make the one-mass system when you know how fast it swings by itself (`omega`)
    /// and how fast the swing dies out (`zeta`).
    ///
    /// # Usage
    ///
    /// Use it when you know `omega` (radians per unit time, finite, normal, > 0) and `zeta` (ratio to
    /// critical damping, finite, >= 0). If you know the period, use [`Sdof::from_period`]; if
    /// you know mass and stiffness, use [`Sdof::from_mass_stiffness`].
    /// Common mistakes: a frequency in hertz instead of radians (multiply by `2 pi`), and a
    /// damping percentage instead of a ratio (5 % is `0.05`).
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"omega"` when `omega` is not finite, is subnormal or is not > 0; `"zeta"` when `zeta` is
    /// not finite and >= 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let sys = Sdof::new(20.0_f64, 0.05)?;
    /// assert_eq!((sys.omega, sys.zeta), (20.0, 0.05));
    /// # Ok::<(), ricemath_dynamics::Error<f64>>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Call it first: the time functions take the system that it returns, for example
    /// [`free_response`](crate::free_response), [`step_response`](crate::step_response) and
    /// [`piecewise_exact`](crate::piecewise_exact). With a period or with mass and stiffness,
    /// use [`Sdof::from_period`](crate::Sdof::from_period) or
    /// [`Sdof::from_mass_stiffness`](crate::Sdof::from_mass_stiffness). See [natural
    /// frequency](https://en.wikipedia.org/wiki/Natural_frequency) and [damping
    /// ratio](https://en.wikipedia.org/wiki/Damping_ratio).
    ///
    /// # See also
    ///
    /// - [`Sdof::from_period`]: the same system from the natural period.
    /// - [`Sdof::from_mass_stiffness`]: from mass, stiffness and damping coefficient.
    /// - [`Sdof::damped_omega`]: the damped circular frequency of the result.
    ///
    /// # Units and range
    /// Units: `omega` radians/time; `zeta` dimensionless.
    /// Range: `omega` finite, normal and > 0; `zeta` finite and >= 0.
    pub fn new(omega: T, zeta: T) -> Result<Self, Error<T>> {
        check_positive("omega", omega)?;
        if omega < T::MIN_POSITIVE {
            return Err(crate::error::invalid("omega", "must not be subnormal"));
        }
        check_nonnegative("zeta", zeta)?;
        Ok(Self { omega, zeta })
    }

    /// The system with natural period `period` (`omega = 2 pi / period`) and damping ratio
    /// `zeta`.
    /// Use it to make the system when you know the time of one full swing, the natural period.
    ///
    /// # Usage
    ///
    /// Use it when you know the undamped natural period (time units, finite, > 0) and `zeta`
    /// (finite, >= 0). If you know `omega`, use [`Sdof::new`]; if you know mass and
    /// stiffness, use [`Sdof::from_mass_stiffness`].
    /// In `f32` a very small period (for example `1e-40`) overflows `omega`; use `f64`.
    /// Common mistakes: a frequency in hertz passed as the period (pass `1 / f`), and a
    /// period in milliseconds with other values in seconds.
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"period"` when `period` is not finite and > 0; `"zeta"` as in
    /// [`Sdof::new`]; `"omega"` when `2 pi / period` overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let sys = Sdof::from_period(0.5_f64, 0.05)?;
    /// assert!((sys.omega - 4.0 * core::f64::consts::PI).abs() < 1e-14);
    /// # Ok::<(), ricemath_dynamics::Error<f64>>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It gives the same system as [`Sdof::new`](crate::Sdof::new) with `omega = 2 pi /
    /// period`, and [`Sdof::period`](crate::Sdof::period) reads the period back. Then go on to
    /// [`free_response`](crate::free_response) or [`step_response`](crate::step_response). See
    /// [angular frequency](https://en.wikipedia.org/wiki/Angular_frequency).
    ///
    /// # See also
    ///
    /// - [`Sdof::period`]: the inverse, the period of a system.
    /// - [`Sdof::new`]: from `omega` directly.
    /// - [`Sdof::from_mass_stiffness`]: from mass, stiffness and damping coefficient.
    ///
    /// # Units and range
    /// Units: `period` time; `zeta` dimensionless; the result's `omega` is radians/time.
    /// Range: `period` finite and > 0 with `2 pi / period` a normal value of the type; `zeta`
    /// finite and >= 0.
    pub fn from_period(period: T, zeta: T) -> Result<Self, Error<T>> {
        check_positive("period", period)?;
        check_nonnegative("zeta", zeta)?;
        Self::new(T::TAU / period, zeta)
    }

    /// The system of mass `m`, stiffness `k` and viscous damping coefficient `c`:
    /// `omega = sqrt(k / m)`, `zeta = c / (2 (sqrt(k) sqrt(m)))`.
    /// Use it to make the system from real parts: the mass, the spring stiffness and the damper
    /// coefficient.
    ///
    /// # Usage
    ///
    /// Use it when you have physical values; otherwise use [`Sdof::new`] or
    /// [`Sdof::from_period`]. `m` (mass) and `k` (force per length) are finite and > 0; `c`
    /// (force per velocity) is finite and >= 0, all in one unit system (kg, N/m, N s/m).
    /// Common mistakes: a weight (a force) passed as the mass, and a damping ratio passed
    /// as the coefficient `c`.
    ///
    /// # Errors
    ///
    /// `InvalidInput` `"m"` or `"k"` when the value is not finite and > 0; `"c"` when `c` is
    /// not finite and >= 0; `"omega"` when `sqrt(k / m)` is not finite and > 0 in the type;
    /// `"zeta"` when the computed damping ratio is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// // m = 2 kg, k = 800 N/m, c = 4 N s/m.
    /// let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?;
    /// assert!((sys.omega - 20.0).abs() < 1e-12 && (sys.zeta - 0.05).abs() < 1e-15);
    /// # Ok::<(), ricemath_dynamics::Error<f64>>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Use [`Sdof::new`](crate::Sdof::new) when you have `omega` and `zeta`, or
    /// [`Sdof::from_period`](crate::Sdof::from_period) when you have the period. Then go on to
    /// the time functions, for example [`step_response`](crate::step_response). See the
    /// [mass-spring-damper model](https://en.wikipedia.org/wiki/Mass-spring-damper_model).
    ///
    /// # See also
    ///
    /// - [`Sdof::new`]: from `omega` and `zeta` directly.
    /// - [`Sdof::from_period`]: from the natural period.
    ///
    /// # Units and range
    /// Units: `m` mass, `k` force/length, `c` force·time/length, in one consistent system.
    /// Range: `m`, `k` finite and > 0; `c` finite and >= 0; `sqrt(k/m)` a normal value.
    pub fn from_mass_stiffness(m: T, k: T, c: T) -> Result<Self, Error<T>> {
        check_positive("m", m)?;
        check_positive("k", k)?;
        check_nonnegative("c", c)?;
        let omega = (k / m).sqrt();
        let zeta = c / (T::TWO * (k.sqrt() * m.sqrt()));
        Self::new(omega, zeta)
    }

    /// The natural period `2 pi / omega`.
    /// Use it to read the time of one undamped swing, `2 pi / omega`, from a system.
    ///
    /// # Usage
    ///
    /// Use it to get the undamped period, in the time unit of `omega`. It takes no input
    /// besides the system and cannot fail. For the damped oscillation use
    /// [`Sdof::damped_omega`] (its period is `2 pi / damped_omega` when `zeta < 1`).
    /// Common mistake: reading this as the damped period.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let sys = Sdof::new(4.0 * core::f64::consts::PI, 0.05)?;
    /// assert!((sys.period() - 0.5).abs() < 1e-15);
    /// # Ok::<(), ricemath_dynamics::Error<f64>>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// It is the inverse of [`Sdof::from_period`](crate::Sdof::from_period). With damping the
    /// swing that you see is slower: use [`Sdof::damped_omega`](crate::Sdof::damped_omega). The
    /// periods that you give to [`response_spectrum`](crate::response_spectrum) are periods of
    /// this kind. See [frequency](https://en.wikipedia.org/wiki/Frequency).
    ///
    /// # See also
    ///
    /// - [`Sdof::from_period`]: the inverse, a system from its period.
    /// - [`Sdof::damped_omega`]: the circular frequency with damping.
    ///
    /// # Units and range
    /// Units: the result is time (`2 pi / omega`). Range: any `Sdof`; the result is > 0.
    #[must_use]
    pub fn period(&self) -> T {
        T::TAU / self.omega
    }

    /// The damped circular frequency `omega sqrt((1 - zeta) (1 + zeta))` for `zeta < 1`, and 0
    /// for `zeta >= 1` (no oscillation).
    /// Use it to get the frequency at which the system really swings when it has damping.
    ///
    /// # Usage
    ///
    /// Use it for the oscillation frequency of the damped free vibration, in radians per
    /// unit time. For the undamped frequency read the field `omega`; for the undamped period
    /// use [`Sdof::period`]. It cannot fail.
    /// Common mistake: dividing by the result without checking for 0 (`zeta >= 1`).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let sys = Sdof::new(2.0_f64, 0.6)?;
    /// assert!((sys.damped_omega() - 1.6).abs() < 1e-15);
    /// assert_eq!(Sdof::new(2.0_f64, 1.0)?.damped_omega(), 0.0);
    /// # Ok::<(), ricemath_dynamics::Error<f64>>(())
    /// ```
    ///
    /// # How it fits
    ///
    /// Compare it with the swing that you measure on a free shake or compute with
    /// [`free_response`](crate::free_response). The undamped values are in
    /// [`Sdof::new`](crate::Sdof::new) and [`Sdof::period`](crate::Sdof::period). See [damping
    /// ratio](https://en.wikipedia.org/wiki/Damping_ratio).
    ///
    /// # See also
    ///
    /// - [`Sdof::period`]: the undamped period.
    /// - [`free_response`](crate::free_response): the free vibration at this frequency.
    ///
    /// # Units and range
    /// Units: the result is radians/time. Range: any `Sdof`; the result is in `[0, omega]`.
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
