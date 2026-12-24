//! Numbers with an uncertainty: the `_u` and `_propagate` C functions.
//! The layouts of the measured types are frozen. An error writes nothing to the outputs.
use super::{
    Fault, RM_DYNAMICS_NULL_POINTER, RM_DYNAMICS_PANIC, RM_DYNAMICS_UNKNOWN_ERROR,
    RmDynamicsErrorDetail, at, fault_of, finish,
};
use core::ffi::c_char;
use ricemath_dynamics::uncertain::{Field, Propagated, PropagatedMany, UncertainError};
use ricemath_dynamics::{Float, Sdof, damping, free, harmonic, modal, pulse};

/// Kind of a bad standard deviation.
pub const RM_DYNAMICS_BAD_STD_DEV: i32 = 8;
/// Kind of a bad correlation matrix.
pub const RM_DYNAMICS_BAD_CORRELATION: i32 = 9;
/// Kind of a result with no output left.
pub const RM_DYNAMICS_UNAVAILABLE: i32 = 10;
/// Note kind: the result is valid, an input or seam is near its limit.
pub const RM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable.
pub const RM_NOTE_UNAVAILABLE: i32 = 2;

/// A measured input.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
}
/// A measured output with its note.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOut<T> {
    /// Value.
    pub value: T,
    /// Standard deviation.
    pub std_dev: T,
    /// Note: 0, or kind + 256 * (input position + 1).
    pub note: i32,
}
/// A system with measured parameters.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDynamicsSdofU<T> {
    /// Natural angular frequency.
    pub omega: RmMeasured<T>,
    /// Damping ratio.
    pub zeta: RmMeasured<T>,
}

pub(crate) enum UFail<T> {
    Null(&'static str),
    Unc(UncertainError<T>),
}
impl<T> From<UncertainError<T>> for UFail<T> {
    fn from(e: UncertainError<T>) -> Self {
        Self::Unc(e)
    }
}
fn fault(code: i32, field: &'static str, reason: &'static str) -> Fault {
    Fault {
        code,
        field,
        reason,
        found: None,
        index: None,
        expected_value: None,
    }
}
pub(crate) fn guard_u<T: Float>(
    params: &[&str],
    nulls: &[&str],
    f: impl FnOnce() -> Result<(), UFail<T>>,
) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(UFail::Null(name))) => Err(fault(
            at(RM_DYNAMICS_NULL_POINTER, name, nulls),
            name,
            "the pointer is null",
        )),
        Ok(Err(UFail::Unc(e))) => Err(fault_of_uncertain(&e, params)),
        Err(_) => Err(fault(
            RM_DYNAMICS_PANIC,
            "",
            "the library had an internal error",
        )),
    }
}
/// Maps an uncertain-call error to a compact fault; `params` names the inputs in order.
#[must_use]
pub fn fault_of_uncertain<T: Float>(e: &UncertainError<T>, params: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => fault(
            at(RM_DYNAMICS_BAD_STD_DEV, input, params),
            input,
            "std_dev must be finite and not negative",
        ),
        UncertainError::BadCorrelation { reason } => {
            fault(RM_DYNAMICS_BAD_CORRELATION, "corr", reason)
        }
        UncertainError::Unavailable(u) => fault(RM_DYNAMICS_UNAVAILABLE, "", u.reason),
        UncertainError::Plain(p) => fault_of(p, params),
        _ => fault(RM_DYNAMICS_UNKNOWN_ERROR, "", ""),
    }
}
/// Note of a `near_limit` warning that names `input`; `params` names the inputs in order.
#[must_use]
pub fn near_limit_note(input: &str, params: &[&str]) -> i32 {
    at(RM_NOTE_NEAR_LIMIT, input, params)
}
pub(crate) fn not_null<T, P>(p: *const P, name: &'static str) -> Result<(), UFail<T>> {
    if p.is_null() {
        Err(UFail::Null(name))
    } else {
        Ok(())
    }
}
/// Returns a static text for a note.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_note_text(note: i32) -> *const c_char {
    match note & 255 {
        0 => c"nothing to report",
        1 => c"near_limit: the result is valid; an input or a seam is within 2 standard deviations of a limit",
        2 => c"unavailable: this output has no correct standard deviation",
        _ => c"unknown note",
    }
    .as_ptr()
}
pub(crate) fn one<T, const N: usize>(p: Propagated<T, N>) -> PropagatedMany<T, N, 1> {
    PropagatedMany {
        outputs: [Ok(p.output)],
        gradients: [p.gradient],
    }
}
pub(crate) fn same<T, const N: usize, const K: usize>(
    p: PropagatedMany<T, N, K>,
) -> PropagatedMany<T, N, K> {
    p
}
fn convert<T: Float>(f: &Field<T>, params: &[&str]) -> RmMeasuredOut<T> {
    match f {
        Ok(u) => RmMeasuredOut {
            value: u.value,
            std_dev: u.std_dev,
            note: u
                .warning
                .map_or(0, |w| at(RM_NOTE_NEAR_LIMIT, w.input, params)),
        },
        Err(_) => RmMeasuredOut {
            value: T::NAN,
            std_dev: T::NAN,
            note: RM_NOTE_UNAVAILABLE,
        },
    }
}
fn fill<T: Float>(src: &[T], dst: &mut [T]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d = *s;
    }
}
fn matrix<T: Float, const N: usize>(src: &[T]) -> [[T; N]; N] {
    let mut m = [[T::ZERO; N]; N];
    for (row, chunk) in m.iter_mut().zip(src.chunks_exact(N)) {
        fill(chunk, row);
    }
    m
}
type Prop<T, const N: usize, const K: usize> = Result<PropagatedMany<T, N, K>, UncertainError<T>>;
/// Body of a `_u` function. `out` must be nonnull.
pub(crate) fn run_u<T: Float, const N: usize, const K: usize>(
    params: &[&str],
    values: [RmMeasured<T>; N],
    out: *mut [RmMeasuredOut<T>; K],
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Prop<T, N, K>,
) -> Result<(), UFail<T>> {
    let r = f(values.map(|m| m.value), values.map(|m| m.std_dev), None)?;
    let arr = r.outputs.map(|o| convert(&o, params));
    // SAFETY: the caller provides a writable aligned output; the macro checked it is not null.
    unsafe { out.write(arr) };
    Ok(())
}
/// Body of a `_propagate` function.
///
/// # Safety
/// Nonnull pointers must be valid for the documented lengths.
pub(crate) unsafe fn run_p<T: Float, const N: usize, const K: usize>(
    params: &[&str],
    ptrs: [*const T; 3],
    outs: (*mut T, *mut T, *mut i32, *mut T),
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Prop<T, N, K>,
) -> Result<(), UFail<T>> {
    let [value, std, corr] = ptrs;
    let (ov, os, on, og) = outs;
    not_null(value, "value")?;
    not_null(std, "std_dev")?;
    not_null(ov, "out_value")?;
    not_null(os, "out_std_dev")?;
    not_null(on, "out_note")?;
    let mut v = [T::ZERO; N];
    let mut s = [T::ZERO; N];
    // SAFETY: nonnull; the caller guarantees N readable values in each input array.
    fill(unsafe { core::slice::from_raw_parts(value, N) }, &mut v);
    // SAFETY: as above.
    fill(unsafe { core::slice::from_raw_parts(std, N) }, &mut s);
    let c = if corr.is_null() {
        None
    } else {
        // SAFETY: the caller guarantees N * N readable values when corr is not null.
        Some(matrix::<T, N>(unsafe {
            core::slice::from_raw_parts(corr, N * N)
        }))
    };
    let r = f(v, s, c.as_ref())?;
    // SAFETY: the caller guarantees K writable values in the output array.
    let ov = unsafe { core::slice::from_raw_parts_mut(ov, K) };
    // SAFETY: as above.
    let os = unsafe { core::slice::from_raw_parts_mut(os, K) };
    // SAFETY: as above.
    let on = unsafe { core::slice::from_raw_parts_mut(on, K) };
    let converted = r.outputs.map(|o| convert(&o, params));
    for (((d, o), n), c) in ov
        .iter_mut()
        .zip(os.iter_mut())
        .zip(on.iter_mut())
        .zip(&converted)
    {
        *d = c.value;
        *o = c.std_dev;
        *n = c.note;
    }
    if !og.is_null() {
        // SAFETY: the caller guarantees K * N writable values when out_grad is not null.
        let og = unsafe { core::slice::from_raw_parts_mut(og, K * N) };
        for (row, g) in og.chunks_exact_mut(N).zip(&r.gradients) {
            fill(g, row);
        }
    }
    Ok(())
}

macro_rules! unc {
    ($doc:literal, $u64:ident, $u32:ident, $p64:ident, $p32:ident, $core:path, $wrap:ident, $k:literal,
     [$($name:literal),*], sys, ($($arg:ident),*), ($($extra:ident),*)) => {
        unc! { @sys $doc, $u64, $p64, f64, $core, $wrap, $k, [$($name),*], ($($arg),*), ($($extra),*) }
        unc! { @sys $doc, $u32, $p32, f32, $core, $wrap, $k, [$($name),*], ($($arg),*), ($($extra),*) }
    };
    ($doc:literal, $u64:ident, $u32:ident, $p64:ident, $p32:ident, $core:path, $wrap:ident, $k:literal,
     [$($name:literal),*], plain, ($($arg:ident),*), ($($extra:ident),*)) => {
        unc! { @plain $doc, $u64, $p64, f64, $core, $wrap, $k, [$($name),*], ($($arg),*), ($($extra),*) }
        unc! { @plain $doc, $u32, $p32, f32, $core, $wrap, $k, [$($name),*], ($($arg),*), ($($extra),*) }
    };
    (@plain $doc:literal, $u:ident, $p:ident, $t:ty, $core:path, $wrap:ident, $k:literal,
     [$($name:literal),*], ($($arg:ident),*), ($($extra:ident),*)) => {
        #[doc = $doc]
        /// Writes the result to `out` on success only; a warning is in `note`, and status is 0.
        /// # Safety
        /// `out` must be writable for one result; `detail` may be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u($($arg: RmMeasured<$t>,)* $($extra: u32,)* out: *mut [RmMeasuredOut<$t>; $k], detail: *mut RmDynamicsErrorDetail) -> i32 {
            let params = [$(stringify!($arg),)* $(stringify!($extra),)* "out"];
            finish(guard_u::<$t>(&params, &params, || {
                not_null(out, "out")?;
                run_u(&params, [$($arg),*], out, |v, s, c| Ok($wrap($core(v, s, $($extra,)* c)?)))
            }), detail)
        }
        #[doc = $doc]
        /// The lower-level form: arrays of values, standard deviations and an optional
        /// row-major correlation matrix; `out_grad` may be null.
        /// # Safety
        /// Nonnull pointers must be valid for the documented lengths.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(value: *const $t, std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t, $($extra: u32,)* detail: *mut RmDynamicsErrorDetail) -> i32 {
            let names = [$($name),*];
            let nulls = ["value", "std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad", $(stringify!($extra),)*];
            finish(guard_u::<$t>(&names, &nulls, || {
                // SAFETY: the caller guarantees the documented lengths; nulls are checked inside.
                unsafe { run_p(&names, [value, std_dev, corr], (out_value, out_std_dev, out_note, out_grad), |v, s, c| Ok($wrap($core(v, s, $($extra,)* c)?))) }
            }), detail)
        }
    };
    (@sys $doc:literal, $u:ident, $p:ident, $t:ty, $core:path, $wrap:ident, $k:literal,
     [$($name:literal),*], ($($arg:ident),*), ($($extra:ident),*)) => {
        #[doc = $doc]
        /// Writes the result to `out` on success only; a warning is in `note`, and status is 0.
        /// # Safety
        /// `sys` must be readable and `out` writable; `detail` may be null or writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u(sys: *const RmDynamicsSdofU<$t>, $($arg: RmMeasured<$t>,)* $($extra: u32,)* out: *mut [RmMeasuredOut<$t>; $k], detail: *mut RmDynamicsErrorDetail) -> i32 {
            let params = ["sys", $(stringify!($arg),)* $(stringify!($extra),)* "out"];
            finish(guard_u::<$t>(&params, &params, || {
                not_null(sys, "sys")?;
                not_null(out, "out")?;
                // SAFETY: the caller provides a readable aligned system; null was checked above.
                let s = unsafe { *sys };
                run_u(&params, [s.omega, s.zeta, $($arg),*], out, |v, s, c| Ok($wrap($core(v, s, $($extra,)* c)?)))
            }), detail)
        }
        #[doc = $doc]
        /// The lower-level form: arrays of values (omega and zeta first), standard deviations
        /// and an optional row-major correlation matrix; `out_grad` may be null.
        /// # Safety
        /// Nonnull pointers must be valid for the documented lengths.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(value: *const $t, std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t, $($extra: u32,)* detail: *mut RmDynamicsErrorDetail) -> i32 {
            let names = [$($name),*];
            let nulls = ["value", "std_dev", "corr", "out_value", "out_std_dev", "out_note", "out_grad", $(stringify!($extra),)*];
            finish(guard_u::<$t>(&names, &nulls, || {
                // SAFETY: the caller guarantees the documented lengths; nulls are checked inside.
                unsafe { run_p(&names, [value, std_dev, corr], (out_value, out_std_dev, out_note, out_grad), |v, s, c| Ok($wrap($core(v, s, $($extra,)* c)?))) }
            }), detail)
        }
    };
}

unc! { "Uncertain `rayleigh_coefficients` `[a0,a1]`.", rm_dynamics_rayleigh_coefficients_u, rm_dynamics_rayleigh_coefficients_f32_u, rm_dynamics_rayleigh_coefficients_propagate, rm_dynamics_rayleigh_coefficients_f32_propagate, damping::rayleigh_coefficients_propagate, same, 2, ["omega_i", "omega_j", "zeta_i", "zeta_j"], plain, (omega_i, omega_j, zeta_i, zeta_j), () }
unc! { "Uncertain `rayleigh_ratio`.", rm_dynamics_rayleigh_ratio_u, rm_dynamics_rayleigh_ratio_f32_u, rm_dynamics_rayleigh_ratio_propagate, rm_dynamics_rayleigh_ratio_f32_propagate, damping::rayleigh_ratio_propagate, one, 1, ["a0", "a1", "omega"], plain, (a0, a1, omega), () }
unc! { "Uncertain `zeta_from_decay`.", rm_dynamics_zeta_from_decay_u, rm_dynamics_zeta_from_decay_f32_u, rm_dynamics_zeta_from_decay_propagate, rm_dynamics_zeta_from_decay_f32_propagate, damping::zeta_from_decay_propagate, one, 1, ["u_first", "u_last"], plain, (u_first, u_last), (cycles) }
unc! { "Uncertain `zeta_from_half_power`.", rm_dynamics_zeta_from_half_power_u, rm_dynamics_zeta_from_half_power_f32_u, rm_dynamics_zeta_from_half_power_propagate, rm_dynamics_zeta_from_half_power_f32_propagate, damping::zeta_from_half_power_propagate, one, 1, ["f1", "f2"], plain, (f1, f2), () }
unc! { "Uncertain `cqc_correlation`.", rm_dynamics_cqc_correlation_u, rm_dynamics_cqc_correlation_f32_u, rm_dynamics_cqc_correlation_propagate, rm_dynamics_cqc_correlation_f32_propagate, modal::cqc_correlation_propagate, one, 1, ["beta", "zeta"], plain, (beta, zeta), () }
unc! { "Uncertain `harmonic_response` `[rd,phase,rv,ra,tr]`.", rm_dynamics_harmonic_response_u, rm_dynamics_harmonic_response_f32_u, rm_dynamics_harmonic_response_propagate, rm_dynamics_harmonic_response_f32_propagate, harmonic::harmonic_response_propagate, same, 5, ["zeta", "r"], plain, (zeta, r), () }
unc! { "Uncertain `resonance_peak` `[ratio,amplification]`.", rm_dynamics_resonance_peak_u, rm_dynamics_resonance_peak_f32_u, rm_dynamics_resonance_peak_propagate, rm_dynamics_resonance_peak_f32_propagate, harmonic::resonance_peak_propagate, same, 2, ["zeta"], plain, (zeta), () }
unc! { "Uncertain `free_response` `[u,v,a]`.", rm_dynamics_free_response_u, rm_dynamics_free_response_f32_u, rm_dynamics_free_response_propagate, rm_dynamics_free_response_f32_propagate, free::free_response_propagate, same, 3, ["omega", "zeta", "u0", "v0", "t"], sys, (u0, v0, t), () }
unc! { "Uncertain `step_response` `[u,v]`.", rm_dynamics_step_response_u, rm_dynamics_step_response_f32_u, rm_dynamics_step_response_propagate, rm_dynamics_step_response_f32_propagate, pulse::step_response_propagate, same, 2, ["omega", "zeta", "t"], sys, (t), () }
unc! { "Uncertain `rectangular_pulse_response` `[u,v]`.", rm_dynamics_rectangular_pulse_response_u, rm_dynamics_rectangular_pulse_response_f32_u, rm_dynamics_rectangular_pulse_response_propagate, rm_dynamics_rectangular_pulse_response_f32_propagate, pulse::rectangular_pulse_response_propagate, same, 2, ["omega", "zeta", "td", "t"], sys, (td, t), () }
unc! { "Uncertain `ramp_step_response` `[u,v]`.", rm_dynamics_ramp_step_response_u, rm_dynamics_ramp_step_response_f32_u, rm_dynamics_ramp_step_response_propagate, rm_dynamics_ramp_step_response_f32_propagate, pulse::ramp_step_response_propagate, same, 2, ["omega", "zeta", "tr", "t"], sys, (tr, t), () }
unc! { "Uncertain `half_sine_pulse_response` `[u,v]`.", rm_dynamics_half_sine_pulse_response_u, rm_dynamics_half_sine_pulse_response_f32_u, rm_dynamics_half_sine_pulse_response_propagate, rm_dynamics_half_sine_pulse_response_f32_propagate, pulse::half_sine_pulse_response_propagate, same, 2, ["omega", "zeta", "td", "t"], sys, (td, t), () }
unc! { "Uncertain `triangular_pulse_response` `[u,v]`.", rm_dynamics_triangular_pulse_response_u, rm_dynamics_triangular_pulse_response_f32_u, rm_dynamics_triangular_pulse_response_propagate, rm_dynamics_triangular_pulse_response_f32_propagate, pulse::triangular_pulse_response_propagate, same, 2, ["omega", "zeta", "td", "t"], sys, (td, t), () }
unc! { "Uncertain `Sdof::new` `[omega,zeta]`.", rm_dynamics_sdof_new_u, rm_dynamics_sdof_new_f32_u, rm_dynamics_sdof_new_propagate, rm_dynamics_sdof_new_f32_propagate, Sdof::new_propagate, same, 2, ["omega", "zeta"], plain, (omega, zeta), () }
unc! { "Uncertain `Sdof::from_period` `[omega,zeta]`.", rm_dynamics_sdof_from_period_u, rm_dynamics_sdof_from_period_f32_u, rm_dynamics_sdof_from_period_propagate, rm_dynamics_sdof_from_period_f32_propagate, Sdof::from_period_propagate, same, 2, ["period", "zeta"], plain, (period, zeta), () }
unc! { "Uncertain `Sdof::from_mass_stiffness` `[omega,zeta]`.", rm_dynamics_sdof_from_mass_stiffness_u, rm_dynamics_sdof_from_mass_stiffness_f32_u, rm_dynamics_sdof_from_mass_stiffness_propagate, rm_dynamics_sdof_from_mass_stiffness_f32_propagate, Sdof::from_mass_stiffness_propagate, same, 2, ["m", "k", "c"], plain, (m, k, c), () }
unc! { "Uncertain `Sdof::period`.", rm_dynamics_sdof_period_u, rm_dynamics_sdof_period_f32_u, rm_dynamics_sdof_period_propagate, rm_dynamics_sdof_period_f32_propagate, Sdof::period_propagate, one, 1, ["omega", "zeta"], sys, (), () }
unc! { "Uncertain `Sdof::damped_omega`.", rm_dynamics_sdof_damped_omega_u, rm_dynamics_sdof_damped_omega_f32_u, rm_dynamics_sdof_damped_omega_propagate, rm_dynamics_sdof_damped_omega_f32_propagate, Sdof::damped_omega_propagate, one, 1, ["omega", "zeta"], sys, (), () }
