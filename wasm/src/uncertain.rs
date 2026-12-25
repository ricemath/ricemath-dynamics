//! Numbers with an uncertainty for the module: one numbered call for f64 and one for f32.
//! The argument list holds the N values, then the N standard deviations (then `cycles` for
//! `zeta_from_decay`). The result list holds, for each output, value, `std_dev`, note and the N
//! gradient values. The inputs count as independent. This file has no formula of its own.
use super::{Fault, LIMIT, RM_DYNAMICS_WASM_BAD_CALL, STATE, address, blank};
use core::ffi::CStr;
use ricemath_dynamics::uncertain::{Propagated, PropagatedMany, UncertainError};
use ricemath_dynamics::{Float, Sdof, damping, free, harmonic, modal, pulse};
use ricemath_dynamics_capi::{fault_of_uncertain, near_limit_note};

/// Names of the uncertain functions: the index is the function number.
pub const UNCERTAIN_NAMES: [&CStr; 17] = [
    c"free_response",
    c"rayleigh_coefficients",
    c"rayleigh_ratio",
    c"zeta_from_decay",
    c"zeta_from_half_power",
    c"harmonic_response",
    c"resonance_peak",
    c"cqc_correlation",
    c"step_response",
    c"rectangular_pulse_response",
    c"ramp_step_response",
    c"half_sine_pulse_response",
    c"triangular_pulse_response",
    c"sdof_from_period",
    c"sdof_from_mass_stiffness",
    c"sdof_period",
    c"sdof_damped_omega",
];
const INPUTS: [&str; 17] = [
    "omega,zeta,u0,v0,t",
    "omega_i,omega_j,zeta_i,zeta_j",
    "a0,a1,omega",
    "u_first,u_last",
    "f1,f2",
    "zeta,r",
    "zeta",
    "beta,zeta",
    "omega,zeta,t",
    "omega,zeta,td,t",
    "omega,zeta,tr,t",
    "omega,zeta,td,t",
    "omega,zeta,td,t",
    "period,zeta",
    "m,k,c",
    "omega,zeta",
    "omega,zeta",
];

fn arr<T: Float, const N: usize>(a: &[f64], from: usize) -> [T; N] {
    let mut o = [T::ZERO; N];
    for (d, s) in o.iter_mut().zip(a.iter().skip(from)) {
        *d = T::from_f64(*s);
    }
    o
}
fn single<T, const N: usize>(
    r: Result<Propagated<T, N>, UncertainError<T>>,
) -> Result<PropagatedMany<T, N, 1>, UncertainError<T>> {
    r.map(|p| PropagatedMany {
        outputs: [Ok(p.output)],
        gradients: [p.gradient],
    })
}
fn pack<T: Float, const N: usize, const K: usize>(
    r: Result<PropagatedMany<T, N, K>, UncertainError<T>>,
    names: &[&str],
    out: &mut Vec<f64>,
    reasons: &mut Vec<Vec<u8>>,
) -> Result<(), Fault> {
    let p = r.map_err(|e| Fault::Core(fault_of_uncertain(&e, names)))?;
    for (field, grad) in p.outputs.iter().zip(p.gradients.iter()) {
        match field {
            Ok(u) => {
                let note = u.warning.map_or(0, |w| near_limit_note(w.input, names));
                out.extend([u.value.to_f64(), u.std_dev.to_f64(), f64::from(note)]);
                reasons.push(Vec::new());
            }
            Err(un) => {
                out.extend([f64::NAN, f64::NAN, 2.0]);
                let mut text = un.reason.as_bytes().to_vec();
                text.push(0);
                reasons.push(text);
            }
        }
        out.extend(grad.iter().map(|g| g.to_f64()));
    }
    Ok(())
}
fn call_u<T: Float>(
    f: u32,
    args: &[f64],
    out: &mut Vec<f64>,
    reasons: &mut Vec<Vec<u8>>,
) -> Result<(), Fault> {
    out.clear();
    reasons.clear();
    let i = usize::try_from(f).map_err(|_| Fault::BadCall("unknown function number"))?;
    let names: Vec<&str> = INPUTS
        .get(i)
        .ok_or(Fault::BadCall("unknown function number"))?
        .split(',')
        .collect();
    let n = names.len();
    let extra = usize::from(f == 3);
    if args.len() != 2 * n + extra || args.len() > LIMIT {
        return Err(Fault::BadCall("wrong number of values"));
    }
    let nm = names.as_slice();
    macro_rules! go {
        ($n:literal, $f:expr) => {{
            let (v, s) = (arr::<T, $n>(args, 0), arr::<T, $n>(args, $n));
            pack($f(v, s), nm, out, reasons)
        }};
    }
    match f {
        0 => go!(5, |v, s| free::free_response_propagate(v, s, None)),
        1 => go!(4, |v, s| damping::rayleigh_coefficients_propagate(
            v, s, None
        )),
        2 => go!(3, |v, s| single(damping::rayleigh_ratio_propagate(
            v, s, None
        ))),
        3 => {
            let cycles = args.get(2 * n).copied().unwrap_or(0.0);
            let count = super::Rd(&[cycles]).n();
            let c = count
                .ok()
                .and_then(|k| u32::try_from(k).ok())
                .ok_or(Fault::BadCall("cycles is not a whole number"))?;
            go!(2, |v, s| single(damping::zeta_from_decay_propagate(
                v, s, c, None
            )))
        }
        4 => go!(2, |v, s| single(damping::zeta_from_half_power_propagate(
            v, s, None
        ))),
        5 => go!(2, |v, s| harmonic::harmonic_response_propagate(v, s, None)),
        6 => go!(1, |v, s| harmonic::resonance_peak_propagate(v, s, None)),
        7 => go!(2, |v, s| single(modal::cqc_correlation_propagate(
            v, s, None
        ))),
        8 => go!(3, |v, s| pulse::step_response_propagate(v, s, None)),
        9 => go!(4, |v, s| pulse::rectangular_pulse_response_propagate(
            v, s, None
        )),
        10 => go!(4, |v, s| pulse::ramp_step_response_propagate(v, s, None)),
        11 => go!(4, |v, s| pulse::half_sine_pulse_response_propagate(
            v, s, None
        )),
        12 => go!(4, |v, s| pulse::triangular_pulse_response_propagate(
            v, s, None
        )),
        13 => go!(2, |v, s| Sdof::from_period_propagate(v, s, None)),
        14 => go!(3, |v, s| Sdof::from_mass_stiffness_propagate(v, s, None)),
        15 => go!(2, |v, s| single(Sdof::period_propagate(v, s, None))),
        _ => go!(2, |v, s| single(Sdof::damped_omega_propagate(v, s, None))),
    }
}
fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        let args = core::mem::take(&mut s.args);
        let mut out = core::mem::take(&mut s.result);
        let mut reasons = core::mem::take(&mut s.reasons);
        let status = match call_u::<T>(function, &args, &mut out, &mut reasons) {
            Ok(()) => {
                s.detail = blank();
                0
            }
            Err(e) => {
                out.clear();
                reasons.clear();
                let d = match e {
                    Fault::BadCall(why) => {
                        let mut d = blank();
                        d.code = RM_DYNAMICS_WASM_BAD_CALL;
                        for (dst, b) in d.reason.iter_mut().take(127).zip(why.bytes()) {
                            *dst = core::ffi::c_char::from_ne_bytes([b]);
                        }
                        d
                    }
                    Fault::Core(f) => f.detail(),
                };
                s.detail = d;
                d.code
            }
        };
        s.args = args;
        s.result = out;
        s.reasons = reasons;
        status
    })
}
/// Calls uncertain function `function` in f64; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_call_u(function: u32) -> i32 {
    run_u::<f64>(function)
}
/// Calls uncertain function `function` with each value rounded to f32; gives the status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_call_u_f32(function: u32) -> i32 {
    run_u::<f32>(function)
}
/// Number of uncertain functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_uncertain_count() -> u32 {
    u32::try_from(UNCERTAIN_NAMES.len()).unwrap_or(0)
}
/// Address of the zero-terminated name of an uncertain function; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_uncertain_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|i| UNCERTAIN_NAMES.get(i))
        .map_or(0, |n| address(n.as_ptr()))
}
/// Address of the zero-terminated reason of the unavailable output `output`; 0 when it is available.
#[unsafe(no_mangle)]
pub extern "C" fn rm_dynamics_wasm_reason(output: u32) -> u32 {
    STATE.with_borrow(|s| {
        usize::try_from(output)
            .ok()
            .and_then(|i| s.reasons.get(i))
            .filter(|r| !r.is_empty())
            .map_or(0, |r| address(r.as_ptr()))
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_value_has_the_bits_of_the_plain_result() {
        let (mut out, mut reasons) = (Vec::new(), Vec::new());
        let args = [0.05, 0.8, 0.0, 0.0];
        assert!(call_u::<f64>(5, &args, &mut out, &mut reasons).is_ok());
        let plain = harmonic::harmonic_response(0.05_f64, 0.8).unwrap();
        assert_eq!(
            out.first().map(|x| x.to_bits()),
            plain.first().map(|x| x.to_bits())
        );
        assert_eq!(out.len(), 5 * 5);
        assert!(call_u::<f64>(5, &[0.05, 0.8, -1.0, 0.0], &mut out, &mut reasons).is_err());
    }
}
