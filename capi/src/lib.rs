//! Stateless C interface to `ricemath-dynamics`; outputs are written as each function says.
//! Returned texts are static. Output changes on error are documented per function.
#![cfg_attr(not(feature = "std"), no_std)]
// Host C artifacts need the platform panic runtime; firmware supplies the handler below.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;
use core::ffi::c_char;
use ricemath_dynamics::{Error, Float, Sdof, damping, free_response, harmonic, modal, pulse};
// The core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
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
/// Presence bit for the expected integer.
pub const RM_DYNAMICS_DETAIL_EXPECTED: u32 = 1;
/// Presence bit for the found integer.
pub const RM_DYNAMICS_DETAIL_FOUND: u32 = 2;
/// Presence bit for the index.
pub const RM_DYNAMICS_DETAIL_INDEX: u32 = 4;
/// Presence bit for the expected real value.
pub const RM_DYNAMICS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Presence bit for the found real value.
pub const RM_DYNAMICS_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error information, shared by both floating-point precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmDynamicsErrorDetail {
    /// Full error code, including the C argument position.
    pub code: i32,
    /// Presence bits for numeric fields.
    pub set: u32,
    /// Expected integer, when present.
    pub expected: u64,
    /// Found integer, when present.
    pub found: u64,
    /// Zero-based index, when present.
    pub index: u64,
    /// Expected real value, when present.
    pub expected_value: f64,
    /// Found real value, when present.
    pub found_value: f64,
    /// Core field name as zero-terminated UTF-8.
    pub field: [c_char; 32],
    /// Core reason as zero-terminated UTF-8.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmDynamicsErrorDetail = RmDynamicsErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact boundary failure, expanded only when writing caller-owned details.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    found: Option<u64>,
    index: Option<u64>,
    expected_value: Option<f64>,
}
impl Fault {
    /// Expands this fault into a fully initialized C detail struct.
    #[must_use]
    pub fn detail(&self) -> RmDynamicsErrorDetail {
        let mut d = RmDynamicsErrorDetail {
            code: self.code,
            ..EMPTY_DETAIL
        };
        if let Some(n) = self.found {
            d.found = n;
            d.set |= RM_DYNAMICS_DETAIL_FOUND;
        }
        if let Some(n) = self.index {
            d.index = n;
            d.set |= RM_DYNAMICS_DETAIL_INDEX;
        }
        if let Some(n) = self.expected_value {
            d.expected_value = n;
            d.set |= RM_DYNAMICS_DETAIL_EXPECTED_VALUE;
        }
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(text: &str, out: &mut [c_char]) {
    let mut end = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, byte) in out.iter_mut().zip(text.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([byte]);
    }
}
/// Converts a core error without changing its C error code or core field name.
#[must_use]
pub fn fault_of<T: Float>(e: &Error<T>, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: error_code(e, inputs),
        field: "",
        reason: "",
        found: None,
        index: None,
        expected_value: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::Unstable { limit } => fault.expected_value = Some(limit.to_f64()),
        Error::NotPositiveDefinite { column } => fault.index = u64::try_from(*column).ok(),
        Error::NotConverged { sweeps } => fault.found = Some(u64::from(*sweeps)),
        _ => {}
    }
    fault
}
fn finish(result: Result<(), Fault>, detail: *mut RmDynamicsErrorDetail) -> i32 {
    let (code, value) = match result {
        Ok(()) => (0, EMPTY_DETAIL),
        Err(fault) => (fault.code, fault.detail()),
    };
    if !detail.is_null() {
        // SAFETY: the C caller supplies an aligned writable detail that overlaps no other argument.
        unsafe {
            detail.write(value);
        }
    }
    code
}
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
    RmDynamicsSdof {
        omega: s.omega,
        zeta: s.zeta,
    }
}
const ALIASES: [(&str, &str); 4] = [
    ("omega", "sys"),
    ("zeta", "sys"),
    ("u0", "init"),
    ("v0", "init"),
];
enum Fail<T> {
    Null(&'static str),
    Core(Error<T>),
}
impl<T> From<Error<T>> for Fail<T> {
    fn from(e: Error<T>) -> Self {
        Self::Core(e)
    }
}
fn at(kind: i32, name: &str, params: &[&str]) -> i32 {
    let position = params.iter().position(|p| *p == name).or_else(|| {
        ALIASES
            .iter()
            .find(|(core, _)| *core == name)
            .and_then(|(_, alias)| params.iter().position(|p| p == alias))
    });
    position
        .and_then(|p| i32::try_from(p + 1).ok())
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
fn guard<T: Float>(params: &[&str], f: impl FnOnce() -> Result<(), Fail<T>>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f));
    #[cfg(not(feature = "std"))]
    let result = Ok::<_, core::convert::Infallible>(f());
    match result {
        Ok(Ok(())) => Ok(()),
        Ok(Err(Fail::Null(name))) => Err(Fault {
            code: at(RM_DYNAMICS_NULL_POINTER, name, params),
            field: name,
            reason: "the pointer is null",
            found: None,
            index: None,
            expected_value: None,
        }),
        Ok(Err(Fail::Core(e))) => Err(fault_of(&e, params)),
        Err(_) => Err(Fault {
            code: RM_DYNAMICS_PANIC,
            field: "",
            reason: "the library had an internal error",
            found: None,
            index: None,
            expected_value: None,
        }),
    }
}
fn not_null<T, P>(p: *const P, name: &'static str) -> Result<(), Fail<T>> {
    if p.is_null() {
        Err(Fail::Null(name))
    } else {
        Ok(())
    }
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
    (sdof_in, $t:ty) => { *const RmDynamicsSdof<$t> };
    (len, $t:ty) => { usize };
    (slice, $t:ty) => { *const $t };
    (pair_in, $t:ty) => { *const [$t; 2] };
    (real_out, $t:ty) => { *mut $t };
    (slice_out, $t:ty) => { *mut $t };
    (pair_out, $t:ty) => { *mut [$t; 2] };
    (rows_out, $t:ty) => { *mut [$t; 3] };
    (quads_out, $t:ty) => { *mut [$t; 4] };
    (real, $t:ty) => { $t };
    (count, $t:ty) => { u32 };
    (pair, $t:ty) => { [$t; 2] };
    (triple, $t:ty) => { [$t; 3] };
    (five, $t:ty) => { [$t; 5] };
    (sdof, $t:ty) => { RmDynamicsSdof<$t> };
}
fn buffer<T>(factors: &[usize], name: &'static str) -> Result<usize, Fail<T>> {
    let count = factors.iter().try_fold(1_usize, |a, &b| a.checked_mul(b));
    count
        .filter(|&n| {
            n.checked_mul(size_of::<T>())
                .is_some_and(|b| isize::try_from(b).is_ok())
        })
        .ok_or(Fail::Core(Error::InvalidInput {
            name,
            reason: "the buffer size does not fit in isize",
        }))
}
macro_rules! view {
    ($p:ident) => {{
        // SAFETY: boundary checked nonnull; caller guarantees one aligned readable value.
        unsafe { &*$p }
    }};
    ($p:ident, $n:expr) => {{
        // SAFETY: boundary checked nonnull and size; caller guarantees aligned readable memory.
        unsafe { core::slice::from_raw_parts($p, $n) }
    }};
    (mut $p:ident, $n:expr) => {{
        // SAFETY: boundary checked nonnull and size; caller guarantees aligned exclusive writable memory.
        unsafe { core::slice::from_raw_parts_mut($p, $n) }
    }};
}
unsafe fn history<T: Float>(
    sys: *const RmDynamicsSdof<T>,
    p: *const T,
    n: usize,
    init: *const [T; 2],
    out: *mut [T; 3],
    f: impl FnOnce(&Sdof<T>, &[T], [T; 2], &mut [[T; 3]]) -> Result<(), Error<T>>,
) -> Result<(), Fail<T>> {
    not_null(sys, "sys")?;
    not_null(p, "p")?;
    not_null(init, "init")?;
    not_null(out, "out")?;
    buffer::<T>(&[n, 3], "n")?;
    let sys = build(view!(sys))?;
    f(&sys, view!(p, n), *view!(init), view!(mut out, n))?;
    Ok(())
}
unsafe fn newmark<T: Float>(
    sys: *const RmDynamicsSdof<T>,
    gamma: T,
    beta: T,
    dt: T,
    p: *const T,
    n: usize,
    init: *const [T; 2],
    out: *mut [T; 3],
) -> Result<(), Fail<T>> {
    // SAFETY: the export passes its caller's buffer contract through to history.
    unsafe {
        history(sys, p, n, init, out, |s, p, i, o| {
            ricemath_dynamics::newmark(s, gamma, beta, dt, p, i, o)
        })
    }
}
unsafe fn central<T: Float>(
    sys: *const RmDynamicsSdof<T>,
    dt: T,
    p: *const T,
    n: usize,
    init: *const [T; 2],
    out: *mut [T; 3],
) -> Result<(), Fail<T>> {
    // SAFETY: the export passes its caller's buffer contract through to history.
    unsafe {
        history(sys, p, n, init, out, |s, p, i, o| {
            ricemath_dynamics::central_difference(s, dt, p, i, o)
        })
    }
}
unsafe fn exact<T: Float>(
    sys: *const RmDynamicsSdof<T>,
    dt: T,
    p: *const T,
    n: usize,
    init: *const [T; 2],
    out: *mut [T; 3],
) -> Result<(), Fail<T>> {
    // SAFETY: the export passes its caller's buffer contract through to history.
    unsafe {
        history(sys, p, n, init, out, |s, p, i, o| {
            ricemath_dynamics::piecewise_exact(s, dt, p, i, o)
        })
    }
}
unsafe fn peak<T: Float>(
    sys: *const RmDynamicsSdof<T>,
    dt: T,
    p: *const T,
    n: usize,
    out: *mut T,
) -> Result<(), Fail<T>> {
    not_null(sys, "sys")?;
    not_null(p, "p")?;
    not_null(out, "out")?;
    buffer::<T>(&[n], "n")?;
    let sys = build(view!(sys))?;
    let result = ricemath_dynamics::piecewise_peak(&sys, dt, view!(p, n))?;
    // SAFETY: caller guarantees one aligned writable result, disjoint from inputs.
    unsafe {
        out.write(result);
    }
    Ok(())
}
unsafe fn spectrum<T: Float>(
    ag: *const T,
    ag_len: usize,
    dt: T,
    zeta: T,
    periods: *const T,
    periods_len: usize,
    out: *mut [T; 3],
) -> Result<(), Fail<T>> {
    not_null(ag, "ag")?;
    not_null(periods, "periods")?;
    not_null(out, "out")?;
    buffer::<T>(&[ag_len], "ag_len")?;
    buffer::<T>(&[periods_len, 3], "periods_len")?;
    ricemath_dynamics::response_spectrum(
        view!(ag, ag_len),
        dt,
        zeta,
        view!(periods, periods_len),
        view!(mut out, periods_len),
    )?;
    Ok(())
}
unsafe fn modes<T: Float>(
    k: *const T,
    m: *const T,
    n: usize,
    omega2: *mut T,
    phi: *mut T,
    work: *mut T,
) -> Result<(), Fail<T>> {
    not_null(k, "k")?;
    not_null(m, "m")?;
    not_null(omega2, "omega2")?;
    not_null(phi, "phi")?;
    not_null(work, "work")?;
    let nw = buffer::<T>(&[n, n, 3], "n")?;
    let nn = nw / 3;
    ricemath_dynamics::modes(
        view!(k, nn),
        view!(m, nn),
        n,
        view!(mut omega2, n),
        view!(mut phi, nn),
        view!(mut work, nw),
    )?;
    Ok(())
}
unsafe fn participation<T: Float>(
    m: *const T,
    n: usize,
    phi: *const T,
    iota: *const T,
    out: *mut [T; 2],
) -> Result<(), Fail<T>> {
    not_null(m, "m")?;
    not_null(phi, "phi")?;
    not_null(iota, "iota")?;
    not_null(out, "out")?;
    let nn = buffer::<T>(&[n, n], "n")?;
    let result = modal::participation(view!(m, nn), n, view!(phi, n), view!(iota, n))?;
    // SAFETY: caller guarantees one aligned writable result, disjoint from inputs.
    unsafe {
        out.write(result);
    }
    Ok(())
}
unsafe fn srss<T: Float>(r: *const T, n: usize, out: *mut T) -> Result<(), Fail<T>> {
    not_null(r, "r")?;
    not_null(out, "out")?;
    buffer::<T>(&[n], "n")?;
    let result = modal::srss(view!(r, n))?;
    // SAFETY: caller guarantees one aligned writable result, disjoint from inputs.
    unsafe {
        out.write(result);
    }
    Ok(())
}
unsafe fn cqc<T: Float>(
    r: *const T,
    r_len: usize,
    omega: *const T,
    omega_len: usize,
    zeta: T,
    out: *mut T,
) -> Result<(), Fail<T>> {
    not_null(r, "r")?;
    not_null(omega, "omega")?;
    not_null(out, "out")?;
    buffer::<T>(&[r_len], "r_len")?;
    buffer::<T>(&[omega_len], "omega_len")?;
    let result = modal::cqc(view!(r, r_len), view!(omega, omega_len), zeta)?;
    // SAFETY: caller guarantees one aligned writable result, disjoint from inputs.
    unsafe {
        out.write(result);
    }
    Ok(())
}
macro_rules! general {
    ($doc:literal, $f64:ident, $f32:ident, added::$body:ident, ($($arg:ident: $kind:ident),*)) => {
        general! { @tuple $doc, $f64, f64, added::$body, ($($arg: $kind),*) }
        general! { @tuple $doc, $f32, f32, added::$body, ($($arg: $kind),*) }
    };

    ($doc:literal, $f64:ident, $f32:ident, $body:path, ($($arg:ident: $kind:ident),*)) => {
        general! { @one $doc, $f64, f64, $body, ($($arg: $kind),*) }
        general! { @one $doc, $f32, f32, $body, ($($arg: $kind),*) }
    };
    (@one $doc:literal, $name:ident, $t:ty, $body:path, ($($arg:ident: $kind:ident),*)) => {
        #[doc = $doc]
        /// Errors leave result buffers unchanged except where stated above.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for the documented lengths, even at length zero.
        /// Inputs must be readable, outputs writable, with no concurrent conflicting access.
        /// Output buffers must not overlap any other buffer.
        /// `detail` may be null, or writable for one detail struct overlapping no other argument.
        /// Each call in progress must use its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t),)* detail: *mut RmDynamicsErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg)),*], || {
                // SAFETY: caller guarantees the documented buffer contract; body checks nulls and sizes.
                unsafe { $body($($arg),*) }
            }), detail)
        }
    };
    (@tuple $doc:literal, $name:ident, $t:ty, $body:path, ($($arg:ident: $kind:ident),*)) => {
        #[doc = $doc]
        /// Errors leave result buffers unchanged except where stated above.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for the documented lengths, even at length zero.
        /// Inputs must be readable, outputs writable, with no concurrent conflicting access.
        /// Output buffers must not overlap any other buffer.
        /// `detail` may be null, or writable for one detail struct overlapping no other argument.
        /// Each call in progress must use its own detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t),)* detail: *mut RmDynamicsErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg)),*], || {
                // SAFETY: caller guarantees the documented buffer contract; body checks nulls and sizes.
                unsafe { $body(($($arg,)*)) }
            }), detail)
        }
    };
}
general! { "Newmark: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.", rm_dynamics_newmark, rm_dynamics_newmark_f32, newmark, (sys: sdof_in, gamma: real, beta: real, dt: real, p: slice, n: len, init: pair_in, out: rows_out) }
general! { "Central difference: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.", rm_dynamics_central_difference, rm_dynamics_central_difference_f32, central, (sys: sdof_in, dt: real, p: slice, n: len, init: pair_in, out: rows_out) }
general! { "Exact steps: p has n samples; init is `[u0,v0]`; out has n rows `[u,v,a]` in sample order.", rm_dynamics_piecewise_exact, rm_dynamics_piecewise_exact_f32, exact, (sys: sdof_in, dt: real, p: slice, n: len, init: pair_in, out: rows_out) }
general! { "Peak: p has n samples in time order; out holds one peak displacement.", rm_dynamics_piecewise_peak, rm_dynamics_piecewise_peak_f32, peak, (sys: sdof_in, dt: real, p: slice, n: len, out: real_out) }
general! { "Spectrum: ag has `ag_len` time samples; periods has `periods_len` values; out has `periods_len` rows `[SD,PSV,PSA]` in period order. Earlier rows remain written if a later computed omega overflows.", rm_dynamics_response_spectrum, rm_dynamics_response_spectrum_f32, spectrum, (ag: slice, ag_len: len, dt: real, zeta: real, periods: slice, periods_len: len, out: rows_out) }
general! { "Modes: k,m are row-major n by n; omega2 holds n rising eigenvalues; phi holds n by n values, mode-major; work holds 3 n n scratch values. Work may change on `NotPositiveDefinite` or `NotConverged`.", rm_dynamics_modes, rm_dynamics_modes_f32, modes, (k: slice, m: slice, n: len, omega2: slice_out, phi: slice_out, work: slice_out) }
general! { "Participation: m is row-major n by n; phi,iota hold n components in DOF order; out is `[gamma,effective mass]`.", rm_dynamics_participation, rm_dynamics_participation_f32, participation, (m: slice, n: len, phi: slice, iota: slice, out: pair_out) }
general! { "SRSS: r holds n responses in mode order; out holds one combined response.", rm_dynamics_srss, rm_dynamics_srss_f32, srss, (r: slice, n: len, out: real_out) }
general! { "CQC: r holds `r_len` responses and omega holds `omega_len` frequencies in matching mode order; out holds one combined response.", rm_dynamics_cqc, rm_dynamics_cqc_f32, cqc, (r: slice, r_len: len, omega: slice, omega_len: len, zeta: real, out: real_out) }
/// Returns the scratch length 3 n n, or zero if that product does not fit in usize.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_modes_work_len(n: usize) -> usize {
    n.checked_mul(n)
        .and_then(|v| v.checked_mul(3))
        .map_or(0, |_| ricemath_dynamics::modes_work_len(n))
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
        /// `detail` may be null, or aligned and writable for one detail struct, overlapping
        /// no other argument. Each call in progress must use its own detail struct.
        /// A nonnull `out` must be aligned and writable for one result of its type.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: kind!($kind, $t),)* out: *mut kind!($out, $t), detail: *mut RmDynamicsErrorDetail) -> i32 {
            finish(guard(&[$(stringify!($arg),)* "out"], || {
                not_null(out, "out")?;
                let result = $path($($arg),*)?;
                // SAFETY: the caller provides writable aligned output; null was checked above.
                unsafe { out.write(result); }
                Ok(())
            }), detail)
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
        /// `detail` may be null, or aligned and writable for one detail struct, overlapping
        /// no other argument. Each call in progress must use its own detail struct.
        /// Nonnull pointers must be aligned and valid for one value of their types;
        /// `sys` must be readable and `out` writable, with no concurrent conflicting access.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(sys: *const RmDynamicsSdof<$t>, $($arg: kind!($kind, $t),)* out: *mut kind!($out, $t), detail: *mut RmDynamicsErrorDetail) -> i32 {
            finish(guard(&["sys", $(stringify!($arg),)* "out"], || {
                not_null(sys, "sys")?;
                not_null(out, "out")?;
                // SAFETY: the caller provides a readable aligned system; null was checked above.
                let sys = build(unsafe { &*sys })?;
                let result = $path(&sys, $($arg),*)?;
                // SAFETY: the caller provides writable aligned output; null was checked above.
                unsafe { out.write(result); }
                Ok(())
            }), detail)
        }
    };
}
direct! { "Returns the system from angular frequency and damping ratio.", rm_dynamics_sdof_new, rm_dynamics_sdof_new_f32, sdof_new, (omega: real, zeta: real) -> sdof }
direct! { "Returns the system from period and damping ratio.", rm_dynamics_sdof_from_period, rm_dynamics_sdof_from_period_f32, sdof_from_period, (period: real, zeta: real) -> sdof }
direct! { "Returns the system from mass, stiffness and viscous damping.", rm_dynamics_sdof_from_mass_stiffness, rm_dynamics_sdof_from_mass_stiffness_f32, sdof_from_mass_stiffness, (m: real, k: real, c: real) -> sdof }
direct! { "Returns harmonic factors [rd, phase, rv, ra, tr].", rm_dynamics_harmonic_response, rm_dynamics_harmonic_response_f32, harmonic::harmonic_response, (zeta: real, r: real) -> five }
direct! { "Returns the resonance peak `[r_peak, rd_peak]`.", rm_dynamics_resonance_peak, rm_dynamics_resonance_peak_f32, harmonic::resonance_peak, (zeta: real) -> pair }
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

mod added {
    use super::{Fail, Float, RmDynamicsSdof, buffer, build, damping, modal, not_null};

    macro_rules! adapter {
    ($name:ident, ($($arg:ident: $kind:ident),*), [$($ptr:ident),*], |$system:ident| $body:block) => {
        pub(super) unsafe fn $name<T: Float>(($($arg,)*): ($(kind!($kind, T),)*)) -> Result<(), Fail<T>> {
            $(not_null($ptr, stringify!($ptr))?;)*
            let $system = ();
            $body
        }
    };
}
    adapter! { rayleigh_damping_matrix, (a0: real, a1: real, m: slice, k: slice, n: len, c: slice_out), [m, k, c], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; damping::rayleigh_damping_matrix(a0, a1, view!(m, nn), view!(k, nn), n, view!(mut c, nn))?; Ok(()) } }
    adapter! { modal_damping_matrix, (m: slice, phi: slice, omega2: slice, zeta: slice, n: len, work: slice_out, c: slice_out), [m, phi, omega2, zeta, work, c], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; damping::modal_damping_matrix(view!(m, nn), view!(phi, nn), view!(omega2, n), view!(zeta, n), n, view!(mut work, nn), view!(mut c, nn))?; Ok(()) } }
    adapter! { modal_damping_ratios, (c: slice, phi: slice, omega2: slice, n: len, zeta: slice_out), [c, phi, omega2, zeta], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; damping::modal_damping_ratios(view!(c, nn), view!(phi, nn), view!(omega2, n), n, view!(mut zeta, n))?; Ok(()) } }
    adapter! { newmark_bilinear, (sys: sdof_in, yield_force: real, hardening: real, dt: real, p: slice, samples: len, out: quads_out), [sys, p, out], |_unit| { buffer::<T>(&[samples, 4], "samples")?; let sys = build(view!(sys))?; ricemath_dynamics::newmark::newmark_bilinear(&sys, yield_force, hardening, dt, view!(p, samples), view!(mut out, samples))?; Ok(()) } }
    adapter! { newmark_mdof, (m: slice, c: slice, k: slice, n: len, dt: real, p: slice, p_len: len, u0: slice, v0: slice, work: slice_out, out: slice_out), [m, c, k, p, u0, v0, work, out], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; let nw = ricemath_dynamics::newmark::newmark_mdof_work_len(n); buffer::<T>(&[nw], "n")?; let no = buffer::<T>(&[p_len, 3], "p_len")?; ricemath_dynamics::newmark::newmark_mdof(ricemath_dynamics::newmark::MdofMatrices { m: view!(m, nn), c: view!(c, nn), k: view!(k, nn) }, n, dt, view!(p, p_len), [view!(u0, n), view!(v0, n)], view!(mut work, nw), view!(mut out, no))?; Ok(()) } }
    adapter! { energy_history, (sys: sdof_in, dt: real, ag: slice, samples: len, out: quads_out), [sys, ag, out], |_unit| { buffer::<T>(&[samples, 4], "samples")?; let sys = build(view!(sys))?; ricemath_dynamics::piecewise::energy_history(&sys, dt, view!(ag, samples), view!(mut out, samples))?; Ok(()) } }
    adapter! { input_energy_spectrum, (ag: slice, samples: len, dt: real, zeta: real, periods: slice, periods_len: len, out: pair_out), [ag, periods, out], |_unit| { buffer::<T>(&[samples], "samples")?; buffer::<T>(&[periods_len, 2], "periods_len")?; ricemath_dynamics::piecewise::input_energy_spectrum(view!(ag, samples), dt, zeta, view!(periods, periods_len), view!(mut out, periods_len))?; Ok(()) } }
    adapter! { modal_time_history, (omega2: slice, phi: slice, n: len, gamma: slice, zeta: real, ag: slice, samples: len, dt: real, dof: len, work: rows_out, out: slice_out), [omega2, phi, gamma, ag, work, out], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; buffer::<T>(&[samples, 3], "samples")?; modal::modal_time_history(modal::ModalBasis { omega2: view!(omega2, n), phi: view!(phi, nn), n, gamma: view!(gamma, n) }, zeta, view!(ag, samples), dt, dof, view!(mut work, samples), view!(mut out, samples))?; Ok(()) } }
    adapter! { modal_force_frf, (omega2: slice, phi: slice, n: len, zeta: real, force: slice, w: real, out: pair_out), [omega2, phi, force, out], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; buffer::<T>(&[n, 2], "n")?; modal::modal_force_frf(view!(omega2, n), view!(phi, nn), n, zeta, view!(force, n), w, view!(mut out, n))?; Ok(()) } }
    adapter! { modal_ground_frf, (omega2: slice, phi: slice, n: len, gamma: slice, zeta: real, w: real, out: pair_out), [omega2, phi, gamma, out], |_unit| { let nn = buffer::<T>(&[n, n], "n")?; buffer::<T>(&[n, 2], "n")?; modal::modal_ground_frf(modal::ModalBasis { omega2: view!(omega2, n), phi: view!(phi, nn), n, gamma: view!(gamma, n) }, zeta, w, view!(mut out, n))?; Ok(()) } }
    adapter! { response_spectrum_total, (ag: slice, samples: len, dt: real, zeta: real, periods: slice, periods_len: len, work: rows_out, out: pair_out), [ag, periods, work, out], |_unit| { buffer::<T>(&[samples, 3], "samples")?; buffer::<T>(&[periods_len, 2], "periods_len")?; ricemath_dynamics::spectrum::response_spectrum_total(view!(ag, samples), dt, zeta, view!(periods, periods_len), view!(mut work, samples), view!(mut out, periods_len))?; Ok(()) } }
    adapter! { ductility_demand, (sys: sdof_in, yield_force: real, hardening: real, dt: real, ag: slice, samples: len, work: quads_out, out: real_out), [sys, ag, work, out], |_unit| { buffer::<T>(&[samples, 4], "samples")?; let sys = build(view!(sys))?; let result = ricemath_dynamics::spectrum::ductility_demand(&sys, yield_force, hardening, dt, view!(ag, samples), view!(mut work, samples))?;
    // SAFETY: caller provides one writable aligned output, checked nonnull above.
    unsafe { out.write(result); } Ok(()) } }
    adapter! { yield_strength_for_ductility, (sys: sdof_in, mu: real, hardening: real, dt: real, ag: slice, samples: len, work: quads_out, out: real_out), [sys, ag, work, out], |_unit| { buffer::<T>(&[samples, 4], "samples")?; let sys = build(view!(sys))?; let result = ricemath_dynamics::spectrum::yield_strength_for_ductility(&sys, mu, hardening, dt, view!(ag, samples), view!(mut work, samples))?;
    // SAFETY: caller provides one writable aligned output, checked nonnull above.
    unsafe { out.write(result); } Ok(()) } }
    adapter! { constant_ductility_spectrum, (ag: slice, samples: len, dt: real, zeta: real, mu: real, hardening: real, periods: slice, periods_len: len, work: quads_out, out: rows_out), [ag, periods, work, out], |_unit| { buffer::<T>(&[samples, 4], "samples")?; buffer::<T>(&[periods_len, 3], "periods_len")?; ricemath_dynamics::spectrum::constant_ductility_spectrum(view!(ag, samples), dt, zeta, mu, hardening, view!(periods, periods_len), view!(mut work, samples), view!(mut out, periods_len))?; Ok(()) } }
}
general! { "m,k,c have n n values.", rm_dynamics_rayleigh_damping_matrix, rm_dynamics_rayleigh_damping_matrix_f32, added::rayleigh_damping_matrix, (a0: real, a1: real, m: slice, k: slice, n: len, c: slice_out) }
general! { "m,phi,work,c have n n values; omega2,zeta have n.", rm_dynamics_modal_damping_matrix, rm_dynamics_modal_damping_matrix_f32, added::modal_damping_matrix, (m: slice, phi: slice, omega2: slice, zeta: slice, n: len, work: slice_out, c: slice_out) }
general! { "c,phi have n n values; omega2,zeta have n.", rm_dynamics_modal_damping_ratios, rm_dynamics_modal_damping_ratios_f32, added::modal_damping_ratios, (c: slice, phi: slice, omega2: slice, n: len, zeta: slice_out) }
general! { "p has samples values; out has samples rows `[u,v,a,plastic displacement]`.", rm_dynamics_newmark_bilinear, rm_dynamics_newmark_bilinear_f32, added::newmark_bilinear, (sys: sdof_in, yield_force: real, hardening: real, dt: real, p: slice, samples: len, out: quads_out) }
general! { "m,c,k have n n values; u0,v0 have n; p has `p_len` values (sample-major); out has 3 `p_len` values; work has `newmark_mdof_work_len(n)`. Work may change on error.", rm_dynamics_newmark_mdof, rm_dynamics_newmark_mdof_f32, added::newmark_mdof, (m: slice, c: slice, k: slice, n: len, dt: real, p: slice, p_len: len, u0: slice, v0: slice, work: slice_out, out: slice_out) }
general! { "ag has samples values; out has samples rows `[kinetic,strain,damping,input]`.", rm_dynamics_energy_history, rm_dynamics_energy_history_f32, added::energy_history, (sys: sdof_in, dt: real, ag: slice, samples: len, out: quads_out) }
general! { "ag has samples values; periods has `periods_len` values; out has `periods_len` pairs. Earlier rows may change on error.", rm_dynamics_input_energy_spectrum, rm_dynamics_input_energy_spectrum_f32, added::input_energy_spectrum, (ag: slice, samples: len, dt: real, zeta: real, periods: slice, periods_len: len, out: pair_out) }
general! { "omega2,gamma have n values; phi has n n; ag,out have samples; work has samples triples. Work may change on error.", rm_dynamics_modal_time_history, rm_dynamics_modal_time_history_f32, added::modal_time_history, (omega2: slice, phi: slice, n: len, gamma: slice, zeta: real, ag: slice, samples: len, dt: real, dof: len, work: rows_out, out: slice_out) }
general! { "omega2,force have n values; phi has n n; out has n `[real,imaginary]` pairs.", rm_dynamics_modal_force_frf, rm_dynamics_modal_force_frf_f32, added::modal_force_frf, (omega2: slice, phi: slice, n: len, zeta: real, force: slice, w: real, out: pair_out) }
general! { "omega2,gamma have n values; phi has n n; out has n `[real,imaginary]` pairs.", rm_dynamics_modal_ground_frf, rm_dynamics_modal_ground_frf_f32, added::modal_ground_frf, (omega2: slice, phi: slice, n: len, gamma: slice, zeta: real, w: real, out: pair_out) }
general! { "ag has samples values; periods has `periods_len` values; work has samples triples; out has `periods_len` `[SD,total acceleration]` pairs. Work and earlier rows may change on error.", rm_dynamics_response_spectrum_total, rm_dynamics_response_spectrum_total_f32, added::response_spectrum_total, (ag: slice, samples: len, dt: real, zeta: real, periods: slice, periods_len: len, work: rows_out, out: pair_out) }
general! { "ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.", rm_dynamics_ductility_demand, rm_dynamics_ductility_demand_f32, added::ductility_demand, (sys: sdof_in, yield_force: real, hardening: real, dt: real, ag: slice, samples: len, work: quads_out, out: real_out) }
general! { "ag has samples values; work has samples quadruples; out holds one scalar. Work may change on error.", rm_dynamics_yield_strength_for_ductility, rm_dynamics_yield_strength_for_ductility_f32, added::yield_strength_for_ductility, (sys: sdof_in, mu: real, hardening: real, dt: real, ag: slice, samples: len, work: quads_out, out: real_out) }
general! { "ag has samples values; periods has `periods_len`; work has samples quadruples; out has `periods_len` `[yield force,SD,ductility]` triples. Work and earlier rows may change on error.", rm_dynamics_constant_ductility_spectrum, rm_dynamics_constant_ductility_spectrum_f32, added::constant_ductility_spectrum, (ag: slice, samples: len, dt: real, zeta: real, mu: real, hardening: real, periods: slice, periods_len: len, work: quads_out, out: rows_out) }
system! { "Returns `half_sine_pulse_response` `[u,v]`.", rm_dynamics_half_sine_pulse_response, rm_dynamics_half_sine_pulse_response_f32, pulse::half_sine_pulse_response, (td: real, t: real) -> pair }
system! { "Returns `triangular_pulse_response` `[u,v]`.", rm_dynamics_triangular_pulse_response, rm_dynamics_triangular_pulse_response_f32, pulse::triangular_pulse_response, (td: real, t: real) -> pair }
/// Returns the MDOF scratch length, or `usize::MAX` if the size overflows.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_newmark_mdof_work_len(n: usize) -> usize {
    ricemath_dynamics::newmark::newmark_mdof_work_len(n)
}
#[rustfmt::skip]
mod number_forms;
mod number_forms_support;
pub use number_forms::*;
pub use number_forms_support::RmRatio;

mod uncertain;
pub use uncertain::*;
/// Returns the kind from a full error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns the static kind name from a full error code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_error_kind_name(code: i32) -> *const c_char {
    match rm_dynamics_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"unstable",
        3 => c"not_positive_definite",
        4 => c"not_converged",
        5 => c"null_pointer",
        6 => c"panic",
        7 => c"unknown_error",
        8 => c"bad_std_dev",
        9 => c"bad_correlation",
        10 => c"unavailable",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the static library version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    macro_rules! call {
        ($e:expr) => {{
            // SAFETY: test pointers refer to live aligned values, valid static texts, or checked nulls.
            unsafe { $e }
        }};
    }
    macro_rules! bits {
        (rows, $v:expr) => {
            $v.map(|r| r.map(|x| x.to_bits()))
        };
        (real, $v:expr) => {
            [$v.to_bits()]
        };
        (array, $v:expr) => {
            $v.map(|x| x.to_bits())
        };
        (sdof, $v:expr) => {{
            let s = $v;
            [s.omega.to_bits(), s.zeta.to_bits()]
        }};
    }
    macro_rules! check {
        ($f:ident, ($($a:expr),*), $expected:expr, $marker:expr, $kind:ident) => {{
            let mut out = $marker;
            assert_eq!(call!($f($($a,)* &raw mut out, core::ptr::null_mut())), 0);
            assert_eq!(bits!($kind, out), bits!($kind, $expected));
        }};
        ($f:ident, ($($a:expr),*), $code:literal, $marker:expr) => {{
            let marker = $marker;
            let mut out = marker;
            assert_eq!(call!($f($($a,)* &raw mut out, core::ptr::null_mut())), $code);
            assert_eq!(out, marker);
        }};
    }
    macro_rules! precision {
        ($module:ident, $t:ty, $new:ident, $period:ident, $mass:ident, $harmonic:ident, $peak:ident, $coeff:ident, $ratio:ident, $decay:ident, $half:ident, $cqc:ident, $sp:ident, $dw:ident, $free:ident, $step:ident, $rect:ident, $ramp:ident) => {
            mod $module {
                use super::*;
                const S: RmDynamicsSdof<$t> = RmDynamicsSdof { omega: 6.25, zeta: 0.05 };
                #[test]
                fn bits_match_core() {
                    let sys = build(&S).unwrap();
                    let marker = RmDynamicsSdof { omega: 99.0, zeta: 99.0 };
                    check! { $new, (6.25, 0.05), sdof_of(&Sdof::<$t>::new(6.25, 0.05).unwrap()), marker, sdof }
                    check! { $period, (0.5, 0.05), sdof_of(&Sdof::<$t>::from_period(0.5, 0.05).unwrap()), marker, sdof }
                    check! { $mass, (2.0, 800.0, 4.0), sdof_of(&Sdof::<$t>::from_mass_stiffness(2.0, 800.0, 4.0).unwrap()), marker, sdof }
                    check! { $harmonic, (0.05, 0.9), harmonic::harmonic_response::<$t>(0.05, 0.9).unwrap(), [99.0; 5], array }
                    check! { $peak, (0.05), harmonic::resonance_peak::<$t>(0.05).unwrap(), [99.0; 2], array }
                    check! { $coeff, (2.0, 6.0, 0.05, 0.03), damping::rayleigh_coefficients::<$t>(2.0, 6.0, 0.05, 0.03).unwrap(), [99.0; 2], array }
                    check! { $ratio, (0.1, 0.02, 3.0), damping::rayleigh_ratio::<$t>(0.1, 0.02, 3.0).unwrap(), 99.0, real }
                    check! { $decay, (1.0, 0.5, 1), damping::zeta_from_decay::<$t>(1.0, 0.5, 1).unwrap(), 99.0, real }
                    check! { $half, (0.9, 1.1), damping::zeta_from_half_power::<$t>(0.9, 1.1).unwrap(), 99.0, real }
                    check! { $cqc, (0.8, 0.05), modal::cqc_correlation::<$t>(0.8, 0.05).unwrap(), 99.0, real }
                    check! { $sp, (&S), sys.period(), 99.0, real }
                    check! { $dw, (&S), sys.damped_omega(), 99.0, real }
                    check! { $free, (&S, 1.0, 0.0, 0.5), free_response(&sys, 1.0, 0.0, 0.5).unwrap(), [99.0; 3], array }
                    check! { $step, (&S, 0.5), pulse::step_response(&sys, 0.5).unwrap(), [99.0; 2], array }
                    check! { $rect, (&S, 0.25, 0.6), pulse::rectangular_pulse_response(&sys, 0.25, 0.6).unwrap(), [99.0; 2], array }
                    check! { $ramp, (&S, 0.25, 0.6), pulse::ramp_step_response(&sys, 0.25, 0.6).unwrap(), [99.0; 2], array }
                }
                #[test]
                fn codes_preserve_output() {
                    let marker = RmDynamicsSdof { omega: 99.0, zeta: 99.0 };
                    let bad_omega = RmDynamicsSdof { omega: 0.0, ..S };
                    let bad_zeta = RmDynamicsSdof { zeta: -1.0, ..S };
                    check! { $new, (-1.0, 0.05), 257, marker }
                    check! { $new, (2.0, -0.1), 513, marker }
                    check! { $period, (0.0, 0.05), 257, marker }
                    check! { $period, (<$t>::from_bits(1), 0.05), 1, marker }
                    check! { $mass, (1.0, 1.0, -1.0), 769, marker }
                    check! { $free, (&bad_omega, 1.0, 0.0, 0.5), 257, [99.0; 3] }
                    check! { $free, (&bad_zeta, 1.0, 0.0, 0.5), 257, [99.0; 3] }
                    check! { $free, (&S, <$t>::NAN, 0.0, 0.5), 513, [99.0; 3] }
                    check! { $free, (&S, 1.0, 0.0, -1.0), 1025, [99.0; 3] }
                    check! { $sp, (&bad_omega), 257, 99.0 }
                    check! { $harmonic, (0.0, 1.0), 513, [99.0; 5] }
                    check! { $harmonic, (-1.0, 1.0), 257, [99.0; 5] }
                    check! { $peak, (0.0), 257, [99.0; 2] }
                    check! { $rect, (&S, 0.0, 1.0), 513, [99.0; 2] }
                    check! { $coeff, (1.0, 1.0, 0.05, 0.05), 513, [99.0; 2] }
                    check! { $decay, (1.0, 0.5, 0), 769, 99.0 }
                    check! { $half, (1.0, 1.0), 513, 99.0 }
                    check! { $cqc, (0.0, 0.05), 257, 99.0 }
                }
                #[test]
                fn null_precedence() {
                    let bad = RmDynamicsSdof { omega: 0.0, ..S };
                    check! { $free, (core::ptr::null(), 1.0, 0.0, 0.5), 261, [99.0; 3] }
                    assert_eq!(call!($free(core::ptr::null(), 1.0, 0.0, 0.5, core::ptr::null_mut(), core::ptr::null_mut())), 261);
                    assert_eq!(call!($free(&S, 1.0, 0.0, 0.5, core::ptr::null_mut(), core::ptr::null_mut())), 1285);
                    assert_eq!(call!($free(&bad, 1.0, 0.0, 0.5, core::ptr::null_mut(), core::ptr::null_mut())), 1285);
                    assert_eq!(call!($new(2.0, 0.05, core::ptr::null_mut(), core::ptr::null_mut())), 773);
                    assert_eq!(call!($sp(&S, core::ptr::null_mut(), core::ptr::null_mut())), 517);
                }
            }
        };
    }
    precision! { double, f64, rm_dynamics_sdof_new, rm_dynamics_sdof_from_period, rm_dynamics_sdof_from_mass_stiffness, rm_dynamics_harmonic_response, rm_dynamics_resonance_peak, rm_dynamics_rayleigh_coefficients, rm_dynamics_rayleigh_ratio, rm_dynamics_zeta_from_decay, rm_dynamics_zeta_from_half_power, rm_dynamics_cqc_correlation, rm_dynamics_sdof_period, rm_dynamics_sdof_damped_omega, rm_dynamics_free_response, rm_dynamics_step_response, rm_dynamics_rectangular_pulse_response, rm_dynamics_ramp_step_response }
    precision! { single, f32, rm_dynamics_sdof_new_f32, rm_dynamics_sdof_from_period_f32, rm_dynamics_sdof_from_mass_stiffness_f32, rm_dynamics_harmonic_response_f32, rm_dynamics_resonance_peak_f32, rm_dynamics_rayleigh_coefficients_f32, rm_dynamics_rayleigh_ratio_f32, rm_dynamics_zeta_from_decay_f32, rm_dynamics_zeta_from_half_power_f32, rm_dynamics_cqc_correlation_f32, rm_dynamics_sdof_period_f32, rm_dynamics_sdof_damped_omega_f32, rm_dynamics_free_response_f32, rm_dynamics_step_response_f32, rm_dynamics_rectangular_pulse_response_f32, rm_dynamics_ramp_step_response_f32 }
    #[test]
    fn layout_and_error_texts() {
        assert_eq!(size_of::<RmDynamicsSdof<f64>>(), 16);
        assert_eq!(core::mem::offset_of!(RmDynamicsSdof<f64>, zeta), 8);
        assert_eq!(size_of::<RmDynamicsSdof<f32>>(), 8);
        assert_eq!(core::mem::offset_of!(RmDynamicsSdof<f32>, zeta), 4);
        assert_eq!(error_code(&Error::Unstable { limit: 0.5_f64 }, &[]), 2);
        assert_eq!(
            error_code(&Error::<f32>::NotPositiveDefinite { column: 1 }, &[]),
            3
        );
        assert_eq!(
            error_code(&Error::<f64>::NotConverged { sweeps: 10 }, &[]),
            4
        );
        assert_eq!(rm_dynamics_error_kind(1285), 5);
        macro_rules! text {
            ($pointer:expr, $text:expr) => {
                assert_eq!(
                    call!(core::ffi::CStr::from_ptr($pointer)).to_str().unwrap(),
                    $text
                );
            };
        }
        text! { rm_dynamics_error_kind_name(0), "ok" }
        text! { rm_dynamics_error_kind_name(1), "invalid_input" }
        text! { rm_dynamics_error_kind_name(2), "unstable" }
        text! { rm_dynamics_error_kind_name(3), "not_positive_definite" }
        text! { rm_dynamics_error_kind_name(4), "not_converged" }
        text! { rm_dynamics_error_kind_name(5), "null_pointer" }
        text! { rm_dynamics_error_kind_name(6), "panic" }
        text! { rm_dynamics_error_kind_name(7), "unknown_error" }
        text! { rm_dynamics_error_kind_name(1285), "null_pointer" }
        text! { rm_dynamics_error_kind_name(99), "unknown" }
        text! { rm_dynamics_version(), ricemath_dynamics::VERSION }
    }
    fn dirty_detail() -> RmDynamicsErrorDetail {
        RmDynamicsErrorDetail {
            code: 99,
            set: 31,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 99.0,
            found_value: 99.0,
            field: [99; 32],
            reason: [99; 128],
        }
    }
    fn check_text<const N: usize>(text: [c_char; N], expected: &str) {
        let bytes = text.map(|c| {
            let [b] = c.to_ne_bytes();
            b
        });
        let end = bytes.iter().position(|b| *b == 0).unwrap();
        assert_eq!(
            core::str::from_utf8(bytes.get(..end).unwrap()).unwrap(),
            expected
        );
        assert!(bytes.iter().skip(end).all(|b| *b == 0));
    }
    #[test]
    fn detail_layout() {
        use core::mem::offset_of;
        assert_eq!(size_of::<RmDynamicsErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmDynamicsErrorDetail, code),
                offset_of!(RmDynamicsErrorDetail, set),
                offset_of!(RmDynamicsErrorDetail, expected),
                offset_of!(RmDynamicsErrorDetail, found),
                offset_of!(RmDynamicsErrorDetail, index),
                offset_of!(RmDynamicsErrorDetail, expected_value),
                offset_of!(RmDynamicsErrorDetail, found_value),
                offset_of!(RmDynamicsErrorDetail, field),
                offset_of!(RmDynamicsErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }
    macro_rules! failed {
        ($f:ident, ($($arg:expr),*), $marker:expr, $code:expr, $field:expr, $reason:expr) => {{
            let mut detail = dirty_detail();
            let marker = $marker;
            let mut out = marker;
            assert_eq!(call!($f($($arg,)* &raw mut out, &raw mut detail)), $code);
            assert_eq!(out, marker);
            assert_eq!(detail, RmDynamicsErrorDetail { code: $code,
                field: detail.field, reason: detail.reason, ..EMPTY_DETAIL });
            check_text(detail.field, $field);
            check_text(detail.reason, $reason);
            assert_eq!(call!($f($($arg,)* &raw mut out, core::ptr::null_mut())), $code);
            assert_eq!(out, marker);
        }};
    }
    macro_rules! detail_precision {
        ($test:ident, $t:ty, $new:ident, $free:ident, $decay:ident) => {
            #[test]
            fn $test() {
                let sys = RmDynamicsSdof {
                    omega: 2.0,
                    zeta: 0.05,
                };
                let bad = RmDynamicsSdof { omega: 0.0, ..sys };
                failed! { $new, (-1.0, 0.05), RmDynamicsSdof::<$t> { omega: 99.0, zeta: 99.0 },
                257, "omega", "must be finite and greater than 0" }
                failed! { $free, (&bad, 1.0, 0.0, 0.5), [99.0; 3],
                257, "omega", "must be finite and greater than 0" }
                failed! { $free, (&sys, 1.0, 0.0, -1.0), [99.0; 3],
                1025, "t", "must be finite and not negative" }
                failed! { $decay, (1.0, 0.5, 0), 99.0, 769, "cycles", "must be at least 1" }
                failed! { $free, (core::ptr::null(), 1.0, 0.0, 0.5), [99.0; 3],
                261, "sys", "the pointer is null" }
                let mut detail = dirty_detail();
                let mut out = [99.0; 3];
                assert_eq!(
                    call!($free(&sys, 1.0, 0.0, -1.0, &raw mut out, &raw mut detail)),
                    1025
                );
                assert_eq!(
                    call!($free(&sys, 1.0, 0.0, 0.5, &raw mut out, &raw mut detail)),
                    0
                );
                assert_eq!(detail, EMPTY_DETAIL);
            }
        };
    }
    detail_precision! { details_double, f64, rm_dynamics_sdof_new, rm_dynamics_free_response, rm_dynamics_zeta_from_decay }
    detail_precision! { details_single, f32, rm_dynamics_sdof_new_f32, rm_dynamics_free_response_f32, rm_dynamics_zeta_from_decay_f32 }
    fn numeric_details<T: Float>() {
        let inputs = ["sys", "dt", "p", "n", "init", "out"];
        macro_rules! numeric {
            ($error:expr, $code:expr, $bit:expr, $field:ident, $value:expr) => {
                assert_eq!(
                    fault_of(&$error, &inputs).detail(),
                    RmDynamicsErrorDetail {
                        code: $code,
                        set: $bit,
                        $field: $value,
                        ..EMPTY_DETAIL
                    }
                );
            };
        }
        numeric! { Error::Unstable { limit: T::HALF }, 2, RM_DYNAMICS_DETAIL_EXPECTED_VALUE, expected_value, 0.5 }
        numeric! { Error::<T>::NotPositiveDefinite { column: 1 }, 3, RM_DYNAMICS_DETAIL_INDEX, index, 1 }
        numeric! { Error::<T>::NotPositiveDefinite { column: 0 }, 3, RM_DYNAMICS_DETAIL_INDEX, index, 0 }
        numeric! { Error::<T>::NotConverged { sweeps: 30 }, 4, RM_DYNAMICS_DETAIL_FOUND, found, 30 }
        let d = fault_of(
            &Error::<T>::InvalidInput {
                name: "zeta",
                reason: "bad",
            },
            &inputs,
        )
        .detail();
        assert_eq!(d.code, 257);
        check_text(d.field, "zeta");
        check_text(d.reason, "bad");
    }
    #[test]
    fn core_details() {
        numeric_details::<f64>();
        numeric_details::<f32>();
    }
    #[test]
    fn detail_text_boundaries() {
        for (text, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let d = fault_of(
                &Error::<f64>::InvalidInput {
                    name: text,
                    reason: text,
                },
                &[],
            )
            .detail();
            check_text(d.field, expected);
            check_text(d.reason, text);
        }
        let prefix = concat!(
            "123456789012345678901234567890123456789012345678901234567890123",
            "123456789012345678901234567890123456789012345678901234567890123"
        );
        let mut text = [b'x'; 128];
        for (dst, src) in text.iter_mut().zip(prefix.bytes().chain("é".bytes())) {
            *dst = src;
        }
        let mut out = [0; 128];
        copy_text(core::str::from_utf8(&text).unwrap(), &mut out);
        check_text(out, prefix);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut d = dirty_detail();
        let result = guard::<f64>(&[], || panic!("test panic"));
        assert_eq!(finish(result, &raw mut d), 6);
        assert_eq!(d.code, 6);
        check_text(d.field, "");
        check_text(d.reason, "the library had an internal error");
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_thread_details() {
        std::thread::scope(|scope| {
            macro_rules! spawn {
                ($f:ident, ($($arg:expr),*), $marker:expr, $code:expr) => {
                    scope.spawn(move || {
                        let mut d = dirty_detail();
                        let mut out = $marker;
                        assert_eq!(call!($f($($arg,)* &raw mut out, &raw mut d)), $code);
                        d
                    })
                };
            }
            let sys = RmDynamicsSdof {
                omega: 2.0,
                zeta: 0.05,
            };
            let a = spawn!(rm_dynamics_sdof_new, (-1.0, 0.05), sys, 257);
            let b = spawn! { rm_dynamics_sdof_new_f32, (2.0, -1.0),
            RmDynamicsSdof { omega: 99.0, zeta: 99.0 }, 513 };
            let c = spawn! { rm_dynamics_zeta_from_decay, (1.0, 0.5, 0), 99.0, 769 };
            let d = spawn! { rm_dynamics_free_response_f32,
            (core::ptr::null(), 1.0, 0.0, 0.5), [99.0; 3], 261 };
            for (result, code, field) in [
                (a.join(), 257, "omega"),
                (b.join(), 513, "zeta"),
                (c.join(), 769, "cycles"),
                (d.join(), 261, "sys"),
            ] {
                let detail = result.unwrap();
                assert_eq!(detail.code, code);
                check_text(detail.field, field);
            }
        });
    }
    macro_rules! slice_check {
        ($f:ident, ($($arg:expr),*), $marker:expr, $expected:expr, $kind:ident) => {{
            let mut out = $marker;
            assert_eq!(call!($f($($arg,)* out.as_mut_ptr(), core::ptr::null_mut())), 0);
            assert_eq!(bits!($kind, out), bits!($kind, $expected));
        }};
        ($f:ident, ($($arg:expr),*), $marker:expr, $code:literal) => {{
            let mut out = $marker;
            assert_eq!(call!($f($($arg,)* out.as_mut_ptr(), core::ptr::null_mut())), $code);
            assert_eq!(out, $marker);
        }};
    }
    macro_rules! slices_precision {
        ($module:ident, $t:ty, $new:ident, $central:ident, $exact:ident, $peak:ident, $spectrum:ident, $modes:ident, $part:ident, $srss:ident, $cqc:ident) => {
            mod $module {
                use super::*;
                const S: RmDynamicsSdof<$t> = RmDynamicsSdof { omega: 6.25, zeta: 0.05 };
                const L: [$t; 8] = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0];
                const K: [$t; 4] = [2.0, -1.0, -1.0, 1.0];
                const M: [$t; 4] = [1.0, 0.0, 0.0, 1.0];
                #[test]
                fn slice_bits_match_core() {
                    let sys = build(&S).unwrap();
                    let mut expected = [[0.0; 3]; 8];
                    ricemath_dynamics::newmark(&sys, 0.5, 0.25, 0.01, &L, [0.1, 0.0], &mut expected).unwrap();
                    slice_check! { $new, (&S, 0.5, 0.25, 0.01, L.as_ptr(), 8, &[0.1, 0.0]), [[99.0; 3]; 8], expected, rows }
                    ricemath_dynamics::central_difference(&sys, 0.01, &L, [0.1, 0.0], &mut expected).unwrap();
                    slice_check! { $central, (&S, 0.01, L.as_ptr(), 8, &[0.1, 0.0]), [[99.0; 3]; 8], expected, rows }
                    ricemath_dynamics::piecewise_exact(&sys, 0.01, &L, [0.1, 0.0], &mut expected).unwrap();
                    slice_check! { $exact, (&S, 0.01, L.as_ptr(), 8, &[0.1, 0.0]), [[99.0; 3]; 8], expected, rows }
                    check! { $peak, (&S, 0.01, L.as_ptr(), 8), ricemath_dynamics::piecewise_peak(&sys, 0.01, &L).unwrap(), 99.0, real }
                    let periods = [0.1, 0.5];
                    let mut spectrum = [[0.0; 3]; 2];
                    ricemath_dynamics::response_spectrum(&L, 0.01, 0.05, &periods, &mut spectrum).unwrap();
                    slice_check! { $spectrum, (L.as_ptr(), 8, 0.01, 0.05, periods.as_ptr(), 2), [[99.0; 3]; 2], spectrum, rows }
                    check! { $part, ([2.0, 0.0, 0.0, 1.0].as_ptr(), 2, [0.5, 0.5].as_ptr(), [1.0, 1.0].as_ptr()), modal::participation::<$t>(&[2.0, 0.0, 0.0, 1.0], 2, &[0.5, 0.5], &[1.0, 1.0]).unwrap(), [99.0; 2], array }
                    check! { $srss, ([3.0, 4.0].as_ptr(), 2), modal::srss::<$t>(&[3.0, 4.0]).unwrap(), 99.0, real }
                    check! { $cqc, ([1.0, 0.5].as_ptr(), 2, [1.0, 2.0].as_ptr(), 2, 0.05), modal::cqc::<$t>(&[1.0, 0.5], &[1.0, 2.0], 0.05).unwrap(), 99.0, real }
                    let (mut e, mut phi, mut work) = ([99.0; 2], [99.0; 4], [0.0; 12]);
                    let (mut ce, mut cp, mut cw) = (e, phi, work);
                    ricemath_dynamics::modes(&K, &M, 2, &mut ce, &mut cp, &mut cw).unwrap();
                    assert_eq!(call!($modes(K.as_ptr(), M.as_ptr(), 2, e.as_mut_ptr(), phi.as_mut_ptr(), work.as_mut_ptr(), core::ptr::null_mut())), 0);
                    assert_eq!(e.map(<$t>::to_bits), ce.map(<$t>::to_bits));
                    assert_eq!(phi.map(<$t>::to_bits), cp.map(<$t>::to_bits));
                }
                #[test]
                fn slice_codes_and_nulls() {
                    let bad = RmDynamicsSdof { zeta: -1.0, ..S };
                    let unstable = RmDynamicsSdof { omega: 400.0, ..S };
                    slice_check! { $new, (&S, -1.0, 0.25, 0.01, L.as_ptr(), 8, &[0.1, 0.0]), [[99.0; 3]; 8], 513 }
                    slice_check! { $new, (&S, 0.5, 0.25, 0.01, L.as_ptr(), 0, &[0.1, 0.0]), [[99.0; 3]; 8], 1281 }
                    slice_check! { $new, (&S, 0.5, 0.25, 0.01, L.as_ptr(), 8, &[<$t>::NAN, 0.0]), [[99.0; 3]; 8], 1793 }
                    slice_check! { $new, (&bad, 0.5, 0.25, 0.01, L.as_ptr(), 8, &[0.1, 0.0]), [[99.0; 3]; 8], 257 }
                    slice_check! { $central, (&unstable, 0.01, L.as_ptr(), 8, &[0.1, 0.0]), [[99.0; 3]; 8], 2 }
                    slice_check! { $central, (&S, 0.01, L.as_ptr(), 8, &[0.0, <$t>::INFINITY]), [[99.0; 3]; 8], 1281 }
                    check! { $peak, (&S, 0.01, L.as_ptr(), 0), 769, 99.0 }
                    slice_check! { $spectrum, (L.as_ptr(), 8, 0.01, -1.0, [0.1].as_ptr(), 1), [[99.0; 3]; 1], 1025 }
                    slice_check! { $spectrum, (L.as_ptr(), 8, 0.01, 0.05, [0.0].as_ptr(), 1), [[99.0; 3]; 1], 1281 }
                    slice_check! { $spectrum, (L.as_ptr(), 8, 0.01, 0.05, [<$t>::from_bits(1)].as_ptr(), 1), [[99.0; 3]; 1], 1 }
                    check! { $part, (M.as_ptr(), 0, L.as_ptr(), L.as_ptr()), 513, [99.0; 2] }
                    check! { $part, (M.as_ptr(), 2, [0.0, 0.0].as_ptr(), L.as_ptr()), 769, [99.0; 2] }
                    check! { $srss, (L.as_ptr(), 0), 257, 99.0 }
                    check! { $srss, (L.as_ptr(), usize::MAX), 513, 99.0 }
                    check! { $cqc, (L.as_ptr(), 2, L.as_ptr(), 1, 0.05), 769, 99.0 }
                    slice_check! { $new, (core::ptr::null(), 0.5, 0.25, 0.01, L.as_ptr(), 8, &[0.0, 0.0]), [[99.0; 3]; 8], 261 }
                    for n in [0, 8] {
                        slice_check! { $new, (&S, 0.5, 0.25, 0.01, core::ptr::null(), n, &[0.0, 0.0]), [[99.0; 3]; 8], 1285 }
                    }
                    slice_check! { $new, (&S, 0.5, 0.25, 0.01, L.as_ptr(), 8, core::ptr::null()), [[99.0; 3]; 8], 1797 }
                    assert_eq!(call!($new(&S, 0.5, 0.25, 0.01, L.as_ptr(), 8, &[0.0, 0.0], core::ptr::null_mut(), core::ptr::null_mut())), 2053);
                    slice_check! { $spectrum, (L.as_ptr(), 8, 0.01, 0.05, core::ptr::null(), 1), [[99.0; 3]; 1], 1285 }
                    check! { $srss, (core::ptr::null(), 0), 261, 99.0 }
                    assert_eq!(call!($srss(core::ptr::null(), 0, core::ptr::null_mut(), core::ptr::null_mut())), 261);
                    let mut d = dirty_detail();
                    let mut out = [[99.0; 3]; 2];
                    assert_eq!(call!($spectrum(L.as_ptr(), usize::MAX, 0.01, 0.05, L.as_ptr(), usize::MAX, out.as_mut_ptr(), &raw mut d)), 513);
                    check_text(d.field, "ag_len");
                    check_text(d.reason, "the buffer size does not fit in isize");
                    assert_eq!(call!($spectrum(L.as_ptr(), 8, 0.01, 0.05, L.as_ptr(), usize::MAX, out.as_mut_ptr(), &raw mut d)), 1537);
                    check_text(d.field, "periods_len");
                    assert_eq!(out, [[99.0; 3]; 2]);
                    let mut expected = [[0.0; 3]; 1];
                    ricemath_dynamics::response_spectrum(&L, 0.01, 0.05, &[0.1], &mut expected).unwrap();
                    assert_eq!(call!($spectrum(L.as_ptr(), 8, 0.01, 0.05, [0.1, <$t>::from_bits(1)].as_ptr(), 2, out.as_mut_ptr(), &raw mut d)), 1);
                    assert_eq!(out[0].map(<$t>::to_bits), expected[0].map(<$t>::to_bits));
                    assert_eq!(out[1], [99.0; 3]);
                }
                #[test]
                fn slice_error_details() {
                    let mut d = dirty_detail();
                    let mut out = [[99.0; 3]; 8];
                    let sys = RmDynamicsSdof { omega: 400.0, ..S };
                    assert_eq!(call!($central(&sys, 0.01, L.as_ptr(), 8, &[0.0, 0.0], out.as_mut_ptr(), &raw mut d)), 2);
                    assert_eq!(d, RmDynamicsErrorDetail { code: 2, set: RM_DYNAMICS_DETAIL_EXPECTED_VALUE, expected_value: (<$t>::from_f64(2.0) / 400.0).to_f64(), ..EMPTY_DETAIL });
                    assert_eq!(out, [[99.0; 3]; 8]);
                    assert_eq!(call!($new(&S, 0.5, 0.25, 0.01, L.as_ptr(), 8, &[<$t>::NAN, 0.0], out.as_mut_ptr(), &raw mut d)), 1793);
                    assert_eq!(d.set, 0);
                    check_text(d.field, "u0");
                    check_text(d.reason, "must be finite");
                    assert_eq!(out, [[99.0; 3]; 8]);
                    let (mut e, mut phi, mut work) = ([99.0; 2], [99.0; 4], [0.0; 12]);
                    for (n, m, code) in [(2, [1.0, 2.0, 2.0, 1.0], 3), (0, M, 769), (usize::MAX / 2, M, 769)] {
                        assert_eq!(call!($modes(K.as_ptr(), m.as_ptr(), n, e.as_mut_ptr(), phi.as_mut_ptr(), work.as_mut_ptr(), &raw mut d)), code);
                        if code == 3 { assert_eq!(d, RmDynamicsErrorDetail { code: 3, set: RM_DYNAMICS_DETAIL_INDEX, index: 1, ..EMPTY_DETAIL }); }
                        assert_eq!(call!($modes(K.as_ptr(), m.as_ptr(), n, e.as_mut_ptr(), phi.as_mut_ptr(), work.as_mut_ptr(), core::ptr::null_mut())), code);
                        assert_eq!(e, [99.0; 2]);
                        assert_eq!(phi, [99.0; 4]);
                    }
                    assert_eq!(call!($modes(K.as_ptr(), M.as_ptr(), 2, e.as_mut_ptr(), phi.as_mut_ptr(), core::ptr::null_mut(), &raw mut d)), 1541);
                }
            }
        };
    }
    slices_precision! { slices_double, f64, rm_dynamics_newmark, rm_dynamics_central_difference, rm_dynamics_piecewise_exact, rm_dynamics_piecewise_peak, rm_dynamics_response_spectrum, rm_dynamics_modes, rm_dynamics_participation, rm_dynamics_srss, rm_dynamics_cqc }
    slices_precision! { slices_single, f32, rm_dynamics_newmark_f32, rm_dynamics_central_difference_f32, rm_dynamics_piecewise_exact_f32, rm_dynamics_piecewise_peak_f32, rm_dynamics_response_spectrum_f32, rm_dynamics_modes_f32, rm_dynamics_participation_f32, rm_dynamics_srss_f32, rm_dynamics_cqc_f32 }
    #[test]
    fn checked_modes_work_length() {
        assert_eq!(rm_dynamics_modes_work_len(3), 27);
        assert_eq!(rm_dynamics_modes_work_len(usize::MAX), 0);
    }
}
