//! Structural dynamics for `f32` and `f64`: the response of linear single-degree-of-freedom
//! (SDOF) systems and helpers for small multi-degree-of-freedom (MDOF) systems.
//!
//! The crate holds the shared API ([`Float`], [`Error`], the system [`Sdof`]) and these
//! functions, each also re-exported at the root:
//!
//! - free vibration for every damping ratio: [`free_response`];
//! - harmonic steady state and resonance peak: [`harmonic_response`], [`resonance_peak`];
//! - responses from rest to a step, a rectangular pulse and a ramp: [`step_response`],
//!   [`rectangular_pulse_response`], [`ramp_step_response`];
//! - time-step methods for a sampled load: [`newmark()`] (Newmark-beta),
//!   [`central_difference`], [`piecewise_exact`] and its peak [`piecewise_peak`];
//! - the elastic response spectrum of a ground acceleration record: [`response_spectrum`];
//! - Rayleigh damping and damping estimates: [`rayleigh_coefficients`], [`rayleigh_ratio`],
//!   [`zeta_from_decay`], [`zeta_from_half_power`];
//! - natural frequencies and mode shapes of `K phi = omega^2 M phi`: [`modes()`],
//!   [`modes_work_len`];
//! - participation factors and the SRSS and CQC combinations: [`participation`], [`srss`],
//!   [`cqc_correlation`], [`cqc()`].
//!
//! The equation of motion per unit mass is `u'' + 2 zeta omega u' + omega^2 u = p(t)`. The
//! crate is unit-neutral: the caller gives every value in one consistent unit system (for
//! example seconds, metres, kilograms); angles are in radians and frequencies `omega` in
//! radians per unit time. The crate allocates nothing: the caller gives the output and work
//! memory as slices. It is `no_std` without the default feature `std`. Transcendental math goes
//! through `libm`, so results are the same bits on every platform. The crate also depends on
//! `ricemath-core` for shared measured and uncertain number types.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_dynamics::{Sdof, free_response};
//! // m = 2, k = 800, c = 4: omega = 20 rad/s, zeta = 0.05.
//! let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0).unwrap();
//! assert!((sys.omega - 20.0).abs() < 1e-12 && (sys.zeta - 0.05).abs() < 1e-15);
//! // Free decay from u0 = 0.01 after one damped period.
//! let td = 2.0 * core::f64::consts::PI / sys.damped_omega();
//! let [u, _v, _a] = free_response(&sys, 0.01, 0.0, td).unwrap();
//! assert!(u > 0.0 && u < 0.01);
//! ```
//!
//! The functions at the root:
//!
//! ```
//! use ricemath_dynamics::{
//!     Sdof, central_difference, cqc, free_response, harmonic_response, modes, modes_work_len,
//!     newmark, participation, piecewise_exact, rayleigh_coefficients, response_spectrum,
//!     step_response,
//! };
//! let sys = Sdof::new(2.0_f64, 0.05).unwrap();
//! free_response(&sys, 1.0, 0.0, 0.1).unwrap();
//! harmonic_response(0.05_f64, 1.0).unwrap();
//! step_response(&sys, 0.1).unwrap();
//! let (p, mut out) = ([0.0, 1.0], [[0.0; 3]; 2]);
//! newmark(&sys, 0.5, 0.25, 0.01, &p, [0.0, 0.0], &mut out).unwrap();
//! central_difference(&sys, 0.01, &p, [0.0, 0.0], &mut out).unwrap();
//! piecewise_exact(&sys, 0.01, &p, [0.0, 0.0], &mut out).unwrap();
//! response_spectrum(&p, 0.01, 0.05, &[1.0, 2.0], &mut out).unwrap();
//! rayleigh_coefficients(1.0_f64, 2.0, 0.05, 0.05).unwrap();
//! let (mut omega2, mut phi) = ([0.0], [0.0]);
//! let mut work = vec![0.0; modes_work_len(1)];
//! modes(&[8.0_f64], &[2.0], 1, &mut omega2, &mut phi, &mut work).unwrap();
//! participation(&[2.0], 1, &phi, &[1.0]).unwrap();
//! cqc(&[1.0_f64, 0.5], &[1.0, 2.0], 0.05).unwrap();
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;
mod system;

pub mod uncertain;

mod dual;
pub mod free;

pub mod batch;

#[cfg(feature = "simd")]
mod simd;

pub mod central;
pub mod damping;
pub mod harmonic;
pub mod modal;
pub mod modes;
pub mod newmark;
pub mod piecewise;
pub mod pulse;
pub mod spectrum;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use system::Sdof;

// Root-level re-exports of the functions.
pub use central::central_difference;
pub use damping::{rayleigh_coefficients, rayleigh_ratio, zeta_from_decay, zeta_from_half_power};
pub use free::free_response;
pub use harmonic::{harmonic_response, resonance_peak};
pub use modal::{cqc, cqc_correlation, participation, srss};
pub use modes::{modes, modes_work_len};
pub use newmark::newmark;
pub use piecewise::{piecewise_exact, piecewise_peak};
pub use pulse::{ramp_step_response, rectangular_pulse_response, step_response};
pub use spectrum::response_spectrum;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
