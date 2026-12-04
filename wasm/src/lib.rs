//! WebAssembly module with a plain C ABI: one numbered call for f64 and one for f32, no import.
//! `call` has no formula of its own: it reads the argument list and calls the core function.
use core::ffi::CStr;
use ricemath_dynamics::modal::{self, ModalBasis};
use ricemath_dynamics::newmark::{self, MdofMatrices};
use ricemath_dynamics::{Error, Float, Sdof, damping, harmonic, modes, piecewise, pulse, spectrum};
use ricemath_dynamics::{central_difference, free_response};
use ricemath_dynamics_capi::{RmDynamicsErrorDetail, fault_of};
use core::cell::RefCell;

/// Status of a call that the module itself refused.
pub const RM_DYNAMICS_WASM_BAD_CALL: i32 = 100;
/// Largest value count of one list.
pub const LIMIT: usize = 16_777_216;
/// Names of the functions: the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 38] = [
    c"free_response", c"central_difference", c"rayleigh_coefficients", c"rayleigh_ratio",
    c"zeta_from_decay", c"zeta_from_half_power", c"rayleigh_damping_matrix",
    c"modal_damping_matrix", c"modal_damping_ratios", c"harmonic_response", c"resonance_peak",
    c"modes_work_len", c"modes", c"newmark", c"newmark_bilinear", c"newmark_mdof_work_len",
    c"newmark_mdof", c"piecewise_exact", c"piecewise_peak", c"energy_history",
    c"input_energy_spectrum", c"participation", c"srss", c"cqc_correlation", c"cqc",
    c"modal_time_history", c"modal_force_frf", c"modal_ground_frf", c"step_response",
    c"rectangular_pulse_response", c"ramp_step_response", c"half_sine_pulse_response",
    c"triangular_pulse_response", c"response_spectrum", c"response_spectrum_total",
    c"ductility_demand", c"yield_strength_for_ductility", c"constant_ductility_spectrum",
];
/// Parameter names of the core functions, for the position in an error code.
const PARAMS: [&str; 38] = [
    "sys,u0,v0,t", "sys,dt,p,init,out", "omega_i,omega_j,zeta_i,zeta_j", "a0,a1,omega",
    "u_first,u_last,cycles", "f1,f2", "a0,a1,m,k,n,c", "m,phi,omega2,zeta,n,work,c",
    "c,phi,omega2,n,zeta", "zeta,r", "zeta", "n", "k,m,n,omega2,phi,work",
    "sys,gamma,beta,dt,p,init,out", "sys,yield_force,hardening,dt,p,out", "n",
    "matrices,n,dt,p,init,work,out", "sys,dt,p,init,out", "sys,dt,p", "sys,dt,ag,out",
    "ag,dt,zeta,periods,out", "m,n,phi,iota", "r", "beta,zeta", "r,omega,zeta",
    "basis,zeta,ag,dt,dof,work,out", "omega2,phi,n,zeta,force,w,out", "basis,zeta,w,out",
    "sys,t", "sys,td,t", "sys,tr,t", "sys,td,t", "sys,td,t", "ag,dt,zeta,periods,out",
    "ag,dt,zeta,periods,work,out", "sys,yield_force,hardening,dt,ag,work",
    "sys,mu,hardening,dt,ag,work", "ag,dt,zeta,mu,hardening,periods,work,out",
];

/// A refused call.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call itself is wrong (count, number or size).
    BadCall(&'static str),
    /// The core gave an error.
    Core(ricemath_dynamics_capi::Fault),
}
enum Fail<T> {
    Bad(&'static str),
    Core(Error<T>),
}
impl<T> From<Error<T>> for Fail<T> {
    fn from(e: Error<T>) -> Self {
        Self::Core(e)
    }
}
type Res<T, V = Vec<T>> = Result<V, Fail<T>>;
struct Rd<'a, T>(&'a [T]);
impl<'a, T: Float> Rd<'a, T> {
    fn take(&mut self, k: usize) -> Res<T, &'a [T]> {
        let (a, b) = self.0.split_at_checked(k).ok_or(Fail::Bad("too few values"))?;
        self.0 = b;
        Ok(a)
    }
    fn s(&mut self) -> Res<T, T> {
        self.take(1)?.first().copied().ok_or(Fail::Bad("too few values"))
    }
    fn pair(&mut self) -> Res<T, [T; 2]> {
        Ok([self.s()?, self.s()?])
    }
    fn n(&mut self) -> Res<T, usize> {
        let x = self.s()?.to_f64();
        let mut n = 0_u32;
        for bit in (0..25).rev() {
            if f64::from(n | 1 << bit) <= x {
                n |= 1 << bit;
            }
        }
        let n = usize::try_from(n).map_err(|_| Fail::Bad("count"))?;
        if f64::from(u32::try_from(n).unwrap_or(0)).to_bits() != x.to_bits() || n > LIMIT {
            return Err(Fail::Bad("a count is not a whole number up to 16777216"));
        }
        Ok(n)
    }
    fn sys(&mut self) -> Res<T, Sdof<T>> {
        let [omega, zeta] = self.pair()?;
        Ok(Sdof::new(omega, zeta)?)
    }
    fn rest(&mut self) -> &'a [T] {
        core::mem::take(&mut self.0)
    }
    fn done(&self) -> Res<T, ()> {
        if self.0.is_empty() { Ok(()) } else { Err(Fail::Bad("too many values")) }
    }
}
fn size<T>(a: usize, b: usize) -> Res<T, usize> {
    a.checked_mul(b).filter(|&x| x <= LIMIT).ok_or(Fail::Bad("a size is above 16777216"))
}
fn rows<T: Float, const N: usize>(a: &[[T; N]]) -> Vec<T> {
    a.iter().flatten().copied().collect()
}
fn zero<T: Float, const N: usize>(k: usize) -> Vec<[T; N]> {
    vec![[T::ZERO; N]; k]
}
fn usize_f64(v: usize) -> f64 {
    let (hi, lo) = (v >> 32, v & 0xFFFF_FFFF);
    let part = |x: usize| f64::from(u32::try_from(x).unwrap_or(u32::MAX));
    part(hi) * 4_294_967_296.0 + part(lo)
}
fn dispatch<T: Float>(f: u32, r: &mut Rd<'_, T>) -> Res<T> {
    let out = match f {
        0..=11 => dispatch_a(f, r)?,
        12..=24 => dispatch_b(f, r)?,
        25..=37 => dispatch_c(f, r)?,
        _ => return Err(Fail::Bad("unknown function number")),
    };
    r.done()?;
    Ok(out)
}
fn dispatch_a<T: Float>(f: u32, r: &mut Rd<'_, T>) -> Res<T> {
    Ok(match f {
        0 => {
            let (sys, u0, v0, t) = (r.sys()?, r.s()?, r.s()?, r.s()?);
            free_response(&sys, u0, v0, t)?.to_vec()
        }
        1 => {
            let (sys, dt, init, p) = (r.sys()?, r.s()?, r.pair()?, r.rest());
            let mut out = zero::<T, 3>(p.len());
            central_difference(&sys, dt, p, init, &mut out)?;
            rows(&out)
        }
        2 => damping::rayleigh_coefficients(r.s()?, r.s()?, r.s()?, r.s()?)?.to_vec(),
        3 => vec![damping::rayleigh_ratio(r.s()?, r.s()?, r.s()?)?],
        4 => {
            let (a, b, c) = (r.s()?, r.s()?, r.n()?);
            let cycles = u32::try_from(c).map_err(|_| Fail::Bad("cycles"))?;
            vec![damping::zeta_from_decay(a, b, cycles)?]
        }
        5 => vec![damping::zeta_from_half_power(r.s()?, r.s()?)?],
        6 => {
            let (a0, a1, n) = (r.s()?, r.s()?, r.n()?);
            let nn = size::<T>(n, n)?;
            let (m, k) = (r.take(nn)?, r.take(nn)?);
            let mut c = vec![T::ZERO; nn];
            damping::rayleigh_damping_matrix(a0, a1, m, k, n, &mut c)?;
            c
        }
        7 => {
            let n = r.n()?;
            let nn = size::<T>(n, n)?;
            let (m, phi, w2, z) = (r.take(nn)?, r.take(nn)?, r.take(n)?, r.take(n)?);
            let (mut work, mut c) = (vec![T::ZERO; nn], vec![T::ZERO; nn]);
            damping::modal_damping_matrix(m, phi, w2, z, n, &mut work, &mut c)?;
            c
        }
        8 => {
            let n = r.n()?;
            let nn = size::<T>(n, n)?;
            let (c, phi, w2) = (r.take(nn)?, r.take(nn)?, r.take(n)?);
            let mut zeta = vec![T::ZERO; n];
            damping::modal_damping_ratios(c, phi, w2, n, &mut zeta)?;
            zeta
        }
        9 => harmonic::harmonic_response(r.s()?, r.s()?)?.to_vec(),
        10 => harmonic::resonance_peak(r.s()?)?.to_vec(),
        _ => vec![T::from_f64(usize_f64(modes::modes_work_len(r.n()?)))],
    })
}
fn dispatch_b<T: Float>(f: u32, r: &mut Rd<'_, T>) -> Res<T> {
    Ok(match f {
        12 => {
            let n = r.n()?;
            let nn = size::<T>(n, n)?;
            let (k, m) = (r.take(nn)?, r.take(nn)?);
            let (mut w2, mut phi) = (vec![T::ZERO; n], vec![T::ZERO; nn]);
            let mut work = vec![T::ZERO; size::<T>(3, nn)?];
            modes(k, m, n, &mut w2, &mut phi, &mut work)?;
            w2.extend(phi);
            w2
        }
        13 => {
            let (sys, g, b, dt) = (r.sys()?, r.s()?, r.s()?, r.s()?);
            let (init, p) = (r.pair()?, r.rest());
            let mut out = zero::<T, 3>(p.len());
            newmark::newmark(&sys, g, b, dt, p, init, &mut out)?;
            rows(&out)
        }
        14 => {
            let (sys, fy, h, dt, p) = (r.sys()?, r.s()?, r.s()?, r.s()?, r.rest());
            let mut out = zero::<T, 4>(p.len());
            newmark::newmark_bilinear(&sys, fy, h, dt, p, &mut out)?;
            rows(&out)
        }
        15 => vec![T::from_f64(usize_f64(newmark::newmark_mdof_work_len(r.n()?)))],
        16 => {
            let (n, dt) = (r.n()?, r.s()?);
            let nn = size::<T>(n, n)?;
            let matrices = MdofMatrices { m: r.take(nn)?, c: r.take(nn)?, k: r.take(nn)? };
            let init = [r.take(n)?, r.take(n)?];
            let p = r.rest();
            let mut work = vec![T::ZERO; newmark::newmark_mdof_work_len(n)];
            let mut out = vec![T::ZERO; size::<T>(3, p.len())?];
            newmark::newmark_mdof(matrices, n, dt, p, init, &mut work, &mut out)?;
            out
        }
        17 => {
            let (sys, dt, init, p) = (r.sys()?, r.s()?, r.pair()?, r.rest());
            let mut out = zero::<T, 3>(p.len());
            piecewise::piecewise_exact(&sys, dt, p, init, &mut out)?;
            rows(&out)
        }
        18 => vec![piecewise::piecewise_peak(&r.sys()?, r.s()?, r.rest())?],
        19 => {
            let (sys, dt, ag) = (r.sys()?, r.s()?, r.rest());
            let mut out = zero::<T, 4>(ag.len());
            piecewise::energy_history(&sys, dt, ag, &mut out)?;
            rows(&out)
        }
        20 => {
            let (dt, zeta, np) = (r.s()?, r.s()?, r.n()?);
            let periods = r.take(np)?;
            let mut out = zero::<T, 2>(np);
            piecewise::input_energy_spectrum(r.rest(), dt, zeta, periods, &mut out)?;
            rows(&out)
        }
        21 => {
            let n = r.n()?;
            let nn = size::<T>(n, n)?;
            modal::participation(r.take(nn)?, n, r.take(nn)?, r.take(n)?)?.to_vec()
        }
        22 => vec![modal::srss(r.rest())?],
        23 => vec![modal::cqc_correlation(r.s()?, r.s()?)?],
        _ => {
            let (zeta, k) = (r.s()?, r.n()?);
            vec![modal::cqc(r.take(k)?, r.take(k)?, zeta)?]
        }
    })
}
fn basis<'a, T: Float>(r: &mut Rd<'a, T>, n: usize) -> Res<T, ModalBasis<'a, T>> {
    let nn = size::<T>(n, n)?;
    Ok(ModalBasis { omega2: r.take(n)?, phi: r.take(nn)?, n, gamma: r.take(n)? })
}
fn dispatch_c<T: Float>(f: u32, r: &mut Rd<'_, T>) -> Res<T> {
    Ok(match f {
        25 => {
            let (zeta, dt, n, dof) = (r.s()?, r.s()?, r.n()?, r.n()?);
            let b = basis(r, n)?;
            let ag = r.rest();
            let (mut work, mut out) = (zero::<T, 3>(ag.len()), vec![T::ZERO; ag.len()]);
            modal::modal_time_history(b, zeta, ag, dt, dof, &mut work, &mut out)?;
            out
        }
        26 => {
            let (zeta, w, n) = (r.s()?, r.s()?, r.n()?);
            let nn = size::<T>(n, n)?;
            let (w2, phi, force) = (r.take(n)?, r.take(nn)?, r.take(n)?);
            let mut out = zero::<T, 2>(n);
            modal::modal_force_frf(w2, phi, n, zeta, force, w, &mut out)?;
            rows(&out)
        }
        27 => {
            let (zeta, w, n) = (r.s()?, r.s()?, r.n()?);
            let b = basis(r, n)?;
            let mut out = zero::<T, 2>(n);
            modal::modal_ground_frf(b, zeta, w, &mut out)?;
            rows(&out)
        }
        28 => pulse::step_response(&r.sys()?, r.s()?)?.to_vec(),
        29 => pulse::rectangular_pulse_response(&r.sys()?, r.s()?, r.s()?)?.to_vec(),
        30 => pulse::ramp_step_response(&r.sys()?, r.s()?, r.s()?)?.to_vec(),
        31 => pulse::half_sine_pulse_response(&r.sys()?, r.s()?, r.s()?)?.to_vec(),
        32 => pulse::triangular_pulse_response(&r.sys()?, r.s()?, r.s()?)?.to_vec(),
        33 | 34 => {
            let (dt, zeta, np) = (r.s()?, r.s()?, r.n()?);
            let periods = r.take(np)?;
            let ag = r.rest();
            if f == 33 {
                let mut out = zero::<T, 3>(np);
                spectrum::response_spectrum(ag, dt, zeta, periods, &mut out)?;
                rows(&out)
            } else {
                let (mut work, mut out) = (zero::<T, 3>(ag.len()), zero::<T, 2>(np));
                spectrum::response_spectrum_total(ag, dt, zeta, periods, &mut work, &mut out)?;
                rows(&out)
            }
        }
        35 | 36 => {
            let (sys, x, h, dt, ag) = (r.sys()?, r.s()?, r.s()?, r.s()?, r.rest());
            let mut work = zero::<T, 4>(ag.len());
            vec![if f == 35 {
                spectrum::ductility_demand(&sys, x, h, dt, ag, &mut work)?
            } else {
                spectrum::yield_strength_for_ductility(&sys, x, h, dt, ag, &mut work)?
            }]
        }
        _ => {
            let (dt, zeta, mu, h, np) = (r.s()?, r.s()?, r.s()?, r.s()?, r.n()?);
            let periods = r.take(np)?;
            let ag = r.rest();
            let (mut work, mut out) = (zero::<T, 4>(ag.len()), zero::<T, 3>(np));
            spectrum::constant_ductility_spectrum(ag, dt, zeta, mu, h, periods, &mut work, &mut out)?;
            rows(&out)
        }
    })
}

/// Calls function number `function` with `args` (each value rounded to `T`); results go to `out`.
/// # Errors
/// `Fault::BadCall` for a wrong count, number or size; `Fault::Core` for a core error.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > LIMIT {
        return Err(Fault::BadCall("the list has more than 16777216 values"));
    }
    let values: Vec<T> = args.iter().map(|&x| T::from_f64(x)).collect();
    match dispatch(function, &mut Rd(&values)) {
        Ok(v) => {
            out.extend(v.into_iter().map(Float::to_f64));
            Ok(())
        }
        Err(Fail::Bad(why)) => Err(Fault::BadCall(why)),
        Err(Fail::Core(e)) => {
            let names: Vec<&str> = usize::try_from(function)
                .ok()
                .and_then(|i| PARAMS.get(i))
                .map_or_else(Vec::new, |p| p.split(',').collect());
            Err(Fault::Core(fault_of(&e, &names)))
        }
    }
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmDynamicsErrorDetail,
}
fn blank() -> RmDynamicsErrorDetail {
    RmDynamicsErrorDetail {
        code: 0, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128],
    }
}
std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: RmDynamicsErrorDetail {
            code: 0, set: 0, expected: 0, found: 0, index: 0,
            expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128],
        } })
    };
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let args = core::mem::take(&mut s.args);
        let mut out = core::mem::take(&mut s.result);
        let status = match call::<T>(function, &args, &mut out) {
            Ok(()) => {
                s.detail = blank();
                0
            }
            Err(Fault::BadCall(why)) => {
                let mut d = blank();
                d.code = RM_DYNAMICS_WASM_BAD_CALL;
                for (dst, b) in d.reason.iter_mut().take(127).zip(why.bytes()) {
                    *dst = core::ffi::c_char::from_ne_bytes([b]);
                }
                s.detail = d;
                RM_DYNAMICS_WASM_BAD_CALL
            }
            Err(Fault::Core(f)) => {
                s.detail = f.detail();
                s.detail.code
            }
        };
        s.args = args;
        s.result = out;
        status
    })
}
fn address<P>(p: *const P) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
/// Sizes the argument list to `count` values and gives its address; 0 when `count` is above the limit.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| match usize::try_from(count).ok().filter(|&c| c <= LIMIT) {
        Some(c) => {
            s.args.clear();
            s.args.resize(c, 0.0);
            address(s.args.as_ptr())
        }
        None => 0,
    })
}
/// Calls function `function` in f64; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Calls function `function` with each argument rounded to f32; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_result_ptr() -> u32 {
    STATE.with_borrow(|s| address(s.result.as_ptr()))
}
/// Number of f64 values in the result list.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_result_len() -> u32 {
    STATE.with_borrow(|s| u32::try_from(s.result.len()).unwrap_or(0))
}
/// Address of the detail record of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_error_ptr() -> u32 {
    STATE.with_borrow(|s| address(&raw const s.detail))
}
/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the zero-terminated name of a function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| FUNCTION_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
}
/// Address of the zero-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_status_name(status: i32) -> u32 {
    if status == RM_DYNAMICS_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(ricemath_dynamics_capi::rm_dynamics_error_kind_name(status))
    }
}
/// Address of the zero-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_version() -> u32 {
    address(ricemath_dynamics_capi::rm_dynamics_version())
}
