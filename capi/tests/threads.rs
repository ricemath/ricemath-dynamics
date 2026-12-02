//! Thread test: 4 threads make the same calls as one thread and get the same codes, bits and
//! details, so the library has no hidden shared state.
#![cfg(test)]

use core::ptr::null;
use std::thread;

use ricemath_dynamics_capi::{
    RmDynamicsErrorDetail as Detail, RmDynamicsSdof as Sdof, rm_dynamics_central_difference,
    rm_dynamics_free_response, rm_dynamics_harmonic_response, rm_dynamics_modes,
};

const MARK: f64 = 1234.5;
/// The codes of the seven error calls of `call`.
const ERRORS: [i32; 7] = [257, 1025, 513, 2, 1285, 3, 769];

fn dirty() -> Detail {
    Detail {
        code: 99,
        set: 0xff,
        expected: u64::MAX,
        found: 77,
        index: 88,
        expected_value: 1.5,
        found_value: 2.5,
        field: [0x55; 32],
        reason: [0x66; 128],
    }
}
fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}
fn text(chars: &[core::ffi::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Call `k` (0 to 63): the code, the bits of the result buffers (not of `work`) and the detail.
fn call(k: usize) -> (i32, Vec<u64>, Detail) {
    let x = f64::from(u32::try_from(k).unwrap_or(0));
    let mut detail = dirty();
    let (code, out) = match k % 4 {
        0 => {
            let sys = Sdof {
                omega: if k == 0 { 0.0 } else { 1.0 + x / 8.0 },
                zeta: 0.02 + x / 400.0,
            };
            let (u0, v0, t) = (
                1.0 + x / 16.0,
                x / 32.0,
                if k == 4 { -1.0 } else { 0.25 + x / 10.0 },
            );
            let mut out = [MARK; 3];
            // SAFETY: valid system, output buffer and detail.
            let code = unsafe {
                rm_dynamics_free_response(&raw const sys, u0, v0, t, &raw mut out, &raw mut detail)
            };
            (code, out.to_vec())
        }
        1 => {
            let (zeta, r) = if k == 1 {
                (0.0, 1.0)
            } else {
                (0.01 + x / 200.0, 0.5 + x / 40.0)
            };
            let mut out = [MARK; 5];
            // SAFETY: valid output buffer and detail.
            let code =
                unsafe { rm_dynamics_harmonic_response(zeta, r, &raw mut out, &raw mut detail) };
            (code, out.to_vec())
        }
        2 => {
            let sys = Sdof {
                omega: if k == 2 { 400.0 } else { 2.0 + x / 10.0 },
                zeta: 0.05,
            };
            let p: Vec<f64> = (0..8).map(|i| (x + f64::from(i)) / 10.0).collect();
            let init = [0.1 + x / 100.0, 0.0];
            let init_ptr = if k == 6 { null() } else { &raw const init };
            let mut out = [[MARK; 3]; 8];
            // SAFETY: valid system, loads, output buffer and detail; the null `init` is checked by the library.
            let code = unsafe {
                rm_dynamics_central_difference(
                    &raw const sys,
                    0.01,
                    p.as_ptr(),
                    8,
                    init_ptr,
                    out.as_mut_ptr(),
                    &raw mut detail,
                )
            };
            (code, out.concat())
        }
        _ => {
            let s = 1.0 + x / 64.0;
            let stiff = [2.0 * s, -s, -s, 2.0 * s];
            let mass = if k == 3 {
                [1.0, 2.0, 2.0, 1.0]
            } else {
                [1.0, 0.0, 0.0, 1.0 + x / 64.0]
            };
            let (mut omega2, mut phi, mut work) = ([MARK; 2], [MARK; 4], [MARK; 12]);
            let n = if k == 7 { 0 } else { 2 };
            // SAFETY: valid matrices, output buffers (work holds 3 n n values) and detail.
            let code = unsafe {
                rm_dynamics_modes(
                    stiff.as_ptr(),
                    mass.as_ptr(),
                    n,
                    omega2.as_mut_ptr(),
                    phi.as_mut_ptr(),
                    work.as_mut_ptr(),
                    &raw mut detail,
                )
            };
            (code, [omega2.to_vec(), phi.to_vec()].concat())
        }
    };
    (code, bits(&out), detail)
}

#[test]
fn four_threads_match_one_thread() {
    let single: Vec<_> = (0..64).map(call).collect();
    for code in ERRORS {
        assert!(
            single.iter().any(|c| c.0 == code),
            "no call gives code {code}"
        );
    }
    assert_eq!(single.iter().filter(|c| c.0 != 0).count(), ERRORS.len());
    let (code, out, detail) = &single[6];
    assert_eq!(
        (*code, text(&detail.field), text(&detail.reason)),
        (1285, "init".into(), "the pointer is null".into())
    );
    assert!(
        out.iter().all(|b| *b == MARK.to_bits()),
        "an error call changed its output"
    );
    thread::scope(|s| {
        for start in [0, 16, 32, 48] {
            let single = &single;
            s.spawn(move || {
                for round in 0..3 {
                    for i in 0..64 {
                        let k = (start + i + round) % 64;
                        assert!(
                            call(k) == single[k],
                            "call {k} differs from the single thread"
                        );
                    }
                }
            });
        }
    });
}
