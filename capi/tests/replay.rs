//! Replay of the scalar fixture rows through the exported C functions (f64 and f32): the bits
//! must equal the core, and an error must give the code of an explicit table.
#![cfg(test)]

use core::ffi::c_char;
use std::collections::BTreeMap;

use ricemath_dynamics::{Error, Float, Sdof, damping, free_response, harmonic, modal, pulse};
use ricemath_dynamics_capi::{RmDynamicsErrorDetail as Detail, RmDynamicsSdof as CSdof, fault_of};

const F64_ROWS: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32_ROWS: &str = include_str!("../../tests/fixtures/cases_f32.tsv");
const COLUMNS: &str = "function\tmethod\tcase\targs\trecord\tindex\terror\to\tscale\tk\tx";
const MARK: f64 = 1234.5;
/// Slots of the output buffer: the longest result has five values.
const SLOTS: usize = 5;

/// Error names of each function with the 0-based position in the C parameter list (`None`:
/// a computed value that belongs to no argument). Kind numbers: `InvalidInput` 1, `Unstable` 2,
/// `NotPositiveDefinite` 3, `NotConverged` 4; a position adds `256 * (position + 1)`.
type Names = &'static [(&'static str, Option<i32>)];
const TABLE: [(&str, Names); 13] = [
    (
        "sdof mks",
        &[("m", Some(0)), ("k", Some(1)), ("c", Some(2))],
    ),
    ("sdof period", &[("period", Some(0)), ("zeta", Some(1))]),
    (
        "free_response",
        &[
            ("omega", Some(0)),
            ("zeta", Some(0)),
            ("u0", Some(1)),
            ("v0", Some(2)),
            ("t", Some(3)),
        ],
    ),
    (
        "step_response",
        &[("omega", Some(0)), ("zeta", Some(0)), ("t", Some(1))],
    ),
    (
        "rectangular_pulse_response",
        &[
            ("omega", Some(0)),
            ("zeta", Some(0)),
            ("td", Some(1)),
            ("t", Some(2)),
        ],
    ),
    (
        "ramp_step_response",
        &[
            ("omega", Some(0)),
            ("zeta", Some(0)),
            ("tr", Some(1)),
            ("t", Some(2)),
        ],
    ),
    ("harmonic_response", &[("zeta", Some(0)), ("r", Some(1))]),
    ("resonance_peak", &[("zeta", Some(0))]),
    (
        "rayleigh_coefficients",
        &[
            ("omega_i", Some(0)),
            ("omega_j", Some(1)),
            ("zeta_i", Some(2)),
            ("zeta_j", Some(3)),
        ],
    ),
    (
        "rayleigh_ratio",
        &[("a0", Some(0)), ("a1", Some(1)), ("omega", Some(2))],
    ),
    (
        "zeta_from_decay",
        &[
            ("u_first", Some(0)),
            ("u_last", Some(1)),
            ("cycles", Some(2)),
        ],
    ),
    ("zeta_from_half_power", &[("f1", Some(0)), ("f2", Some(1))]),
    ("cqc_correlation", &[("beta", Some(0)), ("zeta", Some(1))]),
];
/// Minimum rows and error rows of each pair, the same in both files.
const MINIMUM: [(&str, usize, usize); 13] = [
    ("sdof mks", 36, 4),
    ("sdof period", 6, 2),
    ("free_response", 605, 5),
    ("harmonic_response", 279, 4),
    ("resonance_peak", 15, 1),
    ("step_response", 49, 1),
    ("rectangular_pulse_response", 97, 1),
    ("ramp_step_response", 97, 1),
    ("rayleigh_coefficients", 14, 4),
    ("rayleigh_ratio", 4, 1),
    ("zeta_from_decay", 8, 3),
    ("zeta_from_half_power", 7, 3),
    ("cqc_correlation", 20, 2),
];

/// A float type with the bits of its value.
trait Num: Float {
    /// The bits, widened to 64.
    fn bits(self) -> u64;
}
impl Num for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Num for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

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
            let args = f[3].split(',').filter(|s| !s.is_empty());
            let key = if f[0] == "sdof" {
                format!("sdof {}", f[1])
            } else {
                f[0].to_string()
            };
            Row {
                key,
                case: f[2].to_string(),
                index: f[5].to_string(),
                error: f[6].to_string(),
                args: args
                    .map(|s| s.parse().unwrap_or_else(|e| panic!("{s}: {e}")))
                    .collect(),
            }
        })
        .collect()
}
fn a<T: Num>(r: &Row, i: usize) -> T {
    T::from_f64(r.args.get(i).copied().unwrap_or(f64::NAN))
}
fn n(r: &Row, i: usize) -> u32 {
    let v = r.args.get(i).copied().unwrap_or(0.0);
    u32::try_from(format!("{v}").parse::<usize>().unwrap_or(0)).unwrap_or(0)
}

const ZERO: Detail = Detail {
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
/// A detail that holds other data than zero, so a call that leaves it alone is seen.
const DIRTY: Detail = Detail {
    code: 99,
    set: 0xff,
    expected: u64::MAX,
    found: 77,
    index: 88,
    expected_value: 1.5,
    found_value: 2.5,
    field: [0x55; 32],
    reason: [0x66; 128],
};

/// The name of the error as the `error` column writes it.
fn error_name<T>(e: &Error<T>) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::Unstable { .. } => "Unstable".into(),
        Error::NotPositiveDefinite { .. } => "NotPositiveDefinite".into(),
        Error::NotConverged { .. } => "NotConverged".into(),
        _ => "unknown".into(),
    }
}
/// The code that the table gives, not the lookup of the library.
fn expected<T>(key: &str, e: &Error<T>) -> Result<i32, String> {
    match e {
        Error::InvalidInput { name, .. } => TABLE
            .iter()
            .find(|(k, _)| *k == key)
            .and_then(|(_, names)| names.iter().find(|(nm, _)| nm == name))
            .map(|(_, pos)| 1 + pos.map_or(0, |p| 256 * (p + 1)))
            .ok_or_else(|| format!("the error name {name} is not in the table")),
        Error::Unstable { .. } => Ok(2),
        Error::NotPositiveDefinite { .. } => Ok(3),
        Error::NotConverged { .. } => Ok(4),
        _ => Err("an unknown error variant".into()),
    }
}
fn bits_of<T: Num>(v: &[T]) -> Vec<u64> {
    (0..SLOTS)
        .map(|i| v.get(i).map_or(T::from_f64(MARK).bits(), |x| x.bits()))
        .collect()
}

/// Calls the C function through `call` and compares it with the core result `core`. Each
/// difference goes to `diffs`. Gives the values of an `Ok` row.
fn go<T: Num>(
    at: &str,
    key: &str,
    names: &[&str],
    core: Result<Vec<T>, Error<T>>,
    diffs: &mut Vec<String>,
    call: impl Fn(*mut [T; SLOTS], *mut Detail) -> i32,
    error_column: &str,
) {
    let marker = [T::from_f64(MARK); SLOTS];
    let (mut out, mut detail) = (marker, DIRTY);
    let code = call(&raw mut out, &raw mut detail);
    let got = bits_of(&out);
    let mut bad = |what: String| diffs.push(format!("{at}: {what}"));
    match core {
        Ok(v) => {
            if error_column != "-" || code != 0 || detail != ZERO || got != bits_of(&v) {
                bad(format!(
                    "value: code {code}, bits {got:?}, want {:?}",
                    bits_of(&v)
                ));
            }
        }
        Err(e) => {
            if error_name(&e) != error_column {
                bad(format!(
                    "the core error {} differs from the column {error_column}",
                    error_name(&e)
                ));
            }
            match expected(key, &e) {
                Ok(want) if want == code => {}
                other => bad(format!("code {code}, table {other:?}")),
            }
            if got != bits_of::<T>(&[]) {
                bad("the output lost its marker".into());
            }
            if detail != fault_of(&e, names).detail() {
                bad("detail differs from the fault of the core".into());
            }
            let mut again = marker;
            if call(&raw mut again, core::ptr::null_mut()) != code
                || bits_of(&again) != bits_of::<T>(&[])
            {
                bad("a null detail changes the code or the output".into());
            }
        }
    }
}

type Make<T> = unsafe extern "C" fn(T, T, T, *mut CSdof<T>, *mut Detail) -> i32;
type Get<T> = unsafe extern "C" fn(*const CSdof<T>, *mut T, *mut Detail) -> i32;
/// `sdof mks`: three C calls (the system, its period, its damped omega).
fn mks<T: Num>(
    r: &Row,
    at: &str,
    d: &mut Vec<String>,
    make: Make<T>,
    period: Get<T>,
    damped: Get<T>,
) {
    let (m, k, c) = (a::<T>(r, 0), a::<T>(r, 1), a::<T>(r, 2));
    let sys = Sdof::from_mass_stiffness(m, k, c);
    let all = sys
        .as_ref()
        .ok()
        .map(|s| (s.omega, s.zeta, s.period(), s.damped_omega()));
    let core = sys.map(|s| vec![s.omega, s.zeta]);
    go(
        at,
        "sdof mks",
        &["m", "k", "c", "out"],
        core,
        d,
        |o, dp| {
            // SAFETY: valid output buffer of five values and a valid detail.
            unsafe { make(m, k, c, o.cast(), dp) }
        },
        &r.error,
    );
    let Some((omega, zeta, p, w)) = all else {
        return;
    };
    let s = CSdof { omega, zeta };
    let names = ["sys", "out"];
    go(
        at,
        "sdof mks",
        &names,
        Ok(vec![p]),
        d,
        |o, dp| {
            // SAFETY: valid system, output buffer and detail.
            unsafe { period(&raw const s, o.cast(), dp) }
        },
        "-",
    );
    go(
        at,
        "sdof mks",
        &names,
        Ok(vec![w]),
        d,
        |o, dp| {
            // SAFETY: valid system, output buffer and detail.
            unsafe { damped(&raw const s, o.cast(), dp) }
        },
        "-",
    );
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
        mks::<$t>($r, $at, $d, pick!($t, $c1, $c1b), pick!($t, $c2, $c2b), pick!($t, $c3, $c3b))
    };
    (@period $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $c:ident $cb:ident) => {{
        let core = Sdof::from_period(a::<$t>($r, 0), a::<$t>($r, 1)).map(|s| vec![s.omega, s.zeta]);
        go($at, $key, &["period", "zeta", "out"], core, $d, |o, dp| {
            // SAFETY: valid output buffer and detail.
            unsafe { pick!($t, $c, $cb)(a::<$t>($r, 0), a::<$t>($r, 1), o.cast(), dp) }
        }, &$r.error);
    }};
    (@direct $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $core:path, $c:ident $cb:ident,
        $names:expr, [$($k:ident $i:literal),*], $wrap:expr) => {{
        let core = $core($(arg!($k, $t, $r, $i)),*).map($wrap);
        go($at, $key, &$names, core, $d, |o, dp| {
            // SAFETY: valid output buffer and detail.
            unsafe { pick!($t, $c, $cb)($(arg!($k, $t, $r, $i),)* o.cast(), dp) }
        }, &$r.error);
    }};
    (@system $t:ident, $r:ident, $at:ident, $d:ident, $key:literal, $core:path, $c:ident $cb:ident,
        $names:expr, [$($i:literal),*], $wrap:expr) => {{
        let core = Sdof::new(a::<$t>($r, 0), a::<$t>($r, 1))
            .and_then(|s| $core(&s, $(a::<$t>($r, $i)),*)).map($wrap);
        let s = CSdof { omega: a::<$t>($r, 0), zeta: a::<$t>($r, 1) };
        go($at, $key, &$names, core, $d, |o, dp| {
            // SAFETY: valid system, output buffer and detail.
            unsafe { pick!($t, $c, $cb)(&raw const s, $(a::<$t>($r, $i),)* o.cast(), dp) }
        }, &$r.error);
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
        for (key, rows_min, errors_min) in MINIMUM {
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
    assert!(
        diffs.is_empty(),
        "{} differences, first 20:\n{}",
        diffs.len(),
        diffs
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
