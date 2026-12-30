//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_dynamics::batch::{cqc_correlation_batch, rayleigh_ratio_batch};
use ricemath_dynamics::damping::{
    modal_damping_matrix, modal_damping_ratios, rayleigh_damping_matrix,
};
use ricemath_dynamics::modal::{ModalBasis, modal_force_frf, modal_ground_frf, modal_time_history};
use ricemath_dynamics::newmark::{MdofMatrices, newmark_bilinear, newmark_mdof};
use ricemath_dynamics::piecewise::{energy_history, input_energy_spectrum};
use ricemath_dynamics::pulse::half_sine_pulse_response;
use ricemath_dynamics::spectrum::{
    constant_ductility_spectrum, ductility_demand, response_spectrum_total,
    yield_strength_for_ductility,
};
use ricemath_dynamics::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn sdof(w: f64, z: f64) -> Result<Sdof<f64>, Error<f64>> {
    Sdof::new(w, z)
}

#[test]
fn system_and_damping() {
    sweeps! {
        sdof_new(w = 6.0, z = 0.05) => Sdof::new(w, z);
        sdof_from_period(p = 1.0, z = 0.05) => Sdof::from_period(p, z);
        sdof_from_mass_stiffness(m = 1.0, k = 100.0, c = 0.5) => Sdof::from_mass_stiffness(m, k, c);
        sdof_period(w = 6.0, z = 0.05) => sdof(w, z).map(|s| s.period());
        sdof_damped_omega(w = 6.0, z = 0.05) => sdof(w, z).map(|s| s.damped_omega());
        rayleigh_coefficients(a = 6.0, b = 18.0, c = 0.05, d = 0.05) => rayleigh_coefficients(a, b, c, d);
        rayleigh_ratio(a = 0.5, b = 0.002, c = 10.0) => rayleigh_ratio(a, b, c);
        zeta_from_decay(a = 1.0, b = 0.5) => zeta_from_decay(a, b, 3);
        zeta_from_half_power(a = 9.5, b = 10.5) => zeta_from_half_power(a, b);
        cqc_correlation(a = 0.8, b = 0.05) => cqc_correlation(a, b);
        harmonic_response(a = 0.05, b = 0.5) => harmonic_response(a, b);
        resonance_peak(a = 0.05) => resonance_peak(a);
        rayleigh_damping_matrix(a = 0.5, b = 0.002, m0 = 1.0, k0 = 4.0) => {
            let mut c = [0.0; 4];
            rayleigh_damping_matrix(a, b, &[m0, 0.0, 0.0, 1.0], &[k0, -1.0, -1.0, 2.0], 2, &mut c).map(|()| c)
        };
        modal_damping_matrix(m0 = 1.0, p0 = 1.0, w0 = 4.0, z0 = 0.05) => {
            let mut work = [0.0; 8];
            let mut c = [0.0; 4];
            modal_damping_matrix(&[m0, 0.0, 0.0, 1.0], &[p0, 0.0, 0.0, 1.0], &[w0, 9.0], &[z0, 0.05], 2, &mut work, &mut c).map(|()| c)
        };
        modal_damping_ratios(c0 = 0.1, p0 = 1.0, w0 = 4.0) => {
            let mut z = [0.0; 2];
            modal_damping_ratios(&[c0, 0.0, 0.0, 0.2], &[p0, 0.0, 0.0, 1.0], &[w0, 9.0], 2, &mut z).map(|()| z)
        };
    }
}

#[test]
fn responses() {
    sweeps! {
        free_response(w = 6.0, z = 0.05, u = 1.0, v = 0.0, t = 0.5) => sdof(w, z).and_then(|s| free_response(&s, u, v, t));
        step_response(w = 6.0, z = 0.05, t = 0.5) => sdof(w, z).and_then(|s| step_response(&s, t));
        rectangular_pulse_response(w = 6.0, z = 0.05, td = 1.0, t = 0.5) => sdof(w, z).and_then(|s| rectangular_pulse_response(&s, td, t));
        ramp_step_response(w = 6.0, z = 0.05, td = 1.0, t = 0.5) => sdof(w, z).and_then(|s| ramp_step_response(&s, td, t));
        half_sine_pulse_response(w = 6.0, z = 0.05, td = 1.0, t = 0.5) => sdof(w, z).and_then(|s| half_sine_pulse_response(&s, td, t));
        triangular_pulse_response(w = 6.0, z = 0.05, td = 1.0, t = 0.5) => sdof(w, z).and_then(|s| pulse::triangular_pulse_response(&s, td, t));
    }
}

#[test]
fn time_stepping() {
    sweeps! {
        central_difference(w = 6.0, z = 0.05, dt = 0.01, p0 = 1.0, u0 = 0.0) => {
            let mut out = [[0.0; 3]; 3];
            sdof(w, z).and_then(|s| central_difference(&s, dt, &[p0, 1.0, 1.0], [u0, 0.0], &mut out)).map(|()| out)
        };
        newmark(w = 6.0, z = 0.05, g = 0.5, b = 0.25, dt = 0.01, p0 = 1.0) => {
            let mut out = [[0.0; 3]; 3];
            sdof(w, z).and_then(|s| newmark(&s, g, b, dt, &[p0, 1.0, 1.0], [0.0, 0.0], &mut out)).map(|()| out)
        };
        newmark_bilinear(w = 6.0, z = 0.05, fy = 1.0, h = 0.1, dt = 0.01, p0 = 1.0) => {
            let mut out = [[0.0; 4]; 3];
            sdof(w, z).and_then(|s| newmark_bilinear(&s, fy, h, dt, &[p0, 1.0, 1.0], &mut out)).map(|()| out)
        };
        newmark_mdof(m0 = 1.0, c0 = 0.1, k0 = 4.0, dt = 0.01, p0 = 1.0) => {
            let mut work = [0.0; 12];
            let mut out = [0.0; 18];
            let mats = MdofMatrices { m: &[m0, 0.0, 0.0, 1.0], c: &[c0, 0.0, 0.0, 0.1], k: &[k0, -1.0, -1.0, 2.0] };
            newmark_mdof(mats, 2, dt, &[p0, 0.0, 1.0, 0.0, 1.0, 0.0], [&[0.0, 0.0], &[0.0, 0.0]], &mut work, &mut out).map(|()| out)
        };
        piecewise_exact(w = 6.0, z = 0.05, dt = 0.01, p0 = 1.0, u0 = 0.0) => {
            let mut out = [[0.0; 3]; 3];
            sdof(w, z).and_then(|s| piecewise_exact(&s, dt, &[p0, 1.0, 1.0], [u0, 0.0], &mut out)).map(|()| out)
        };
        piecewise_peak(w = 6.0, z = 0.05, dt = 0.01, p0 = 1.0) => sdof(w, z).and_then(|s| piecewise_peak(&s, dt, &[p0, 1.0, 1.0]));
        energy_history(w = 6.0, z = 0.05, dt = 0.01, a0 = 1.0) => {
            let mut out = [[0.0; 4]; 3];
            sdof(w, z).and_then(|s| energy_history(&s, dt, &[a0, 1.0, 1.0], &mut out)).map(|()| out)
        };
    }
}

#[test]
fn spectra() {
    sweeps! {
        response_spectrum(dt = 0.01, z = 0.05, a0 = 1.0, t0 = 0.5) => {
            let mut out = [[0.0; 3]; 2];
            response_spectrum(&[a0, 1.0, -1.0], dt, z, &[t0, 1.0], &mut out).map(|()| out)
        };
        response_spectrum_total(dt = 0.01, z = 0.05, a0 = 1.0, t0 = 0.5) => {
            let mut work = [[0.0; 3]; 3];
            let mut out = [[0.0; 2]; 2];
            response_spectrum_total(&[a0, 1.0, -1.0], dt, z, &[t0, 1.0], &mut work, &mut out).map(|()| out)
        };
        input_energy_spectrum(dt = 0.01, z = 0.05, a0 = 1.0, t0 = 0.5) => {
            let mut out = [[0.0; 2]; 2];
            input_energy_spectrum(&[a0, 1.0, -1.0], dt, z, &[t0, 1.0], &mut out).map(|()| out)
        };
        ductility_demand(w = 6.0, z = 0.05, fy = 1.0, h = 0.1, dt = 0.01, a0 = 1.0) => {
            let mut work = [[0.0; 4]; 3];
            sdof(w, z).and_then(|s| ductility_demand(&s, fy, h, dt, &[a0, 1.0, -1.0], &mut work))
        };
        yield_strength_for_ductility(w = 6.0, z = 0.05, mu = 2.0, h = 0.1, dt = 0.01, a0 = 1.0) => {
            let mut work = [[0.0; 4]; 3];
            sdof(w, z).and_then(|s| yield_strength_for_ductility(&s, mu, h, dt, &[a0, 1.0, -1.0], &mut work))
        };
        constant_ductility_spectrum(dt = 0.01, z = 0.05, mu = 2.0, h = 0.1, a0 = 1.0, t0 = 0.5) => {
            let mut work = [[0.0; 4]; 3];
            let mut out = [[0.0; 3]; 2];
            constant_ductility_spectrum(&[a0, 1.0, -1.0], dt, z, mu, h, &[t0, 1.0], &mut work, &mut out).map(|()| out)
        };
    }
}

#[test]
fn modal() {
    sweeps! {
        participation(m0 = 1.0, p0 = 1.0, i0 = 1.0) => participation(&[m0, 0.0, 0.0, 1.0], 2, &[p0, 0.0, 0.0, 1.0], &[i0, 1.0]);
        srss(a = 1.0, b = 2.0) => srss(&[a, b]);
        cqc(a = 1.0, b = 2.0, w0 = 5.0, z = 0.05) => cqc(&[a, b], &[w0, 8.0], z);
        modes(k0 = 2.0, m0 = 1.0) => {
            let mut o = [0.0; 2];
            let mut p = [0.0; 4];
            let mut w = [0.0; 12];
            modes(&[k0, -1.0, -1.0, 2.0], &[m0, 0.0, 0.0, 1.0], 2, &mut o, &mut p, &mut w).map(|()| (o, p))
        };
        modal_time_history(w0 = 4.0, p0 = 1.0, g0 = 1.0, z = 0.05, dt = 0.01, a0 = 1.0) => {
            let basis = ModalBasis { omega2: &[w0, 9.0], phi: &[p0, 0.0, 0.0, 1.0], n: 2, gamma: &[g0, 1.0] };
            let mut work = [[0.0; 3]; 3];
            let mut out = [0.0; 3];
            modal_time_history(basis, z, &[a0, 1.0, -1.0], dt, 0, &mut work, &mut out).map(|()| out)
        };
        modal_force_frf(w0 = 4.0, p0 = 1.0, z = 0.05, f0 = 1.0, w = 1.0) => {
            let mut out = [[0.0; 2]; 2];
            modal_force_frf(&[w0, 9.0], &[p0, 0.0, 0.0, 1.0], 2, z, &[f0, 1.0], w, &mut out).map(|()| out)
        };
        modal_ground_frf(w0 = 4.0, p0 = 1.0, g0 = 1.0, z = 0.05, w = 1.0) => {
            let basis = ModalBasis { omega2: &[w0, 9.0], phi: &[p0, 0.0, 0.0, 1.0], n: 2, gamma: &[g0, 1.0] };
            let mut out = [[0.0; 2]; 2];
            modal_ground_frf(basis, z, w, &mut out).map(|()| out)
        };
        rayleigh_ratio_batch(a = 0.5, b = 0.002, w = 10.0) => {
            let mut out = [0.0; 1];
            rayleigh_ratio_batch(&[a], &[b], &[w], &mut out).map(|()| out)
        };
        cqc_correlation_batch(b = 0.8, z = 0.05) => {
            let mut out = [0.0; 1];
            cqc_correlation_batch(&[b], &[z], &mut out).map(|()| out)
        };
    }
    assert_ne!(batch::batch_kernel(), "");
    assert_eq!(modes_work_len(2), 12);
    assert!(newmark::newmark_mdof_work_len(usize::MAX) > 0);
    let _ = modes_work_len(usize::MAX);
}

/// Empty lists and lists of a wrong length give an error and never a panic.
#[test]
fn wrong_lengths() {
    let s = sdof(6.0, 0.05).unwrap();
    for len in [0_usize, 1, 5] {
        let v = vec![1.0_f64; len];
        let mut o3 = vec![[0.0; 3]; len];
        let mut o2 = vec![[0.0; 2]; len];
        let mut o1 = vec![0.0; len];
        let mut w3 = vec![[0.0; 3]; len];
        let mut w4 = vec![[0.0; 4]; len];
        let mut o4 = vec![[0.0; 4]; len];
        let basis = ModalBasis {
            omega2: &v,
            phi: &v,
            n: 2,
            gamma: &v,
        };
        let mats = MdofMatrices {
            m: &v,
            c: &v,
            k: &v,
        };
        run("lists", &[], || {
            central_difference(&s, 0.01, &v, [0.0, 0.0], &mut o3)
        });
        run("lists", &[], || {
            newmark(&s, 0.5, 0.25, 0.01, &v, [0.0, 0.0], &mut o3)
        });
        run("lists", &[], || {
            newmark_bilinear(&s, 1.0, 0.1, 0.01, &v, &mut o4)
        });
        run("lists", &[], || {
            newmark_mdof(mats, 2, 0.01, &v, [&v, &v], &mut o1.clone(), &mut o1)
        });
        run("lists", &[], || {
            piecewise_exact(&s, 0.01, &v, [0.0, 0.0], &mut o3)
        });
        run("lists", &[], || piecewise_peak(&s, 0.01, &v));
        run("lists", &[], || energy_history(&s, 0.01, &v, &mut o4));
        run("lists", &[], || {
            response_spectrum(&v, 0.01, 0.05, &v, &mut o3)
        });
        run("lists", &[], || {
            response_spectrum_total(&v, 0.01, 0.05, &v, &mut w3, &mut o2)
        });
        run("lists", &[], || {
            input_energy_spectrum(&v, 0.01, 0.05, &v, &mut o2)
        });
        run("lists", &[], || {
            ductility_demand(&s, 1.0, 0.1, 0.01, &v, &mut w4)
        });
        run("lists", &[], || {
            yield_strength_for_ductility(&s, 2.0, 0.1, 0.01, &v, &mut w4)
        });
        run("lists", &[], || {
            constant_ductility_spectrum(&v, 0.01, 0.05, 2.0, 0.1, &v, &mut w4, &mut o3)
        });
        run("lists", &[], || participation(&v, 2, &v, &v));
        run("lists", &[], || srss(&v));
        run("lists", &[], || cqc(&v, &v, 0.05));
        run("lists", &[], || {
            modes(&v, &v, 2, &mut o1.clone(), &mut o1.clone(), &mut o1)
        });
        run("lists", &[], || {
            modal_time_history(basis, 0.05, &v, 0.01, 0, &mut w3, &mut o1)
        });
        run("lists", &[], || {
            modal_force_frf(&v, &v, 2, 0.05, &v, 1.0, &mut o2)
        });
        run("lists", &[], || modal_ground_frf(basis, 0.05, 1.0, &mut o2));
        run("lists", &[], || {
            rayleigh_damping_matrix(0.1, 0.1, &v, &v, 2, &mut o1)
        });
        run("lists", &[], || {
            modal_damping_matrix(&v, &v, &v, &v, 2, &mut o1.clone(), &mut o1)
        });
        run("lists", &[], || {
            modal_damping_ratios(&v, &v, &v, 2, &mut o1)
        });
        run("lists", &[], || rayleigh_ratio_batch(&v, &v, &v, &mut o1));
        run("lists", &[], || cqc_correlation_batch(&v, &v, &mut o1));
        run("lists", &[], || cqc_correlation_batch(&v, &[1.0], &mut o1));
    }
}

/// Whole numbers: the cycle count and the sizes take 0, -1 (as `usize::MAX` below) and the largest value.
#[test]
fn whole_numbers() {
    for n in [0_u32, 1, u32::MAX] {
        run("zeta_from_decay", &[], || zeta_from_decay(1.0_f64, 0.5, n));
    }
    for n in [0_usize, 1, usize::MAX] {
        let v = [1.0_f64; 4];
        let mut o = [0.0; 4];
        run("participation", &[], || participation(&v, n, &v, &v));
        run("modes", &[], || {
            modes(&v, &v, n, &mut o.clone(), &mut o.clone(), &mut o)
        });
        run("rayleigh_damping_matrix", &[], || {
            rayleigh_damping_matrix(0.1, 0.1, &v, &v, n, &mut o)
        });
        run("modal_damping_ratios", &[], || {
            modal_damping_ratios(&v, &v, &v, n, &mut o)
        });
    }
}
