//! The linear single-degree-of-freedom (SDOF) system.
//!
//! Design point D2 (`PLAN.md`). The equation of motion per unit mass is
//! `u'' + 2 zeta omega u' + omega^2 u = p(t)`, with `p` the force per unit mass (or `-ag` for
//! a ground acceleration `ag`). Every function of the crate takes the system as [`Sdof`].

use crate::error::{Error, check_nonnegative, check_positive};
use crate::float::Float;
use crate::uncertain::{
    Field, Measured, Propagated, PropagatedMany, Uncertain, UncertainError, Warning, field, first,
    low, near, prepare, single, split, to64,
};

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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#sdofnew`
    /// - Status: complete (definition; see the method section).
    ///
    /// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
    /// Constants are converted to that type before evaluation.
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#sdoffrom_period`
    /// - Status: complete (definition; see the method section).
    ///
    /// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
    /// Constants are converted to that type before evaluation.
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#sdoffrom_mass_stiffness`
    /// - Status: complete (derived; see the method section).
    ///
    /// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
    /// Constants are converted to that type before evaluation.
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#sdofperiod`
    /// - Status: complete (definition; see the method section).
    #[must_use]
    ///
    /// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
    /// Constants are converted to that type before evaluation.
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
    ///
    /// # References
    ///
    /// - Method: `docs/methods/system.md#sdofdamped_omega`
    /// - Status: complete (definition; see the method section).
    #[must_use]
    ///
    /// Calculation policy: this general algorithm uses the caller type (`f32` or `f64`).
    /// Constants are converted to that type before evaluation.
    pub fn damped_omega(&self) -> T {
        if self.zeta < T::ONE {
            self.omega * ((T::ONE - self.zeta) * (T::ONE + self.zeta)).sqrt()
        } else {
            T::ZERO
        }
    }
}

/// Two outputs of a system constructor: the `omega` and the `zeta` of the result.
type Pair<T> = Result<PropagatedMany<T, 2, 2>, UncertainError<T>>;

/// Makes both outputs of a constructor from their gradients.
fn pair<T: Float, const N: usize>(
    values: [T; 2],
    g: [[f64; N]; 2],
    u: &[f64; N],
    r: Option<&[[f64; N]; N]>,
    warn: [Option<Warning>; 2],
) -> Result<PropagatedMany<T, N, 2>, UncertainError<T>> {
    let make = |value: T, gr: &[f64; N], w: Option<Warning>| match field(value, gr, u, r, w) {
        Ok((o, gr)) => (Ok(o), gr),
        Err(e) => (Err(e), [T::ZERO; N]),
    };
    let [v0, v1] = values;
    let [gr0, gr1] = &g;
    let [w0, w1] = warn;
    let (f0, g0) = make(v0, gr0, w0);
    let (f1, g1) = make(v1, gr1, w1);
    if let (Err(e), Err(_)) = (&f0, &f1) {
        return Err(UncertainError::Unavailable(*e));
    }
    Ok(PropagatedMany {
        outputs: [f0, f1],
        gradients: [g0, g1],
    })
}

impl<T: Float> Sdof<T> {
    /// [`Sdof::new`] with the standard deviation and gradient of `omega` and `zeta`: the
    /// array form of [`Sdof::new_u`].
    ///
    /// # Usage
    ///
    /// Use it with a correlation matrix, or to get the gradient.
    ///
    /// # Errors
    ///
    /// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let p = Sdof::new_propagate([20.0_f64, 0.05], [0.1, 0.01], None).unwrap();
    /// assert_eq!(p.gradients[0], [1.0, 0.0]);
    /// ```
    ///
    /// # How it fits
    ///
    /// Lower-level form of [`Sdof::new_u`].
    ///
    /// # See also
    ///
    /// - [`Sdof::new`]: the plain call.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call; `near_limit` when `omega - 2 std_dev`
    /// reaches 0 or `zeta - 2 std_dev` is below 0.
    ///
    /// # References
    ///
    /// - Same as `Sdof::new`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn new_propagate(values: [T; 2], std_dev: [T; 2], corr: Option<&[[T; 2]; 2]>) -> Pair<T> {
        let [omega, zeta] = values;
        let sys = Self::new(omega, zeta)?;
        let (u, r) = prepare(&std_dev, &["omega", "zeta"], corr)?;
        let [w, z] = to64(&values);
        let [sw, sz] = u;
        pair(
            [sys.omega, sys.zeta],
            [[1.0, 0.0], [0.0, 1.0]],
            &u,
            r.as_ref(),
            [
                low("omega", w, sw, 0.0, true),
                low("zeta", z, sz, 0.0, false),
            ],
        )
    }

    /// [`Sdof::new`] for a measured `omega` and `zeta`.
    ///
    /// # Usage
    ///
    /// Use it when `omega` or `zeta` has an uncertainty.
    ///
    /// # Errors
    ///
    /// As [`Sdof::new_propagate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// use ricemath_dynamics::uncertain::Measured;
    /// let m = |v, s| Measured::new(v, s).unwrap();
    /// let [w, _z] = Sdof::new_u(m(20.0_f64, 0.1), m(0.05, 0.01)).unwrap();
    /// assert_eq!(w.unwrap().std_dev, 0.1);
    /// ```
    ///
    /// # How it fits
    ///
    /// Same inputs as [`Sdof::new`], each with a standard deviation.
    ///
    /// # See also
    ///
    /// - [`Sdof::new_propagate`]: the array form.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call.
    ///
    /// # References
    ///
    /// - Same as `Sdof::new`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn new_u(
        omega: Measured<T>,
        zeta: Measured<T>,
    ) -> Result<[Field<T>; 2], UncertainError<T>> {
        let (v, s) = split([omega, zeta]);
        Ok(Self::new_propagate(v, s, None)?.outputs)
    }

    /// [`Sdof::from_period`] with the standard deviation and gradient of the `omega` and `zeta`
    /// of the result: the array form of [`Sdof::from_period_u`].
    ///
    /// # Usage
    ///
    /// Use it with a correlation matrix, or to get the gradient.
    ///
    /// # Errors
    ///
    /// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let p = Sdof::from_period_propagate([1.0_f64, 0.05], [0.0; 2], None).unwrap();
    /// assert!(p.gradients[0][0] < 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Lower-level form of [`Sdof::from_period_u`].
    ///
    /// # See also
    ///
    /// - [`Sdof::from_period`]: the plain call.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call; `near_limit` when `period - 2 std_dev`
    /// reaches 0 or `zeta - 2 std_dev` is below 0.
    ///
    /// # References
    ///
    /// - Same as `Sdof::from_period`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn from_period_propagate(
        values: [T; 2],
        std_dev: [T; 2],
        corr: Option<&[[T; 2]; 2]>,
    ) -> Pair<T> {
        let [period, zeta] = values;
        let sys = Self::from_period(period, zeta)?;
        let (u, r) = prepare(&std_dev, &["period", "zeta"], corr)?;
        let [p, z] = to64(&values);
        let [sp, sz] = u;
        let dw = -core::f64::consts::TAU / (p * p);
        pair(
            [sys.omega, sys.zeta],
            [[dw, 0.0], [0.0, 1.0]],
            &u,
            r.as_ref(),
            [
                low("period", p, sp, 0.0, true),
                low("zeta", z, sz, 0.0, false),
            ],
        )
    }

    /// [`Sdof::from_period`] for a measured `period` and `zeta`.
    ///
    /// # Usage
    ///
    /// Use it when `period` or `zeta` has an uncertainty.
    ///
    /// # Errors
    ///
    /// As [`Sdof::from_period_propagate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// use ricemath_dynamics::uncertain::Measured;
    /// let m = |v, s| Measured::new(v, s).unwrap();
    /// let [w, _z] = Sdof::from_period_u(m(1.0_f64, 0.01), m(0.05, 0.0)).unwrap();
    /// assert!(w.unwrap().std_dev > 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Same inputs as [`Sdof::from_period`], each with a standard deviation.
    ///
    /// # See also
    ///
    /// - [`Sdof::from_period_propagate`]: the array form.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call.
    ///
    /// # References
    ///
    /// - Same as `Sdof::from_period`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn from_period_u(
        period: Measured<T>,
        zeta: Measured<T>,
    ) -> Result<[Field<T>; 2], UncertainError<T>> {
        let (v, s) = split([period, zeta]);
        Ok(Self::from_period_propagate(v, s, None)?.outputs)
    }

    /// [`Sdof::from_mass_stiffness`] with the standard deviation and gradient of the `omega`
    /// and `zeta` of the result: the array form of [`Sdof::from_mass_stiffness_u`].
    ///
    /// # Usage
    ///
    /// Use it with a correlation matrix of `m`, `k` and `c`, or to get the gradient.
    ///
    /// # Errors
    ///
    /// The plain error as `Plain`; `BadStdDev`; `BadCorrelation`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let p = Sdof::from_mass_stiffness_propagate([1.0_f64, 4.0, 0.2], [0.0; 3], None).unwrap();
    /// assert!(p.gradients[0][0] < 0.0 && p.gradients[0][1] > 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Lower-level form of [`Sdof::from_mass_stiffness_u`].
    ///
    /// # See also
    ///
    /// - [`Sdof::from_mass_stiffness`]: the plain call.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call; `near_limit` when `m`, `k` or `c`
    /// minus 2 standard deviations reaches 0 (`c`: is below 0).
    ///
    /// # References
    ///
    /// - Same as `Sdof::from_mass_stiffness`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn from_mass_stiffness_propagate(
        values: [T; 3],
        std_dev: [T; 3],
        corr: Option<&[[T; 3]; 3]>,
    ) -> Result<PropagatedMany<T, 3, 2>, UncertainError<T>> {
        let [m, k, c] = values;
        let sys = Self::from_mass_stiffness(m, k, c)?;
        let (u, r) = prepare(&std_dev, &["m", "k", "c"], corr)?;
        let [mm, kk, cc] = to64(&values);
        let [sm, sk, sc] = u;
        let w = Float::sqrt(kk / mm);
        let root = Float::sqrt(kk) * Float::sqrt(mm);
        let z = cc / (2.0 * root);
        pair(
            [sys.omega, sys.zeta],
            [
                [-w / (2.0 * mm), w / (2.0 * kk), 0.0],
                [-z / (2.0 * mm), -z / (2.0 * kk), 1.0 / (2.0 * root)],
            ],
            &u,
            r.as_ref(),
            [
                first([low("m", mm, sm, 0.0, true), low("k", kk, sk, 0.0, true)]),
                first([
                    low("m", mm, sm, 0.0, true),
                    low("k", kk, sk, 0.0, true),
                    low("c", cc, sc, 0.0, false),
                ]),
            ],
        )
    }

    /// [`Sdof::from_mass_stiffness`] for a measured mass, stiffness and damping coefficient.
    ///
    /// # Usage
    ///
    /// Use it when `m`, `k` or `c` has an uncertainty.
    ///
    /// # Errors
    ///
    /// As [`Sdof::from_mass_stiffness_propagate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// use ricemath_dynamics::uncertain::Measured;
    /// let m = |v, s| Measured::new(v, s).unwrap();
    /// let [w, _z] = Sdof::from_mass_stiffness_u(m(1.0_f64, 0.01), m(4.0, 0.0), m(0.2, 0.0)).unwrap();
    /// assert!(w.unwrap().std_dev > 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Same inputs as [`Sdof::from_mass_stiffness`], each with a standard deviation.
    ///
    /// # See also
    ///
    /// - [`Sdof::from_mass_stiffness_propagate`]: the array form.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call.
    ///
    /// # References
    ///
    /// - Same as `Sdof::from_mass_stiffness`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn from_mass_stiffness_u(
        m: Measured<T>,
        k: Measured<T>,
        c: Measured<T>,
    ) -> Result<[Field<T>; 2], UncertainError<T>> {
        let (v, s) = split([m, k, c]);
        Ok(Self::from_mass_stiffness_propagate(v, s, None)?.outputs)
    }

    /// [`Sdof::period`] with its standard deviation and gradient: the array form of
    /// [`Sdof::period_u`]. The inputs are the `omega` and `zeta` of the system.
    ///
    /// # Usage
    ///
    /// Use it with a correlation matrix, or to get the gradient.
    ///
    /// # Errors
    ///
    /// The plain error of [`Sdof::new`] as `Plain`; `BadStdDev`; `BadCorrelation`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let p = Sdof::period_propagate([2.0_f64, 0.05], [0.0; 2], None).unwrap();
    /// assert_eq!(p.gradient[1], 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Lower-level form of [`Sdof::period_u`].
    ///
    /// # See also
    ///
    /// - [`Sdof::period`]: the plain call.
    ///
    /// # Units and range
    /// Units: the `std_dev` of the result is a time. Range: as [`Sdof::new`]; `near_limit` when
    /// `omega - 2 std_dev` reaches 0 or `zeta - 2 std_dev` is below 0.
    ///
    /// # References
    ///
    /// - Same as `Sdof::period`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn period_propagate(
        values: [T; 2],
        std_dev: [T; 2],
        corr: Option<&[[T; 2]; 2]>,
    ) -> Result<Propagated<T, 2>, UncertainError<T>> {
        let [omega, zeta] = values;
        let value = Self::new(omega, zeta)?.period();
        let (u, r) = prepare(&std_dev, &["omega", "zeta"], corr)?;
        let [w, z] = to64(&values);
        let [sw, sz] = u;
        let g = [-core::f64::consts::TAU / (w * w), 0.0];
        let warn = first([
            low("omega", w, sw, 0.0, true),
            low("zeta", z, sz, 0.0, false),
        ]);
        single(value, &g, &u, r.as_ref(), warn)
    }

    /// [`Sdof::period`] for a system with a measured `omega` and `zeta`.
    ///
    /// # Usage
    ///
    /// Use it when `omega` has an uncertainty.
    ///
    /// # Errors
    ///
    /// As [`Sdof::period_propagate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// use ricemath_dynamics::uncertain::Measured;
    /// let m = |v, s| Measured::new(v, s).unwrap();
    /// let p = Sdof::period_u(m(2.0_f64, 0.01), m(0.05, 0.0)).unwrap();
    /// assert!(p.std_dev > 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Same inputs as the fields of the system of [`Sdof::period`].
    ///
    /// # See also
    ///
    /// - [`Sdof::period_propagate`]: the array form.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call.
    ///
    /// # References
    ///
    /// - Same as `Sdof::period`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn period_u(
        omega: Measured<T>,
        zeta: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError<T>> {
        let (v, s) = split([omega, zeta]);
        Ok(Self::period_propagate(v, s, None)?.output)
    }

    /// [`Sdof::damped_omega`] with its standard deviation and gradient: the array form of
    /// [`Sdof::damped_omega_u`]. The inputs are the `omega` and `zeta` of the system.
    ///
    /// # Usage
    ///
    /// Use it with a correlation matrix, or to get the gradient. Near `zeta = 1` the
    /// formula changes (the result is 0 for `zeta >= 1`): within 2 standard deviations of
    /// `zeta` of this seam the result has the `near_limit` warning and the slope of the
    /// side below 1; when that slope is not finite the output is unavailable.
    ///
    /// # Errors
    ///
    /// The plain error of [`Sdof::new`] as `Plain`; `BadStdDev`; `BadCorrelation`;
    /// `Unavailable` when the slope is not finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// let p = Sdof::damped_omega_propagate([2.0_f64, 0.5], [0.0; 2], None).unwrap();
    /// assert!(p.gradient[0] > 0.0 && p.gradient[1] < 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Lower-level form of [`Sdof::damped_omega_u`].
    ///
    /// # See also
    ///
    /// - [`Sdof::damped_omega`]: the plain call.
    ///
    /// # Units and range
    /// Units: the `std_dev` of the result is in the unit of `omega`. Range: as [`Sdof::new`].
    ///
    /// # References
    ///
    /// - Same as `Sdof::damped_omega`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn damped_omega_propagate(
        values: [T; 2],
        std_dev: [T; 2],
        corr: Option<&[[T; 2]; 2]>,
    ) -> Result<Propagated<T, 2>, UncertainError<T>> {
        let [omega, zeta] = values;
        let value = Self::new(omega, zeta)?.damped_omega();
        let (u, r) = prepare(&std_dev, &["omega", "zeta"], corr)?;
        let [w, z] = to64(&values);
        let [sw, sz] = u;
        // The value is continuous at zeta = 1, so the step across the seam is 0 (a corner).
        // The side above 1 has the gradient 0; the side below 1 gives the larger deviation.
        let near_seam = sz > 0.0 && (z - 1.0).abs() <= 2.0 * sz;
        let g = if z < 1.0 {
            let root = Float::sqrt((1.0 - z) * (1.0 + z));
            [root, -w * z / root]
        } else if near_seam {
            [0.0, f64::INFINITY]
        } else {
            [0.0, 0.0]
        };
        let warn = first([
            low("omega", w, sw, 0.0, true),
            low("zeta", z, sz, 0.0, false),
            near_seam.then_some(near("zeta")),
        ]);
        single(value, &g, &u, r.as_ref(), warn)
    }

    /// [`Sdof::damped_omega`] for a system with a measured `omega` and `zeta`.
    ///
    /// # Usage
    ///
    /// Use it when `omega` or `zeta` has an uncertainty.
    ///
    /// # Errors
    ///
    /// As [`Sdof::damped_omega_propagate`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_dynamics::Sdof;
    /// use ricemath_dynamics::uncertain::Measured;
    /// let m = |v, s| Measured::new(v, s).unwrap();
    /// let d = Sdof::damped_omega_u(m(2.0_f64, 0.01), m(0.5, 0.01)).unwrap();
    /// assert!(d.std_dev > 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// Same inputs as the fields of the system of [`Sdof::damped_omega`].
    ///
    /// # See also
    ///
    /// - [`Sdof::damped_omega_propagate`]: the array form.
    ///
    /// # Units and range
    /// Units: as the plain call. Range: as the plain call.
    ///
    /// # References
    ///
    /// - Same as `Sdof::damped_omega`; its sources and method apply.
    ///
    /// Calculation policy: the value uses the plain caller type (`f32` or `f64`).
    /// Derivatives and covariance use `f64`; sigma is converted once to the caller type.
    /// First-order sigma is a local linear approximation. A `near_limit` warning marks
    /// a nearby domain boundary or corner; an unavailable field has no usable sigma.
    /// See [`crate::uncertain`] for warnings and unavailable output semantics.
    pub fn damped_omega_u(
        omega: Measured<T>,
        zeta: Measured<T>,
    ) -> Result<Uncertain<T>, UncertainError<T>> {
        let (v, s) = split([omega, zeta]);
        Ok(Self::damped_omega_propagate(v, s, None)?.output)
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
