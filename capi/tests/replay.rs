//! Replay of the scalar fixture rows through the exported C functions (f64 and f32): the bits
//! must equal the core, and an error must give the code of an explicit table.
#![cfg(test)]

use std::collections::BTreeMap;

use ricemath_dynamics::{Error, Float, Sdof, damping, free_response, harmonic, modal, pulse};
use ricemath_dynamics_capi::{RmDynamicsErrorDetail as Detail, RmDynamicsSdof as CSdof, fault_of};

const F64_ROWS: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32_ROWS: &str = include_str!("../../tests/fixtures/cases_f32.tsv");
const COLUMNS: &str = "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx";
const MARK: f64 = 1234.5;
/// Slots of the output buffer: the longest result has five values.
const SLOTS: usize = 5;

/// Per function: the error names with the 0-based position in the C parameter list (`name:position`)
/// and the minimum rows and error rows, the same in both files. Kind numbers: `InvalidInput` 1,
/// `Unstable` 2, `NotPositiveDefinite` 3, `NotConverged` 4; a position adds `256 * (position + 1)`.
const TABLE: [(&str, &str, usize, usize); 13] = [
    ("sdof mks", "m:0 k:1 c:2", 36, 4),
    ("sdof period", "period:0 zeta:1", 6, 2),
    ("free_response", "omega:0 zeta:0 u0:1 v0:2 t:3", 605, 5),
    ("harmonic_response", "zeta:0 r:1", 279, 4),
    ("resonance_peak", "zeta:0", 15, 1),
    ("step_response", "omega:0 zeta:0 t:1", 49, 1),
    (
        "rectangular_pulse_response",
        "omega:0 zeta:0 td:1 t:2",
        97,
        1,
    ),
    ("ramp_step_response", "omega:0 zeta:0 tr:1 t:2", 97, 1),
    (
        "rayleigh_coefficients",
        "omega_i:0 omega_j:1 zeta_i:2 zeta_j:3",
        14,
        4,
    ),
    ("rayleigh_ratio", "a0:0 a1:1 omega:2", 4, 1),
    ("zeta_from_decay", "u_first:0 u_last:1 cycles:2", 8, 3),
    ("zeta_from_half_power", "f1:0 f2:1", 7, 3),
    ("cqc_correlation", "beta:0 zeta:1", 20, 2),
];

/// One fixture row (the columns that this test uses).
struct Row {
    key: String,
    case: String,
    index: String,
    error: String,
    args: Vec<f64>,
}
fn rows(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(COLUMNS), "the columns changed");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let key = if f[0] == "sdof" {
                format!("sdof {}", f[1])
            } else {
                f[0].to_string()
            };
            let args = f[3].split(',').filter(|s| !s.is_empty());
            let args = args.map(|s| s.parse().unwrap_or_else(|e| panic!("{s}: {e}")));
            let (case, index, error) = (f[2].into(), f[5].into(), f[6].into());
            Row {
                key,
                case,
                index,
                error,
                args: args.collect(),
            }
        })
        .collect()
}
fn a<T: Float>(r: &Row, i: usize) -> T {
    T::from_f64(r.args.get(i).copied().unwrap_or(f64::NAN))
}
fn n(r: &Row, i: usize) -> u32 {
    let v = r.args.get(i).copied().unwrap_or(0.0);
    u32::try_from(format!("{v}").parse::<usize>().unwrap_or(0)).unwrap_or(0)
}

/// A detail filled with other data than zero, so a call that leaves it alone is seen.
fn dirty() -> Detail {
    // SAFETY: the detail holds only integers and floats; every byte pattern is valid.
    unsafe { core::mem::transmute([0x55u8; size_of::<Detail>()]) }
}
fn zero() -> Detail {
    // SAFETY: the detail holds only integers and floats; all zero is valid.
    unsafe { core::mem::zeroed() }
}

/// The error name as the `error` column writes it, and the code that the table gives (not the
/// lookup of the library).
fn expected<T>(key: &str, e: &Error<T>) -> (String, Result<i32, String>) {
    match e {
        Error::InvalidInput { name, .. } => {
            let pos = TABLE.iter().find(|t| t.0 == key).and_then(|t| {
                t.1.split(' ')
                    .find_map(|e| e.strip_prefix(name)?.strip_prefix(':'))
            });
            let code = pos
                .and_then(|p| p.parse::<i32>().ok())
                .map(|p| 1 + 256 * (p + 1));
            (
                format!("InvalidInput:{name}"),
                code.ok_or(format!("the name {name} is not in the table")),
            )
        }
        Error::Unstable { .. } => ("Unstable".into(), Ok(2)),
        Error::NotPositiveDefinite { .. } => ("NotPositiveDefinite".into(), Ok(3)),
        Error::NotConverged { .. } => ("NotConverged".into(), Ok(4)),
        _ => ("unknown".into(), Err("an unknown error variant".into())),
    }
}
fn bits_of<T: Float>(v: &[T]) -> Vec<u64> {
    (0..SLOTS)
        .map(|i| {
            v.get(i)
                .copied()
                .unwrap_or(T::from_f64(MARK))
                .to_f64()
                .to_bits()
        })
        .collect()
}

/// Calls the C function through `call` and compares it with the core result `core`. Each
/// difference goes to `diffs`.
fn go<T: Float>(
    (at, key, names, error_column): (&str, &str, &[&str], &str),
    core: Result<Vec<T>, Error<T>>,
    diffs: &mut Vec<String>,
    call: impl Fn(*mut [T; SLOTS], *mut Detail) -> i32,
) {
    let marker = [T::from_f64(MARK); SLOTS];
    let (mut out, mut detail) = (marker, dirty());
    let status = call(&raw mut out, &raw mut detail);
    let got = bits_of(&out);
    let mut bad = |what: String| diffs.push(format!("{at}: {what}"));
    match core {
        Ok(v) => {
            if error_column != "-" || status != 0 || detail != zero() || got != bits_of(&v) {
                bad(format!(
                    "value: status {status}, bits {got:?}, want {:?}",
                    bits_of(&v)
                ));
            }
        }
        Err(e) => {
            let (name, want) = expected(key, &e);
            if name != error_column {
                bad(format!(
                    "the core error {name} differs from the column {error_column}"
                ));
            }
            if want != Ok(status) {
                bad(format!("status {status}, table {want:?}"));
            }
            if got != bits_of::<T>(&[]) {
                bad("the output lost its marker".into());
            }
            if detail != fault_of(&e, names).detail() {
                bad("detail differs from the fault of the core".into());
            }
            let mut again = marker;
            if call(&raw mut again, core::ptr::null_mut()) != status
                || bits_of(&again) != bits_of::<T>(&[])
            {
                bad("a null detail changes the status or the output".into());
            }
        }
    }
}

type Make<T> = unsafe extern "C" fn(T, T, T, *mut CSdof<T>, *mut Detail) -> i32;
type Get<T> = unsafe extern "C" fn(*const CSdof<T>, *mut T, *mut Detail) -> i32;
/// `sdof mks`: three C calls (the system, its period, its damped omega).
fn mks<T: Float>(r: &Row, at: &str, d: &mut Vec<String>, make: Make<T>, gets: [Get<T>; 2]) {
    let (m, k, c) = (a::<T>(r, 0), a::<T>(r, 1), a::<T>(r, 2));
    let sys = Sdof::from_mass_stiffness(m, k, c);
    let all = sys
        .as_ref()
        .ok()
        .map(|s| (s.omega, s.zeta, [s.period(), s.damped_omega()]));
    let core = sys.map(|s| vec![s.omega, s.zeta]);
    let names = ["m", "k", "c", "out"];
    go((at, "sdof mks", &names, &r.error), core, d, |o, dp| {
        // SAFETY: valid output buffer of five values and a valid detail.
        unsafe { make(m, k, c, o.cast(), dp) }
    });
    let Some((omega, zeta, values)) = all else {
        return;
    };
    let s = CSdof { omega, zeta };
    for (get, v) in gets.into_iter().zip(values) {
        go(
            (at, "sdof mks", &["sys", "out"], "-"),
            Ok(vec![v]),
            d,
            |o, dp| {
                // SAFETY: valid system, output buffer and detail.
                unsafe { get(&raw const s, o.cast(), dp) }
            },
        );
    }
}

macro_rules! pick {
    (f64, $x:ident, $y:ident) => {
        ricemath_dynamics_capi::$x
    };
    (f32, $x:ident, $y:ident) => {
        ricemath_dynamics_capi::$y
    };
}
macro_rules! arg {
    (a, $t:ident, $r:ident, $i:literal) => {
        a::<$t>($r, $i)
    };
    (n, $t:ident, $r:ident, $i:literal) => {
        n($r, $i)
    };
}
/// The core path and the two C names of each function are written once, here.
macro_rules! ops {
    ($($key:literal => $kind:ident [$($e:tt)*];)*) => {
        ops! { @fn run_f64, f64, $($key => $kind [$($e)*];)* }
        ops! { @fn run_f32, f32, $($key => $kind [$($e)*];)* }
    };
    (@fn $name:ident, $t:ident, $($key:literal => $kind:ident [$($e:tt)*];)*) => {
        fn $name(r: &Row, at: &str, d: &mut Vec<String>) -> bool {
            match r.key.as_str() {
                $($key => ops! { @$kind $t, r, at, d, $key, $($e)* },)*
                _ => return false,
            }
            true
        }
    };
    (@mks $t:ident, $r:ident, $at:ident, $d:ident, $key:literal,
        $c1:ident $c1b:ident $c2:ident $c2b:ident $c3:ident $c3b:ident) => {
        mks::<$t>($r, $at, $d, pick!($t, $c1, $c1b), [pick!($t, $c2, $c2b), pick!($t, $c3, $c3b)])
    };
    (@period $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $c:ident $cb:ident) => {{
        let core = Sdof::from_period(a::<$t>($r, 0), a::<$t>($r, 1)).map(|s| vec![s.omega, s.zeta]);
        go(($at, $key, &["period", "zeta", "out"], &$r.error), core, $d, |o, dp| {
            // SAFETY: valid output buffer and detail.
            unsafe { pick!($t, $c, $cb)(a::<$t>($r, 0), a::<$t>($r, 1), o.cast(), dp) }
        });
    }};
    (@direct $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $core:path, $c:ident $cb:ident,
        $names:expr, [$($k:ident $i:literal),*], $wrap:expr) => {{
        let core = $core($(arg!($k, $t, $r, $i)),*).map($wrap);
        go(($at, $key, &$names, &$r.error), core, $d, |o, dp| {
            // SAFETY: valid output buffer and detail.
            unsafe { pick!($t, $c, $cb)($(arg!($k, $t, $r, $i),)* o.cast(), dp) }
        });
    }};
    (@system $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $core:path, $c:ident $cb:ident,
        $names:expr, [$($i:literal),*], $wrap:expr) => {{
        let core = Sdof::new(a::<$t>($r, 0), a::<$t>($r, 1))
            .and_then(|s| $core(&s, $(a::<$t>($r, $i)),*)).map($wrap);
        let s = CSdof { omega: a::<$t>($r, 0), zeta: a::<$t>($r, 1) };
        go(($at, $key, &$names, &$r.error), core, $d, |o, dp| {
            // SAFETY: valid system, output buffer and detail.
            unsafe { pick!($t, $c, $cb)(&raw const s, $(a::<$t>($r, $i),)* o.cast(), dp) }
        });
    }};
}
ops! {
    "sdof mks" => mks [rm_dynamics_sdof_from_mass_stiffness rm_dynamics_sdof_from_mass_stiffness_f32
        rm_dynamics_sdof_period rm_dynamics_sdof_period_f32
        rm_dynamics_sdof_damped_omega rm_dynamics_sdof_damped_omega_f32];
    "sdof period" => period [rm_dynamics_sdof_from_period rm_dynamics_sdof_from_period_f32];
    "free_response" => system [free_response, rm_dynamics_free_response rm_dynamics_free_response_f32,
        ["sys", "u0", "v0", "t", "out"], [2, 3, 4], |v| v.to_vec()];
    "step_response" => system [pulse::step_response, rm_dynamics_step_response rm_dynamics_step_response_f32,
        ["sys", "t", "out"], [2], |v| v.to_vec()];
    "rectangular_pulse_response" => system [pulse::rectangular_pulse_response,
        rm_dynamics_rectangular_pulse_response rm_dynamics_rectangular_pulse_response_f32,
        ["sys", "td", "t", "out"], [2, 3], |v| v.to_vec()];
    "ramp_step_response" => system [pulse::ramp_step_response,
        rm_dynamics_ramp_step_response rm_dynamics_ramp_step_response_f32,
        ["sys", "tr", "t", "out"], [2, 3], |v| v.to_vec()];
    "harmonic_response" => direct [harmonic::harmonic_response,
        rm_dynamics_harmonic_response rm_dynamics_harmonic_response_f32,
        ["zeta", "r", "out"], [a 0, a 1], |v| v.to_vec()];
    "resonance_peak" => direct [harmonic::resonance_peak,
        rm_dynamics_resonance_peak rm_dynamics_resonance_peak_f32, ["zeta", "out"], [a 0], |v| v.to_vec()];
    "rayleigh_coefficients" => direct [damping::rayleigh_coefficients,
        rm_dynamics_rayleigh_coefficients rm_dynamics_rayleigh_coefficients_f32,
        ["omega_i", "omega_j", "zeta_i", "zeta_j", "out"], [a 0, a 1, a 2, a 3], |v| v.to_vec()];
    "rayleigh_ratio" => direct [damping::rayleigh_ratio, rm_dynamics_rayleigh_ratio rm_dynamics_rayleigh_ratio_f32,
        ["a0", "a1", "omega", "out"], [a 0, a 1, a 2], |v| vec![v]];
    "zeta_from_decay" => direct [damping::zeta_from_decay, rm_dynamics_zeta_from_decay rm_dynamics_zeta_from_decay_f32,
        ["u_first", "u_last", "cycles", "out"], [a 0, a 1, n 2], |v| vec![v]];
    "zeta_from_half_power" => direct [damping::zeta_from_half_power,
        rm_dynamics_zeta_from_half_power rm_dynamics_zeta_from_half_power_f32,
        ["f1", "f2", "out"], [a 0, a 1], |v| vec![v]];
    "cqc_correlation" => direct [modal::cqc_correlation,
        rm_dynamics_cqc_correlation rm_dynamics_cqc_correlation_f32, ["beta", "zeta", "out"], [a 0, a 1], |v| vec![v]];
}

type Run = fn(&Row, &str, &mut Vec<String>) -> bool;

#[test]
fn replay_scalar_rows() {
    let files: [(&str, &str, Run); 2] = [
        ("cases.tsv", F64_ROWS, run_f64),
        ("cases_f32.tsv", F32_ROWS, run_f32),
    ];
    let mut diffs = Vec::new();
    for (file, text, run) in files {
        let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut skipped = 0;
        for r in rows(text) {
            let at = format!("{file} {} {} {}", r.key, r.case, r.index);
            if run(&r, &at, &mut diffs) {
                let e = counts.entry(r.key.clone()).or_default();
                *e = (e.0 + 1, e.1 + usize::from(r.error != "-"));
            } else {
                skipped += 1;
            }
        }
        for (key, _, rows_min, errors_min) in TABLE {
            let (rows_got, errors_got) = counts.get(key).copied().unwrap_or_default();
            if rows_got < rows_min || errors_got < errors_min {
                diffs.push(format!("{file} {key}: rows {rows_got} (min {rows_min}), error rows {errors_got} (min {errors_min})"));
            }
        }
        let sums = counts.values().fold((0, 0), |s, c| (s.0 + c.0, s.1 + c.1));
        eprintln!(
            "{file}: rows {} error rows {} skipped {skipped}",
            sums.0, sums.1
        );
        if sums.0 < 1237 || sums.1 < 32 {
            diffs.push(format!("{file}: sums {sums:?} are below (1237, 32)"));
        }
    }
    let first: Vec<_> = diffs.iter().take(20).cloned().collect();
    assert!(
        diffs.is_empty(),
        "{} differences, first 20:\n{}",
        diffs.len(),
        first.join("\n")
    );
}
