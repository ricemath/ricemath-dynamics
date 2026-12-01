//! Structural dynamics for `f32` and `f64`: the response of linear single-degree-of-freedom
//! (SDOF) systems and helpers for small multi-degree-of-freedom (MDOF) systems.
//!
//! The seed holds the shared API ([`Float`], [`Error`], the system [`Sdof`]) and the closed-form
//! free vibration of a damped SDOF system ([`free_response`]) for every damping ratio. The rows
//! of `PLAN.md` add the harmonic steady state and resonance peak, the responses to a step, a
//! rectangular pulse and a ramp, three time-step methods for a sampled load (Newmark-beta,
//! central difference, piecewise exact), the elastic response spectrum of a ground
//! acceleration record, Rayleigh damping and damping estimates, natural frequencies and mode
//! shapes of `K phi = omega^2 M phi`, participation factors and the SRSS and CQC combinations.
//!
//! The equation of motion per unit mass is `u'' + 2 zeta omega u' + omega^2 u = p(t)`. The
//! crate is unit-neutral: the caller gives every value in one consistent unit system (for
//! example seconds, metres, kilograms); angles are in radians and frequencies `omega` in
//! radians per unit time. The crate allocates nothing: the caller gives the output and work
//! memory as slices. It is `no_std` without the default feature `std`. All transcendental math
//! goes through `libm`, so results are the same bits on every platform.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. The
//! modules of the rows hold the description of what a row writes.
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
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod system;

pub mod free;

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
pub use system::Sdof;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use free::free_response;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
