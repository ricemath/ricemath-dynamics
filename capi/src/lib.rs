//! Stateless C interface to `ricemath-dynamics`; outputs are written as each function says.
//! Returned texts are static. An error leaves the output unchanged.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_dynamics::{Error, Float, Sdof, damping, free_response, harmonic, modal, pulse};

// The core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop { core::hint::spin_loop(); }
}

/// Success.
pub const RM_DYNAMICS_OK: i32 = 0;
/// Invalid input.
pub const RM_DYNAMICS_INVALID_INPUT: i32 = 1;
/// Unstable step.
pub const RM_DYNAMICS_UNSTABLE: i32 = 2;
/// Matrix is not positive definite.
pub const RM_DYNAMICS_NOT_POSITIVE_DEFINITE: i32 = 3;
/// Iteration did not converge.
pub const RM_DYNAMICS_NOT_CONVERGED: i32 = 4;
/// Null pointer.
pub const RM_DYNAMICS_NULL_POINTER: i32 = 5;
/// Caught panic.
pub const RM_DYNAMICS_PANIC: i32 = 6;
/// Unknown core error variant.
pub const RM_DYNAMICS_UNKNOWN_ERROR: i32 = 7;

/// Plain C system in consistent units.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDynamicsSdof<T> {
    /// Natural angular frequency.
    pub omega: T,
    /// Damping ratio.
    pub zeta: T,
}

/// Builds a checked core system.
/// # Errors
/// Returns the input error of `Sdof::new`.
pub fn build<T: Float>(s: &RmDynamicsSdof<T>) -> Result<Sdof<T>, Error<T>> {
    Sdof::new(s.omega, s.zeta)
}
/// Copies a core system to its C representation.
pub fn sdof_of<T: Float>(s: &Sdof<T>) -> RmDynamicsSdof<T> {
    RmDynamicsSdof { omega: s.omega, zeta: s.zeta }
}

const ALIASES: [(&str, &str); 2] = [("omega", "sys"), ("zeta", "sys")];
enum Fail<T> { Null(&'static str), Core(Error<T>) }
impl<T> From<Error<T>> for Fail<T> {
    fn from(e: Error<T>) -> Self { Self::Core(e) }
}
fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    let position = params.iter().position(|p| *p == name).or_else(|| {
        ALIASES.iter().find(|(core, _)| *core == name)
            .and_then(|(_, alias)| params.iter().position(|p| p == alias))
    });
    position.and_then(|p| i32::try_from(p + 1).ok())
        .map_or(kind, |p| kind + 256 * p)
}
/// Encodes a core error with the position in the C parameter list, when applicable.
#[must_use]
pub fn error_code<T>(e: &Error<T>, params: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => at(RM_DYNAMICS_INVALID_INPUT, name, params),
        Error::Unstable { .. } => RM_DYNAMICS_UNSTABLE,
        Error::NotPositiveDefinite { .. } => RM_DYNAMICS_NOT_POSITIVE_DEFINITE,
        Error::NotConverged { .. } => RM_DYNAMICS_NOT_CONVERGED,
        _ => RM_DYNAMICS_UNKNOWN_ERROR,
    }
}
fn guard<T>(params: &[&str], f: impl FnOnce() -> Result<(), Fail<T>>) -> i32 {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => RM_DYNAMICS_OK,
        Ok(Err(Fail::Null(name))) => at(RM_DYNAMICS_NULL_POINTER, name, params),
        Ok(Err(Fail::Core(e))) => error_code(&e, params),
        Err(_) => RM_DYNAMICS_PANIC,
    }
}
fn not_null<T, P>(p: *const P, name: &'static str) -> Result<(), Fail<T>> {
    if p.is_null() { Err(Fail::Null(name)) } else { Ok(()) }
}
fn sdof_new<T: Float>(omega: T, zeta: T) -> Result<RmDynamicsSdof<T>, Error<T>> {
    Sdof::new(omega, zeta).map(|s| sdof_of(&s))
}
fn sdof_from_period<T: Float>(period: T, zeta: T) -> Result<RmDynamicsSdof<T>, Error<T>> {
    Sdof::from_period(period, zeta).map(|s| sdof_of(&s))
}
fn sdof_from_mass_stiffness<T: Float>(m: T, k: T, c: T) -> Result<RmDynamicsSdof<T>, Error<T>> {
    Sdof::from_mass_stiffness(m, k, c).map(|s| sdof_of(&s))
}
fn sdof_period<T: Float>(sys: &Sdof<T>) -> Result<T, Error<T>> {
    build(&sdof_of(sys)).map(|s| s.period())
}
fn sdof_damped_omega<T: Float>(sys: &Sdof<T>) -> Result<T, Error<T>> {
    build(&sdof_of(sys)).map(|s| s.damped_omega())
}
macro_rules! kind {
    (real, $t:ty) => { $t };
    (count, $t:ty) => { u32 };
    (pair, $t:ty) => { [$t; 2] };
    (triple, $t:ty) => { [$t; 3] };
    (five, $t:ty) => { [$t; 5] };
    (sdof, $t:ty) => { RmDynamicsSdof<$t> };
}
macro_rules! direct {
    ($doc:literal, $f64:ident, $f32:ident, $path:path, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        direct! { @one $doc, $f64, f64, $path, ($($arg: $kind),*) -> $out }
        direct! { @one $doc, $f32, f32, $path, ($($arg: $kind),*) -> $out }
    };
    (@one $doc:literal, $name:ident, $t:ty, $path:path, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        #[doc = $doc]
        /// Writes one result to `out` on success only.
        /// # Safety
        /// A nonnull `out` must be aligned and writable for one result of its type.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t),)* out: *mut kind!($out, $t)) -> i32 {
            guard(&[$(stringify!($arg),)* "out"], || {
                not_null(out, "out")?;
                let result = $path($($arg),*)?;
                // SAFETY: the caller provides writable aligned output; null was checked above.
                unsafe { out.write(result); }
                Ok(())
            })
        }
    };
}
macro_rules! system {
    ($doc:literal, $f64:ident, $f32:ident, $path:path, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        system! { @one $doc, $f64, f64, $path, ($($arg: $kind),*) -> $out }
        system! { @one $doc, $f32, f32, $path, ($($arg: $kind),*) -> $out }
    };
    (@one $doc:literal, $name:ident, $t:ty, $path:path, ($($arg:ident: $kind:ident),*) -> $out:ident) => {
        #[doc = $doc]
        /// Writes one result to `out` on success only.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for one value of their types;
        /// `sys` must be readable and `out` writable, with no concurrent conflicting access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(sys: *const RmDynamicsSdof<$t>, $($arg: kind!($kind, $t),)* out: *mut kind!($out, $t)) -> i32 {
            guard(&["sys", $(stringify!($arg),)* "out"], || {
                not_null(sys, "sys")?;
                not_null(out, "out")?;
                // SAFETY: the caller provides a readable aligned system; null was checked above.
                let sys = build(unsafe { &*sys })?;
                let result = $path(&sys, $($arg),*)?;
                // SAFETY: the caller provides writable aligned output; null was checked above.
                unsafe { out.write(result); }
                Ok(())
            })
        }
    };
}
direct! { "Returns the system from angular frequency and damping ratio.", rm_dynamics_sdof_new, rm_dynamics_sdof_new_f32, sdof_new, (omega: real, zeta: real) -> sdof }
direct! { "Returns the system from period and damping ratio.", rm_dynamics_sdof_from_period, rm_dynamics_sdof_from_period_f32, sdof_from_period, (period: real, zeta: real) -> sdof }
direct! { "Returns the system from mass, stiffness and viscous damping.", rm_dynamics_sdof_from_mass_stiffness, rm_dynamics_sdof_from_mass_stiffness_f32, sdof_from_mass_stiffness, (m: real, k: real, c: real) -> sdof }
direct! { "Returns harmonic factors [rd, phase, rv, ra, tr].", rm_dynamics_harmonic_response, rm_dynamics_harmonic_response_f32, harmonic::harmonic_response, (zeta: real, r: real) -> five }
direct! { "Returns the resonance peak [r_peak, rd_peak].", rm_dynamics_resonance_peak, rm_dynamics_resonance_peak_f32, harmonic::resonance_peak, (zeta: real) -> pair }
direct! { "Returns Rayleigh coefficients [a0, a1].", rm_dynamics_rayleigh_coefficients, rm_dynamics_rayleigh_coefficients_f32, damping::rayleigh_coefficients, (omega_i: real, omega_j: real, zeta_i: real, zeta_j: real) -> pair }
direct! { "Returns the Rayleigh damping ratio at omega.", rm_dynamics_rayleigh_ratio, rm_dynamics_rayleigh_ratio_f32, damping::rayleigh_ratio, (a0: real, a1: real, omega: real) -> real }
direct! { "Returns damping ratio from free decay peaks separated by cycles.", rm_dynamics_zeta_from_decay, rm_dynamics_zeta_from_decay_f32, damping::zeta_from_decay, (u_first: real, u_last: real, cycles: count) -> real }
direct! { "Returns damping ratio from displacement half-power frequencies.", rm_dynamics_zeta_from_half_power, rm_dynamics_zeta_from_half_power_f32, damping::zeta_from_half_power, (f1: real, f2: real) -> real }
direct! { "Returns the equal-damping CQC correlation coefficient.", rm_dynamics_cqc_correlation, rm_dynamics_cqc_correlation_f32, modal::cqc_correlation, (beta: real, zeta: real) -> real }
system! { "Returns the natural period.", rm_dynamics_sdof_period, rm_dynamics_sdof_period_f32, sdof_period, () -> real }
system! { "Returns damped angular frequency, or zero for critical or overdamping.", rm_dynamics_sdof_damped_omega, rm_dynamics_sdof_damped_omega_f32, sdof_damped_omega, () -> real }
system! { "Returns free vibration [u, v, a] at time t.", rm_dynamics_free_response, rm_dynamics_free_response_f32, free_response, (u0: real, v0: real, t: real) -> triple }
system! { "Returns step response [u, v] per unit static deflection.", rm_dynamics_step_response, rm_dynamics_step_response_f32, pulse::step_response, (t: real) -> pair }
system! { "Returns rectangular pulse response [u, v] per unit static deflection.", rm_dynamics_rectangular_pulse_response, rm_dynamics_rectangular_pulse_response_f32, pulse::rectangular_pulse_response, (td: real, t: real) -> pair }
system! { "Returns ramp step response [u, v] per unit static deflection.", rm_dynamics_ramp_step_response, rm_dynamics_ramp_step_response_f32, pulse::ramp_step_response, (tr: real, t: real) -> pair }

/// Returns the kind from a full error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_error_kind(code: i32) -> i32 { code & 255 }
/// Returns the static kind name from a full error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_error_kind_name(code: i32) -> *const c_char {
    match rm_dynamics_error_kind(code) {
        0 => c"ok", 1 => c"invalid_input", 2 => c"unstable", 3 => c"not_positive_definite",
        4 => c"not_converged", 5 => c"null_pointer", 6 => c"panic", 7 => c"unknown_error", _ => c"unknown",
    }.as_ptr()
}
/// Returns the static library version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
