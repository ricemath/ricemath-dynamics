//! Replay of the scalar and slice fixture rows through the exported C functions (f64 and f32): the bits
//! must equal the core, and an error must give the code of an explicit table.
#![cfg(test)]

use std::collections::BTreeMap;

use ricemath_dynamics::{Error, Float, Sdof, damping, free_response, harmonic, modal, pulse};
use ricemath_dynamics_capi::{RmDynamicsErrorDetail as Detail, RmDynamicsSdof as CSdof, fault_of};

const F64_ROWS: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32_ROWS: &str = include_str!("../../tests/fixtures/cases_f32.tsv");
const COLUMNS: &str = "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx";
const MARK: f64 = 1234.5;
const SLOTS: usize = 5;

/// Per function: the error names with the 0-based position in the C parameter list (`name:position`)
/// and the minimum rows and error rows, the same in both files. Kind numbers: `InvalidInput` 1,
/// `Unstable` 2, `NotPositiveDefinite` 3, `NotConverged` 4; a position adds `256 * (position + 1)`.
#[rustfmt::skip]
const TABLE: [(&str, &str, usize, usize); 23] = [
    ("sdof mks", "m:0 k:1 c:2", 36, 4),
    ("sdof period", "period:0 zeta:1", 6, 2),
    ("free_response", "omega:0 zeta:0 u0:1 v0:2 t:3", 605, 5),
    ("harmonic_response", "zeta:0 r:1", 279, 4),
    ("resonance_peak", "zeta:0", 15, 1),
    ("step_response", "omega:0 zeta:0 t:1", 49, 1),
    ("rectangular_pulse_response", "omega:0 zeta:0 td:1 t:2", 97, 1),
    ("ramp_step_response", "omega:0 zeta:0 tr:1 t:2", 97, 1),
    ("rayleigh_coefficients", "omega_i:0 omega_j:1 zeta_i:2 zeta_j:3", 14, 4),
    ("rayleigh_ratio", "a0:0 a1:1 omega:2", 4, 1),
    ("zeta_from_decay", "u_first:0 u_last:1 cycles:2", 8, 3),
    ("zeta_from_half_power", "f1:0 f2:1", 7, 3),
    ("cqc_correlation", "beta:0 zeta:1", 20, 2),
    ("newmark average", "omega:0 zeta:0 gamma:1 beta:2 dt:3 p:4 u0:6 v0:6", 132, 6),
    ("newmark linear", "omega:0 zeta:0 gamma:1 beta:2 dt:3 p:4 u0:6 v0:6", 108, 0),
    ("central_difference", "omega:0 zeta:0 dt:1 p:2 u0:4 v0:4", 129, 3),
    ("piecewise_exact", "omega:0 zeta:0 dt:1 p:2 u0:4 v0:4", 165, 3),
    ("piecewise_peak", "omega:0 zeta:0 dt:1 p:2", 6, 1),
    ("response_spectrum", "ag:0 dt:2 zeta:3 periods:4 omega:-1", 53, 5),
    ("modes", "n:2", 66, 3),
    ("participation", "n:1 phi:2", 24, 2),
    ("srss", "r:0", 8, 2),
    ("cqc", "r:0 omega:2 zeta:4", 7, 3),
];

/// One fixture row (the columns that this test uses); `id` is the case and the index.
struct Row {
    key: String,
    id: String,
    error: String,
    args: Vec<f64>,
    record: String,
}
fn rows(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some(COLUMNS), "the columns changed");
    let row = |l: &str| {
        let f: Vec<&str> = l.split('\t').collect();
        let key = if matches!(f[0], "sdof" | "newmark") {
            format!("{} {}", f[0], f[1])
        } else {
            f[0].into()
        };
        let args = f[3].split(',').filter(|s| !s.is_empty());
        let args = args.map(|s| s.parse().unwrap_or_else(|e| panic!("{s}: {e}")));
        Row {
            key,
            record: f[4].into(),
            id: format!("{} {}", f[2], f[5]),
            error: f[6].into(),
            args: args.collect(),
        }
    };
    lines.map(row).collect()
}
fn a<T: Float>(r: &Row, i: usize) -> T {
    T::from_f64(r.args.get(i).copied().unwrap_or(f64::NAN))
}
fn n<T: Float>(r: &Row, i: usize) -> u32 {
    let v = a::<T>(r, i).to_f64();
    u32::try_from(format!("{v}").parse::<usize>().unwrap_or(0)).unwrap_or(0)
}
/// A detail filled with `byte` in every byte (0x55: other data than zero, so a call that leaves it
/// alone is seen).
fn filled(byte: u8) -> Detail {
    // SAFETY: the detail holds only integers and floats; every byte pattern is valid.
    unsafe { core::mem::transmute([byte; size_of::<Detail>()]) }
}
/// The error name as the `error` column writes it, and the code that the table gives (not the
/// lookup of the library).
fn expected<T>(key: &str, e: &Error<T>) -> (String, Result<i32, String>) {
    let kind = |name: &str, code| (name.to_string(), Ok(code));
    match e {
        Error::InvalidInput { name, .. } => {
            let names = TABLE.iter().find(|t| t.0 == key).map_or("", |t| t.1);
            let pos = names
                .split(' ')
                .find_map(|e| e.strip_prefix(name)?.strip_prefix(':'));
            let code = pos
                .and_then(|p| p.parse::<i32>().ok())
                .map(|p| 1 + 256 * (p + 1));
            let missing = format!("{name} is not in the table");
            (format!("InvalidInput:{name}"), code.ok_or(missing))
        }
        Error::Unstable { .. } => kind("Unstable", 2),
        Error::NotPositiveDefinite { .. } => kind("NotPositiveDefinite", 3),
        Error::NotConverged { .. } => kind("NotConverged", 4),
        _ => ("unknown".into(), Err("an unknown error variant".into())),
    }
}
fn bits_of<T: Float>(v: &[T]) -> Vec<u64> {
    v.iter().map(|v| v.to_f64().to_bits()).collect()
}

/// Calls the C function through `call`, compares it with `core`, and pushes each difference.
fn go<T: Float>(
    (at, key, names, error_column): (&str, &str, &[&str], &str),
    core: Result<Vec<T>, Error<T>>,
    diffs: &mut Vec<String>,
    call: impl Fn(*mut [T; SLOTS], *mut Detail) -> i32,
) {
    go_sized(
        (at, key, names, error_column),
        core,
        diffs,
        SLOTS,
        |o, dp| call(o.cast(), dp),
    );
}
fn go_sized<T: Float>(
    (at, key, names, error_column): (&str, &str, &[&str], &str),
    core: Result<Vec<T>, Error<T>>,
    diffs: &mut Vec<String>,
    len: usize,
    call: impl Fn(*mut T, *mut Detail) -> i32,
) {
    let marker = vec![T::from_f64(MARK); len];
    let (mut out, mut detail) = (marker.clone(), filled(0x55));
    let status = call(out.as_mut_ptr(), &raw mut detail);
    let got = bits_of(&out);
    let mut bad = |what: String| diffs.push(format!("{at}: {what}"));
    match core {
        Ok(mut v) => {
            v.resize(len, T::from_f64(MARK));
            if error_column != "-" || status != 0 || detail != filled(0) || got != bits_of(&v) {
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
                    "core error {name} is not the column {error_column}"
                ));
            }
            if want != Ok(status) {
                bad(format!("status {status}, table {want:?}"));
            }
            if got != bits_of(&marker) {
                bad("the output lost its marker".into());
            }
            if detail != fault_of(&e, names).detail() {
                bad("detail differs from the fault of the core".into());
            }
            let mut again = marker.clone();
            let same = call(again.as_mut_ptr(), core::ptr::null_mut()) == status;
            if !same || bits_of(&again) != bits_of(&marker) {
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
    let ok = sys.as_ref().ok();
    let all = ok.map(|s| (s.omega, s.zeta, [s.period(), s.damped_omega()]));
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
        let id = (at, "sdof mks", &["sys", "out"][..], "-");
        // SAFETY: valid system, output buffer and detail.
        let call = |o: *mut [T; SLOTS], p| unsafe { get(&raw const s, o.cast(), p) };
        go(id, Ok(vec![v]), d, call);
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
    (@direct $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $core:path, $c:ident $cb:ident,
        $names:expr, [$($k:ident $i:literal),*], $wrap:expr) => {{
        let core = $core($($k::<$t>($r, $i)),*).map($wrap);
        go(($at, $key, &$names, &$r.error), core, $d, |o, dp| {
            // SAFETY: valid output buffer and detail.
            unsafe { pick!($t, $c, $cb)($($k::<$t>($r, $i),)* o.cast(), dp) }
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
        rm_dynamics_sdof_period rm_dynamics_sdof_period_f32 rm_dynamics_sdof_damped_omega rm_dynamics_sdof_damped_omega_f32];
    "sdof period" => direct [Sdof::from_period, rm_dynamics_sdof_from_period rm_dynamics_sdof_from_period_f32, ["period", "zeta", "out"], [a 0, a 1], |s| vec![s.omega, s.zeta]];
    "free_response" => system [free_response, rm_dynamics_free_response rm_dynamics_free_response_f32, ["sys", "u0", "v0", "t", "out"], [2, 3, 4], |v| v.to_vec()];
    "step_response" => system [pulse::step_response, rm_dynamics_step_response rm_dynamics_step_response_f32, ["sys", "t", "out"], [2], |v| v.to_vec()];
    "rectangular_pulse_response" => system [pulse::rectangular_pulse_response, rm_dynamics_rectangular_pulse_response rm_dynamics_rectangular_pulse_response_f32, ["sys", "td", "t", "out"], [2, 3], |v| v.to_vec()];
    "ramp_step_response" => system [pulse::ramp_step_response, rm_dynamics_ramp_step_response rm_dynamics_ramp_step_response_f32, ["sys", "tr", "t", "out"], [2, 3], |v| v.to_vec()];
    "harmonic_response" => direct [harmonic::harmonic_response, rm_dynamics_harmonic_response rm_dynamics_harmonic_response_f32, ["zeta", "r", "out"], [a 0, a 1], |v| v.to_vec()];
    "resonance_peak" => direct [harmonic::resonance_peak, rm_dynamics_resonance_peak rm_dynamics_resonance_peak_f32, ["zeta", "out"], [a 0], |v| v.to_vec()];
    "rayleigh_coefficients" => direct [damping::rayleigh_coefficients, rm_dynamics_rayleigh_coefficients rm_dynamics_rayleigh_coefficients_f32, ["omega_i", "omega_j", "zeta_i", "zeta_j", "out"], [a 0, a 1, a 2, a 3], |v| v.to_vec()];
    "rayleigh_ratio" => direct [damping::rayleigh_ratio, rm_dynamics_rayleigh_ratio rm_dynamics_rayleigh_ratio_f32, ["a0", "a1", "omega", "out"], [a 0, a 1, a 2], |v| vec![v]];
    "zeta_from_decay" => direct [damping::zeta_from_decay, rm_dynamics_zeta_from_decay rm_dynamics_zeta_from_decay_f32, ["u_first", "u_last", "cycles", "out"], [a 0, a 1, n 2], |v| vec![v]];
    "zeta_from_half_power" => direct [damping::zeta_from_half_power, rm_dynamics_zeta_from_half_power rm_dynamics_zeta_from_half_power_f32, ["f1", "f2", "out"], [a 0, a 1], |v| vec![v]];
    "cqc_correlation" => direct [modal::cqc_correlation, rm_dynamics_cqc_correlation rm_dynamics_cqc_correlation_f32, ["beta", "zeta", "out"], [a 0, a 1], |v| vec![v]];
}
type Run = fn(&Row, &str, &mut Vec<String>) -> bool;
#[test]
fn replay_scalar_rows() {
    let (r64, r32): (Run, Run) = (run_f64, run_f32);
    let files = [
        ("cases.tsv", F64_ROWS, r64),
        ("cases_f32.tsv", F32_ROWS, r32),
    ];
    let mut diffs = Vec::new();
    for (file, text, run) in files {
        let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut skipped = 0;
        for r in rows(text) {
            let at = format!("{file} {} {}", r.key, r.id);
            if run(&r, &at, &mut diffs) {
                let e = counts.entry(r.key.clone()).or_default();
                *e = (e.0 + 1, e.1 + usize::from(r.error != "-"));
            } else {
                skipped += 1;
            }
        }
        for (key, _, rows_min, errors_min) in TABLE.into_iter().take(13) {
            let (rows_got, errors_got) = counts.get(key).copied().unwrap_or_default();
            if rows_got < rows_min || errors_got < errors_min {
                diffs.push(format!(
                    "{file} {key}: {rows_got}/{rows_min} rows, {errors_got}/{errors_min} errors"
                ));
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

fn count(r: &Row, i: usize) -> usize {
    format!("{}", r.args.get(i).copied().unwrap_or(0.0))
        .parse()
        .unwrap_or(0)
}

fn record<T: Float>(r: &Row, n: usize) -> Vec<T> {
    include_str!("../../tests/fixtures/records.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .find_map(|l| {
            let (name, values) = l.split_once('\t')?;
            (name == r.record).then(|| {
                values
                    .split(',')
                    .take(n)
                    .map(|s| T::from_f64(s.parse().unwrap()))
                    .collect()
            })
        })
        .unwrap_or_default()
}
macro_rules! check {
    ($r:ident, $at:ident, $d:ident, $value:expr, $len:expr, $names:expr, |$o:ident, $dp:ident| $call:expr) => {{
        let value = $value;
        go_sized(
            ($at, &$r.key, &$names, &$r.error),
            value,
            $d,
            $len,
            |$o, $dp| {
                // SAFETY: inputs and output have the declared lengths; detail may be null.
                unsafe { $call }
            },
        );
    }};
}
#[rustfmt::skip]
macro_rules! slices {
    ($name:ident, $t:ident, $nm:ident, $cd:ident, $pe:ident, $pp:ident,
        $rs:ident, $mo:ident, $pa:ident, $sr:ident, $cq:ident) => {
        mod $name {
            use super::*;
            use ricemath_dynamics as core;
            use ricemath_dynamics_capi::*;
            pub(super) fn run(r: &Row, at: &str, d: &mut Vec<String>) {
                match r.key.as_str() {
                    "newmark average" | "newmark linear" | "central_difference" | "piecewise_exact" => history(r, at, d),
                    "piecewise_peak" | "response_spectrum" => spectrum_peak(r, at, d),
                    _ => combinations(r, at, d),
                }
            }
            fn history(r: &Row, at: &str, d: &mut Vec<String>) {
                let x = |i| a::<$t>(r, i);
                let s = CSdof { omega: x(0), zeta: x(1) };
                let sys = || Sdof::new(x(0), x(1));
                let (ni, di, ii) = if r.key.starts_with("newmark") { (7, 4, 5) } else { (5, 2, 3) };
                let dt = x(di);
                let p = record::<$t>(r, count(r, ni));
                let init = [x(ii), x(ii + 1)];
                let mut out = vec![[<$t>::from_f64(MARK); 3]; p.len()];
                if r.key.starts_with("newmark") {
                    check!(r, at, d, sys().and_then(|s| core::newmark(&s, x(2), x(3), dt, &p, init, &mut out)).map(|()| out.into_iter().flatten().collect()), p.len()*3,
                        ["sys", "gamma", "beta", "dt", "p", "n", "init", "out"], |o, dp| { let p = p.clone(); let initial = init; $nm(&s, x(2), x(3), dt, p.as_ptr(), p.len(), &initial, o.cast(), dp) });
                } else {
                    let (f, c): (HistoryCore<$t>, HistoryC<$t>) = if r.key == "central_difference" { (core::central_difference::<$t>, $cd) } else { (core::piecewise_exact::<$t>, $pe) };
                    check!(r, at, d, sys().and_then(|s| f(&s, dt, &p, init, &mut out)).map(|()| out.into_iter().flatten().collect()), p.len()*3,
                        ["sys", "dt", "p", "n", "init", "out"], |o, dp| { let p = p.clone(); let initial = init; c(&s, dt, p.as_ptr(), p.len(), &initial, o.cast(), dp) });
                }
            }
            fn spectrum_peak(r: &Row, at: &str, d: &mut Vec<String>) {
                let x = |i| a::<$t>(r, i);
                let peak = r.key == "piecewise_peak";
                let p = record::<$t>(r, count(r, if peak { 3 } else { 2 }));
                if peak {
                    let s = CSdof { omega: x(0), zeta: x(1) };
                    check!(r, at, d, Sdof::new(x(0), x(1)).and_then(|s| core::piecewise_peak(&s, x(2), &p)).map(|v| vec![v]), 1,
                        ["sys", "dt", "p", "n", "out"], |o, dp| { let p = p.clone(); $pp(&s, x(2), p.as_ptr(), p.len(), o, dp) });
                } else {
                    let periods = [x(3)]; let mut out = [[<$t>::ZERO; 3]];
                    check!(r, at, d, core::response_spectrum(&p, x(0), x(1), &periods, &mut out).map(|()| out.into_iter().flatten().collect()), 3,
                        ["ag", "ag_len", "dt", "zeta", "periods", "periods_len", "out"], |o, dp| { let p = p.clone(); let periods = [x(3)]; $rs(p.as_ptr(), p.len(), x(0), x(1), periods.as_ptr(), 1, o.cast(), dp) });
                }
            }
            fn combinations(r: &Row, at: &str, d: &mut Vec<String>) {
                let x = |i| a::<$t>(r, i);
                let count = |i| count(r, i);
                let args: Vec<$t> = r.args.iter().map(|v| <$t>::from_f64(*v)).collect();
                match r.key.as_str() {
                    "modes" => {
                        let n = count(0); let nn = n*n; let k = &args[1..1+nn]; let m = &args[1+nn..];
                        let mut values = vec![<$t>::ZERO; n]; let mut phi = vec![<$t>::ZERO; nn]; let mut work = vec![<$t>::ZERO; core::modes_work_len(n)];
                        check!(r, at, d, core::modes(k, m, n, &mut values, &mut phi, &mut work).map(|()| { values.extend(phi); values }), n+nn,
                            ["k", "m", "n", "omega2", "phi", "work"], |o, dp| {
                                let k = k.to_vec(); let m = m.to_vec();
                                let mut work = vec![<$t>::from_f64(MARK); core::modes_work_len(n)];
                                $mo(k.as_ptr(), m.as_ptr(), n, o, o.add(n), work.as_mut_ptr(), dp)
                            });
                    }
                    "participation" => {
                        let n = count(0); let (m, rest) = args[1..].split_at(n*n); let (phi, iota) = rest.split_at(n);
                        check!(r, at, d, core::participation(m, n, phi, iota).map(|v| v.to_vec()), 2,
                            ["m", "n", "phi", "iota", "out"], |o, dp| { let m = m.to_vec(); let phi = phi.to_vec(); let iota = iota.to_vec(); $pa(m.as_ptr(), n, phi.as_ptr(), iota.as_ptr(), o.cast(), dp) });
                    }
                    "srss" => check!(r, at, d, core::srss(&args).map(|v| vec![v]), 1,
                        ["r", "n", "out"], |o, dp| { let args = args.clone(); $sr(args.as_ptr(), args.len(), o, dp) }),
                    "cqc" => {
                        let (responses, omega) = args[2..].split_at(count(1));
                        check!(r, at, d, core::cqc(responses, omega, x(0)).map(|v| vec![v]), 1,
                            ["r", "r_len", "omega", "omega_len", "zeta", "out"], |o, dp| { let responses = responses.to_vec(); let omega = omega.to_vec(); $cq(responses.as_ptr(), responses.len(), omega.as_ptr(), omega.len(), x(0), o, dp) });
                    }
                    _ => unreachable!(),
                }
            }
        }
    };
}

#[rustfmt::skip]
slices!( slices_f64, f64, rm_dynamics_newmark, rm_dynamics_central_difference, rm_dynamics_piecewise_exact, rm_dynamics_piecewise_peak, rm_dynamics_response_spectrum, rm_dynamics_modes, rm_dynamics_participation, rm_dynamics_srss, rm_dynamics_cqc);
#[rustfmt::skip]
slices!( slices_f32, f32, rm_dynamics_newmark_f32, rm_dynamics_central_difference_f32, rm_dynamics_piecewise_exact_f32, rm_dynamics_piecewise_peak_f32, rm_dynamics_response_spectrum_f32, rm_dynamics_modes_f32, rm_dynamics_participation_f32, rm_dynamics_srss_f32, rm_dynamics_cqc_f32);

#[test]
fn replay_slices_and_account_for_all_named_rows() {
    let mut diffs = Vec::new();
    let files: [(&str, &str, RunSlices); 2] = [
        ("f64", F64_ROWS, slices_f64::run),
        ("f32", F32_ROWS, slices_f32::run),
    ];
    for (file, text, run) in files {
        let mut counts: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let (mut skipped, mut replayed, mut errors, mut scalar) = (0, 0, 0, 0);
        for r in rows(text) {
            let Some(pos) = TABLE.iter().position(|t| t.0 == r.key) else {
                continue;
            };
            if pos < 13 {
                scalar += 1;
                continue;
            }
            let e = counts.entry(r.key.clone()).or_default();
            e.0 += 1;
            e.1 += usize::from(r.error != "-");
            if r.id.starts_with("short_") {
                skipped += 1;
                continue;
            }
            run(&r, &format!("{file} {} {}", r.key, r.id), &mut diffs);
            replayed += 1;
            errors += usize::from(r.error != "-");
        }
        for (key, _, min, err) in TABLE.into_iter().skip(13) {
            let got = counts.get(key).copied().unwrap_or_default();
            assert!(got.0 >= min && got.1 >= err, "{file} {key}: {got:?}");
        }
        let total: usize = counts.values().map(|c| c.0).sum();
        assert_eq!(replayed + skipped, total);
        assert!(replayed >= 693 && errors >= 23 && skipped >= 5 && scalar + replayed >= 1930);
        eprintln!(
            "{file}: slice rows {replayed}, error rows {errors}, short-buffer rows {skipped}, total replayed {}",
            scalar + replayed
        );
    }
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        diffs
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
type RunSlices = fn(&Row, &str, &mut Vec<String>);

type HistoryCore<T> = fn(&Sdof<T>, T, &[T], [T; 2], &mut [[T; 3]]) -> Result<(), Error<T>>;
type HistoryC<T> = unsafe extern "C" fn(
    *const CSdof<T>,
    T,
    *const T,
    usize,
    *const [T; 2],
    *mut [T; 3],
    *mut Detail,
) -> i32;

// Given extension calls, when C runs in either precision, then values and the
// entire initialized detail agree with native execution. These are boundary
// comparisons, not independent oracle values (fresh evidence is below).
macro_rules! extensions {
    ($test:ident, $t:ident) => {
        #[test]
        fn $test() {
            use ricemath_dynamics::{newmark as nm, piecewise as pw, spectrum as sp};
            use ricemath_dynamics_capi::*;
            let mut diffs = Vec::new();
            let sys = Sdof::new(<$t>::from_f64(2.0), <$t>::from_f64(0.05)).unwrap();
            let cs = CSdof { omega: sys.omega, zeta: sys.zeta };
            let (m, k, c, phi, w2, z, gamma) =
                ([<$t>::from_f64(1.0)], [<$t>::from_f64(4.0)], [<$t>::from_f64(0.2)], [<$t>::from_f64(1.0)], [<$t>::from_f64(4.0)], [<$t>::from_f64(0.05)], [<$t>::from_f64(1.0)]);
            let basis = modal::ModalBasis { n: 1, omega2: &w2, phi: &phi, gamma: &gamma };
            let p = [<$t>::from_f64(0.0), <$t>::from_f64(1.0), -<$t>::from_f64(0.5), <$t>::from_f64(0.25)];
            let periods = [<$t>::from_f64(1.1), <$t>::from_f64(2.3)];
            let dt = <$t>::from_f64(0.1);
            macro_rules! compare {
                ($name:literal, $len:expr, $core:expr, $c64:ident, $c32:ident, |$out:ident, $detail:ident, $f:ident| $call:expr) => {
                    go_sized(($name, $name, &[], "-"), $core, &mut diffs, $len, |$out, $detail| {
                        // SAFETY: all inputs and disjoint output/scratch buffers have the export's required lengths.
                        unsafe { let $f = pick!($t, $c64, $c32); $call }
                    });
                };
            }
            compare!("half_sine_pulse_response", 2,
                pulse::half_sine_pulse_response(&sys, 0.7, 0.3).map(|v| v.to_vec()),
                rm_dynamics_half_sine_pulse_response, rm_dynamics_half_sine_pulse_response_f32,
                |o, d, f| f(&cs, 0.7, 0.3, o.cast(), d));
            compare!("triangular_pulse_response", 2,
                pulse::triangular_pulse_response(&sys, 0.7, 0.3).map(|v| v.to_vec()),
                rm_dynamics_triangular_pulse_response, rm_dynamics_triangular_pulse_response_f32,
                |o, d, f| f(&cs, 0.7, 0.3, o.cast(), d));
            compare!("rayleigh_damping_matrix", 1, { let mut out = [0.0; 1]; damping::rayleigh_damping_matrix(0.1, 0.02, &m, &k, 1, &mut out).map(|()| out.to_vec()) },
                rm_dynamics_rayleigh_damping_matrix, rm_dynamics_rayleigh_damping_matrix_f32, |o, d, f| f(0.1, 0.02, m.as_ptr(), k.as_ptr(), 1, o, d));
            compare!("modal_damping_matrix", 1, { let mut out = [0.0; 1]; damping::modal_damping_matrix(&m, &phi, &w2, &z, 1, &mut [0.0; 1], &mut out).map(|()| out.to_vec()) },
                rm_dynamics_modal_damping_matrix, rm_dynamics_modal_damping_matrix_f32, |o, d, f| f(m.as_ptr(), phi.as_ptr(), w2.as_ptr(), z.as_ptr(), 1, [0.0; 1].as_mut_ptr(), o, d));
            compare!("modal_damping_ratios", 1, { let mut out = [0.0; 1]; damping::modal_damping_ratios(&c, &phi, &w2, 1, &mut out).map(|()| out.to_vec()) },
                rm_dynamics_modal_damping_ratios, rm_dynamics_modal_damping_ratios_f32, |o, d, f| f(c.as_ptr(), phi.as_ptr(), w2.as_ptr(), 1, o, d));
            compare!("newmark_bilinear", 16, { let mut out = [[0.0; 4]; 4]; nm::newmark_bilinear(&sys, 0.01, 0.05, dt, &p, &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_newmark_bilinear, rm_dynamics_newmark_bilinear_f32, |o, d, f| f(&cs, 0.01, 0.05, dt, p.as_ptr(), p.len(), o.cast(), d));
            compare!("newmark_mdof", 12, { let mut out = [0.0; 12]; nm::newmark_mdof(nm::MdofMatrices { m: &m, c: &c, k: &k }, 1, dt, &p, [&[0.0], &[0.0]], &mut [0.0; 4], &mut out).map(|()| out.to_vec()) },
                rm_dynamics_newmark_mdof, rm_dynamics_newmark_mdof_f32, |o, d, f| f(m.as_ptr(), c.as_ptr(), k.as_ptr(), 1, dt, p.as_ptr(), p.len(), [0.0].as_ptr(), [0.0].as_ptr(), [0.0; 4].as_mut_ptr(), o, d));
            compare!("energy_history", 16, { let mut out = [[0.0; 4]; 4]; pw::energy_history(&sys, dt, &p, &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_energy_history, rm_dynamics_energy_history_f32, |o, d, f| f(&cs, dt, p.as_ptr(), p.len(), o.cast(), d));
            compare!("input_energy_spectrum", 4, { let mut out = [[0.0; 2]; 2]; pw::input_energy_spectrum(&p, dt, 0.05, &periods, &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_input_energy_spectrum, rm_dynamics_input_energy_spectrum_f32, |o, d, f| f(p.as_ptr(), p.len(), dt, 0.05, periods.as_ptr(), 2, o.cast(), d));
            compare!("modal_time_history", 4, { let mut out = [0.0; 4]; modal::modal_time_history(basis, 0.05, &p, dt, 0, &mut [[0.0; 3]; 4], &mut out).map(|()| out.to_vec()) },
                rm_dynamics_modal_time_history, rm_dynamics_modal_time_history_f32, |o, d, f| f(w2.as_ptr(), phi.as_ptr(), 1, gamma.as_ptr(), 0.05, p.as_ptr(), p.len(), dt, 0, [[0.0; 3]; 4].as_mut_ptr(), o, d));
            compare!("modal_force_frf", 2, { let mut out = [[0.0; 2]; 1]; modal::modal_force_frf(&w2, &phi, 1, 0.05, &gamma, 1.7, &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_modal_force_frf, rm_dynamics_modal_force_frf_f32, |o, d, f| f(w2.as_ptr(), phi.as_ptr(), 1, 0.05, gamma.as_ptr(), 1.7, o.cast(), d));
            compare!("modal_ground_frf", 2, { let mut out = [[0.0; 2]; 1]; modal::modal_ground_frf(basis, 0.05, 1.7, &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_modal_ground_frf, rm_dynamics_modal_ground_frf_f32, |o, d, f| f(w2.as_ptr(), phi.as_ptr(), 1, gamma.as_ptr(), 0.05, 1.7, o.cast(), d));
            compare!("response_spectrum_total", 4, { let mut out = [[0.0; 2]; 2]; sp::response_spectrum_total(&p, dt, 0.05, &periods, &mut [[0.0; 3]; 4], &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_response_spectrum_total, rm_dynamics_response_spectrum_total_f32, |o, d, f| f(p.as_ptr(), p.len(), dt, 0.05, periods.as_ptr(), 2, [[0.0; 3]; 4].as_mut_ptr(), o.cast(), d));
            compare!("ductility_demand", 1, sp::ductility_demand(&sys, 0.1, 0.05, dt, &p, &mut [[0.0; 4]; 4]).map(|v| vec![v]),
                rm_dynamics_ductility_demand, rm_dynamics_ductility_demand_f32, |o, d, f| f(&cs, 0.1, 0.05, dt, p.as_ptr(), p.len(), [[0.0; 4]; 4].as_mut_ptr(), o, d));
            compare!("yield_strength_for_ductility", 1, sp::yield_strength_for_ductility(&sys, 1.0, 0.05, dt, &p, &mut [[0.0; 4]; 4]).map(|v| vec![v]),
                rm_dynamics_yield_strength_for_ductility, rm_dynamics_yield_strength_for_ductility_f32, |o, d, f| f(&cs, 1.0, 0.05, dt, p.as_ptr(), p.len(), [[0.0; 4]; 4].as_mut_ptr(), o, d));
            compare!("constant_ductility_spectrum", 6, { let mut out = [[0.0; 3]; 2]; sp::constant_ductility_spectrum(&p, dt, 0.05, 1.0, 0.05, &periods, &mut [[0.0; 4]; 4], &mut out).map(|()| out.into_iter().flatten().collect()) },
                rm_dynamics_constant_ductility_spectrum, rm_dynamics_constant_ductility_spectrum_f32, |o, d, f| f(p.as_ptr(), p.len(), dt, 0.05, 1.0, 0.05, periods.as_ptr(), 2, [[0.0; 4]; 4].as_mut_ptr(), o.cast(), d));
            assert!(diffs.is_empty(), "{diffs:?}");
            // A zero ground record is a public, reachable NotConverged input.
            let zero = [<$t>::from_f64(0.0); 4];
            for (ag, mu, sweeps) in [(&zero, 2.0, 0_u32), (&p, 1_000_000.0, 199)] {
            let core = sp::yield_strength_for_ductility(&sys, mu, 1.0, dt, ag, &mut [[0.0; 4]; 4]);
            assert!(matches!(core, Err(Error::NotConverged { sweeps: n }) if n == sweeps));
            let mut detail = filled(0x55);
            let mut out = <$t>::from_f64(MARK);
            // SAFETY: valid system, four inputs/scratch rows, scalar output and detail.
            let status = unsafe { pick!($t, rm_dynamics_yield_strength_for_ductility,
                rm_dynamics_yield_strength_for_ductility_f32)(&cs, mu, 1.0, dt,
                ag.as_ptr(), ag.len(), [[0.0; 4]; 4].as_mut_ptr(), &raw mut out, &raw mut detail) };
            // Independent whole-struct expectation: no shared fault_of mapping.
            let mut want = filled(0);
            want.code = 4;
            want.set = 2;
            want.found = u64::from(sweeps);
            assert_eq!(status, 4);
            assert_eq!(detail, want);
            assert_eq!(out, <$t>::from_f64(MARK));
            // SAFETY: same valid inputs and buffers, with an explicitly permitted null detail.
            let again = unsafe { pick!($t, rm_dynamics_yield_strength_for_ductility,
                rm_dynamics_yield_strength_for_ductility_f32)(&cs, mu, 1.0, dt,
                ag.as_ptr(), ag.len(), [[0.0; 4]; 4].as_mut_ptr(), &raw mut out, core::ptr::null_mut()) };
            assert_eq!(again, status);
            assert_eq!(out, <$t>::from_f64(MARK));
            }

        }
    };
}
extensions!(extension_boundary_f64, f64);
extensions!(extension_boundary_f32, f32);

macro_rules! fresh_boundary {
    ($test:ident, $t:ident) => {
        #[test]
        fn $test() {
            let points = include_str!("../../tests/sverif/generated/fresh_points.tsv");
            let mut counts = BTreeMap::new();
            for line in points.lines().filter(|l| !l.starts_with('#')) {
                let fields: Vec<_> = line.split('\t').collect();
                let name = fields[0];
                if !matches!(
                    name,
                    "free_response" | "harmonic_response" | "resonance_peak"
                ) {
                    continue;
                }
                let parse = |s: &str| {
                    s.split(',')
                        .map(|x| x.parse::<f64>().unwrap())
                        .collect::<Vec<_>>()
                };
                let args = parse(fields[1]);
                let want = parse(fields[2]);
                let x = |i: usize| <$t>::from_f64(args[i]);
                let mut out = [<$t>::ZERO; 5];
                let mut detail = filled(0x55);
                let status = match name {
                    "free_response" => {
                        let sys = CSdof {
                            omega: x(0),
                            zeta: x(1),
                        };
                        // SAFETY: valid system, output triple and detail.
                        unsafe {
                            pick!($t, rm_dynamics_free_response, rm_dynamics_free_response_f32)(
                                &sys,
                                x(2),
                                x(3),
                                x(4),
                                out.as_mut_ptr().cast(),
                                &raw mut detail,
                            )
                        }
                    }
                    "harmonic_response" => {
                        // SAFETY: output has five values; detail is writable.
                        unsafe {
                            pick!(
                                $t,
                                rm_dynamics_harmonic_response,
                                rm_dynamics_harmonic_response_f32
                            )(
                                x(0), x(1), out.as_mut_ptr().cast(), &raw mut detail
                            )
                        }
                    }
                    _ => {
                        // SAFETY: output has room for a pair; detail is writable.
                        unsafe {
                            pick!(
                                $t,
                                rm_dynamics_resonance_peak,
                                rm_dynamics_resonance_peak_f32
                            )(x(0), out.as_mut_ptr().cast(), &raw mut detail)
                        }
                    }
                };
                assert_eq!(status, 0, "{line}");
                assert_eq!(detail, filled(0));
                let scales = fresh_scales(name, &args, &want);
                // Given independent O values, require the documented 64 eps scale
                // bound plus min-normal, for every component and both precisions.
                for ((got, want), scale) in out.iter().zip(want).zip(scales) {
                    let bound = 64.0 * <$t>::EPSILON.to_f64() * scale + <$t>::MIN_POSITIVE.to_f64();
                    assert!(
                        (got.to_f64() - want).abs() <= bound,
                        "{line}: {got:?} vs {want}"
                    );
                }
                assert!(out.iter().skip(scales_len(name)).all(|v| *v == <$t>::ZERO));
                *counts.entry(name).or_insert(0) += 1;
            }
            assert_eq!(counts.len(), 3);
            assert!(counts.values().all(|&n| n >= 5), "{counts:?}");
        }
    };
}
fn scales_len(name: &str) -> usize {
    match name {
        "free_response" => 3,
        "harmonic_response" => 5,
        _ => 2,
    }
}
fresh_boundary!(fresh_oracle_boundary_f64, f64);
fresh_boundary!(fresh_oracle_boundary_f32, f32);

fn fresh_scales(name: &str, args: &[f64], want: &[f64]) -> Vec<f64> {
    if name == "free_response" {
        let (w, z) = (args[0], args[1]);
        let base = (args[2].abs() + args[3].abs() / w) * (1.0 + w * args[4]);
        vec![
            base,
            base * (w + 2.0 * z * w),
            base * (w * w + 2.0 * z * w * w),
        ]
    } else {
        vec![want.iter().fold(0.0_f64, |a, b| a.max(b.abs())); want.len()]
    }
}

#[test]
fn c_work_lengths_match_native() {
    for n in [0, 1, 3, 7] {
        assert_eq!(
            ricemath_dynamics_capi::rm_dynamics_modes_work_len(n),
            ricemath_dynamics::modes_work_len(n)
        );
        assert_eq!(
            ricemath_dynamics_capi::rm_dynamics_newmark_mdof_work_len(n),
            ricemath_dynamics::newmark::newmark_mdof_work_len(n)
        );
    }
}
