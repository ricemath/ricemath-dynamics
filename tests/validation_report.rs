//! The validation report: the replay of every (function, method) pair of the plan, f64 then
//! f32, compared with `docs/validation-report.json`. `DYN_WRITE_REPORT=1` writes the file.

mod common;

use core::fmt::Write as _;
use std::fs;
use std::path::Path;

use common::{Case, Report};
use ricemath_dynamics::damping::{
    modal_damping_matrix, modal_damping_ratios, rayleigh_damping_matrix,
};
use ricemath_dynamics::modal::{ModalBasis, modal_force_frf, modal_ground_frf, modal_time_history};
use ricemath_dynamics::newmark::{MdofMatrices, newmark_bilinear, newmark_mdof};
use ricemath_dynamics::piecewise::{energy_history, input_energy_spectrum};
use ricemath_dynamics::pulse::{half_sine_pulse_response, triangular_pulse_response};
use ricemath_dynamics::spectrum::{
    constant_ductility_spectrum, ductility_demand, yield_strength_for_ductility,
};
use ricemath_dynamics::{
    Error, Float, Sdof, central_difference, cqc, cqc_correlation, free_response, harmonic_response,
    modes, modes_work_len, newmark, participation, piecewise_exact, piecewise_peak,
    ramp_step_response, rayleigh_coefficients, rayleigh_ratio, rectangular_pulse_response,
    resonance_peak, response_spectrum, srss, step_response, zeta_from_decay, zeta_from_half_power,
};

type Values<T> = Result<Vec<T>, Error<T>>;

fn mks<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::from_mass_stiffness(c.arg(0), c.arg(1), c.arg(2))?;
    Ok(vec![s.omega, s.zeta, s.period(), s.damped_omega()])
}

fn period<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::from_period(c.arg(0), c.arg(1))?;
    Ok(vec![s.omega])
}

fn free<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(free_response(&s, c.arg(2), c.arg(3), c.arg(4))?.to_vec())
}

fn harmonic<T: Float>(c: &Case) -> Values<T> {
    Ok(harmonic_response(c.arg(0), c.arg(1))?.to_vec())
}

fn resonance<T: Float>(c: &Case) -> Values<T> {
    Ok(resonance_peak(c.arg(0))?.to_vec())
}

fn step<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(step_response(&s, c.arg(2))?.to_vec())
}

fn rectangular<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(rectangular_pulse_response(&s, c.arg(2), c.arg(3))?.to_vec())
}

fn ramp<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    Ok(ramp_step_response(&s, c.arg(2), c.arg(3))?.to_vec())
}

fn newmark_history<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let n = c.count(7);
    let p = c.record::<T>(n);
    let len = if c.short() { n.saturating_sub(1) } else { n };
    let mut out = vec![[T::ZERO; 3]; len];
    let init = [c.arg(5), c.arg(6)];
    newmark(&s, c.arg(2), c.arg(3), c.arg(4), &p, init, &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

fn central<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let n = c.count(5);
    let p = c.record::<T>(n);
    let rows = if c.short() { n - 1 } else { n };
    let mut out = vec![[T::ZERO; 3]; rows];
    central_difference(&s, c.arg(2), &p, [c.arg(3), c.arg(4)], &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

fn exact<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let n = c.count(5);
    let p = c.record::<T>(n);
    let rows = if c.short() { n - 1 } else { n };
    let mut out = vec![[T::ZERO; 3]; rows];
    piecewise_exact(&s, c.arg(2), &p, [c.arg(3), c.arg(4)], &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

fn exact_peak<T: Float>(c: &Case) -> Values<T> {
    let s = Sdof::new(c.arg(0), c.arg(1))?;
    let p = c.record::<T>(c.count(3));
    Ok(vec![piecewise_peak(&s, c.arg(2), &p)?])
}

fn spectrum<T: Float>(c: &Case) -> Values<T> {
    let n = c.count(2);
    let ag = c.record::<T>(n);
    let periods = [c.arg::<T>(3)];
    let rows = usize::from(!c.short());
    let mut out = vec![[T::ZERO; 3]; rows];
    response_spectrum(&ag, c.arg(0), c.arg(1), &periods, &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

fn coefficients<T: Float>(c: &Case) -> Values<T> {
    Ok(rayleigh_coefficients(c.arg(0), c.arg(1), c.arg(2), c.arg(3))?.to_vec())
}

fn ratio<T: Float>(c: &Case) -> Values<T> {
    Ok(vec![rayleigh_ratio(c.arg(0), c.arg(1), c.arg(2))?])
}

fn decay<T: Float>(c: &Case) -> Values<T> {
    let cycles = u32::try_from(c.count(2)).unwrap_or(0);
    Ok(vec![zeta_from_decay(c.arg(0), c.arg(1), cycles)?])
}

fn half_power<T: Float>(c: &Case) -> Values<T> {
    Ok(vec![zeta_from_half_power(c.arg(0), c.arg(1))?])
}

fn eigen<T: Float>(c: &Case) -> Values<T> {
    let n = c.count(0);
    let a = c.args::<T>(1);
    let k = a.get(..n * n).unwrap_or(&[]);
    let m = a.get(n * n..2 * n * n).unwrap_or(&[]);
    let mut values = vec![T::ZERO; n];
    let mut phi = vec![T::ZERO; n * n];
    let mut work = vec![T::ZERO; modes_work_len(n) - usize::from(c.short())];
    modes(k, m, n, &mut values, &mut phi, &mut work)?;
    values.extend(phi);
    Ok(values)
}

fn part<T: Float>(c: &Case) -> Values<T> {
    let n = c.count(0);
    let a = c.args::<T>(1);
    let (m, rest) = a.split_at(n * n);
    let (phi, iota) = rest.split_at(n);
    Ok(participation(m, n, phi, iota)?.to_vec())
}

fn root_sum<T: Float>(c: &Case) -> Values<T> {
    Ok(vec![srss(&c.args::<T>(0))?])
}

fn correlation<T: Float>(c: &Case) -> Values<T> {
    Ok(vec![cqc_correlation(c.arg(0), c.arg(1))?])
}

fn combination<T: Float>(c: &Case) -> Values<T> {
    let n = c.count(1);
    let a = c.args::<T>(2);
    let (r, omega) = a.split_at(n);
    Ok(vec![cqc(r, omega, c.arg(0))?])
}

/// Replays one pair of `common::PLAN` in the type `T` with the closure of its function.
fn run<T: Float>(function: &str, method: &str) -> Report {
    let closure: fn(&Case) -> Values<T> = match (function, method) {
        ("sdof", "mks") => mks,
        ("sdof", "period") => period,
        ("free_response", _) => free,
        ("harmonic_response", _) => harmonic,
        ("resonance_peak", _) => resonance,
        ("step_response", _) => step,
        ("rectangular_pulse_response", _) => rectangular,
        ("ramp_step_response", _) => ramp,
        ("newmark", _) => newmark_history,
        ("central_difference", _) => central,
        ("piecewise_exact", _) => exact,
        ("piecewise_peak", _) => exact_peak,
        ("response_spectrum", _) => spectrum,
        ("rayleigh_coefficients", _) => coefficients,
        ("rayleigh_ratio", _) => ratio,
        ("zeta_from_decay", _) => decay,
        ("zeta_from_half_power", _) => half_power,
        ("modes", _) => eigen,
        ("participation", _) => part,
        ("srss", _) => root_sum,
        ("cqc_correlation", _) => correlation,
        ("cqc", _) => combination,
        _ => panic!("no closure for {function} {method}"),
    };
    common::replay::<T, _>(function, method, closure)
}

/// The functions after the plan pairs, in the order of the report. Their rows are in the files of
/// `tests/data/`, each read as the test of the function reads it.
const EXTRA: [&str; 15] = [
    "modal_damping_matrix",
    "modal_damping_ratios",
    "rayleigh_damping_matrix",
    "modal_force_frf",
    "modal_ground_frf",
    "modal_time_history",
    "newmark_bilinear",
    "newmark_mdof",
    "energy_history",
    "input_energy_spectrum",
    "half_sine_pulse_response",
    "triangular_pulse_response",
    "constant_ductility_spectrum",
    "ductility_demand",
    "yield_strength_for_ductility",
];

const RECORDS: &str = include_str!("fixtures/records.tsv");

fn num<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}

fn list<T: Float>(field: &str) -> Vec<T> {
    field.split(',').map(num).collect()
}

fn record<T: Float>(name: &str) -> Vec<T> {
    let values = RECORDS
        .lines()
        .find_map(|l| l.strip_prefix(name)?.strip_prefix('\t'));
    list(values.unwrap())
}

fn count<T: Float>(v: T) -> usize {
    v.to_f64().to_string().parse().unwrap_or(usize::MAX)
}

/// The columns of a fixture file: the value index, the error and the first of `o scale k x`.
#[derive(Clone, Copy)]
struct Layout {
    idx: usize,
    err: usize,
    o: usize,
}

const WIDE: Layout = Layout {
    idx: 5,
    err: 6,
    o: 7,
};

/// True when the error is the one that the column `error` names.
fn error_is<T>(want: &str, got: &Error<T>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => matches!(got, Error::NotPositiveDefinite { .. }) && want.starts_with("NotPos"),
    }
}

/// Replays the rows of `function` in one fixture text: O check `|y - o| <= k eps scale`; X check
/// `|y - x| <= bound + |x - o|`, or `bound + slack scale` when `slack` is given.
fn scan<T: Float>(
    text: &str,
    function: &str,
    l: Layout,
    slack: Option<f64>,
    run: impl Fn(&[&str]) -> Values<T>,
) -> Report {
    let eps = T::EPSILON.to_f64();
    let mut r = Report::default();
    let mut fails = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != function {
            continue;
        }
        r.rows += 1;
        let got = run(&f);
        if f[l.err] != "-" {
            r.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_is(f[l.err], e)) {
                fails.push(format!("{line}: want {}", f[l.err]));
            }
            continue;
        }
        let Ok(v) = got else {
            fails.push(format!("{line}: unexpected error"));
            continue;
        };
        let n = |i: usize| f[i].parse::<f64>().unwrap();
        let (o, scale, k) = (n(l.o), n(l.o + 1), n(l.o + 2));
        let y = v[f[l.idx].parse::<usize>().unwrap()].to_f64();
        let bound = k * eps * scale;
        r.worst = r.worst.max((y - o).abs() / (eps * scale));
        if (y - o).abs() > bound || y.is_nan() {
            fails.push(format!("{line}: O got {y:e}"));
        }
        if f[l.o + 3] != "-" {
            r.x_rows += 1;
            let x = n(l.o + 3);
            let extra = slack.map_or((x - o).abs(), |s| s * scale);
            if (y - x).abs() > bound + extra {
                fails.push(format!("{line}: X got {y:e}"));
            }
        }
    }
    assert!(r.rows > 0, "no rows of {function}");
    assert!(fails.is_empty(), "{function}: {}", fails.join("\n"));
    r
}

fn damping_row<T: Float>(f: &[&str]) -> Values<T> {
    let n: usize = f[2].parse().unwrap();
    let a: Vec<Vec<T>> = f[3].split(';').map(list).collect();
    let (mut out, mut work) = (vec![T::ZERO; n * n + 1], vec![T::ZERO; n * n + 1]);
    match f[0] {
        "rayleigh_damping_matrix" => {
            rayleigh_damping_matrix(a[0][0], a[0][1], &a[1], &a[2], n, &mut out)
        }
        "modal_damping_matrix" => {
            modal_damping_matrix(&a[1], &a[3], &a[4], &a[5], n, &mut work, &mut out)
        }
        _ => modal_damping_ratios(&a[6], &a[3], &a[4], n, &mut out),
    }?;
    Ok(out)
}

fn frf_row<T: Float>(f: &[&str]) -> Values<T> {
    let a: Vec<T> = list(f[3]);
    let n = count(a[0]);
    let (e, tail) = a[3..].split_at(n.max(1));
    let (phi, tail) = tail.split_at(n.max(1).pow(2));
    let (gamma, force) = tail.split_at(n.max(1));
    let e = &e[..if f[2] == "short_e" { 0 } else { e.len() }];
    let phi = &phi[..if f[2] == "short_phi" { 0 } else { phi.len() }];
    let force = &force[..if f[2] == "short_load" { 0 } else { force.len() }];
    let mut out = vec![[T::ONE; 2]; if f[2] == "short_out" { 0 } else { n + 1 }];
    if f[0] == "modal_force_frf" {
        modal_force_frf(e, phi, n, a[1], force, a[2], &mut out)?;
    } else {
        let basis = ModalBasis {
            omega2: e,
            phi,
            n,
            gamma,
        };
        modal_ground_frf(basis, a[1], a[2], &mut out)?;
    }
    Ok(out.into_iter().flatten().collect())
}

fn history_row<T: Float>(f: &[&str]) -> Values<T> {
    let (case, a): (&str, Vec<T>) = (f[2], list(f[3]));
    let (n, dof, samples) = (count(a[0]), count(a[1]), count(a[4]));
    let v = a.get(5..).unwrap_or(&[]);
    let m = (1..16).find(|m| m * (m + 2) == v.len()).unwrap();
    let (omega2, rest) = v.split_at(m);
    let (phi, gamma) = rest.split_at(m * m);
    let cut = |s: &str, len: usize| len - usize::from(case.strip_prefix("short_") == Some(s));
    let basis = ModalBasis {
        omega2: &omega2[..cut("omega2", m)],
        phi: &phi[..cut("phi", m * m)],
        n,
        gamma: &gamma[..cut("gamma", m)],
    };
    let mut ag: Vec<T> = record(f[4]);
    ag.truncate(samples);
    if case == "nan_ag" {
        ag[1] = T::NAN;
    }
    let mut work = vec![[T::ZERO; 3]; cut("work", samples.max(1))];
    let mut out = vec![T::ZERO; cut("out", samples.max(1))];
    modal_time_history(basis, a[2], &ag, a[3], dof, &mut work, &mut out)?;
    Ok(out)
}

fn bilinear_row<T: Float>(f: &[&str]) -> Values<T> {
    let a: Vec<T> = list(f[3]);
    let s = Sdof::new(a[0], a[1])?;
    let p = &a[5..];
    let len = if f[2] == "short_out" {
        p.len() - 1
    } else {
        p.len() + 1
    };
    let mut out = vec![[T::from_f64(123.0); 4]; len];
    newmark_bilinear(&s, a[2], a[3], a[4], p, &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

fn mdof_row<T: Float>(f: &[&str]) -> Values<T> {
    let a: Vec<T> = list(f[3]);
    let mut input = &a[10..];
    let [m, c, k, u, v, p] = core::array::from_fn(|i| {
        let (head, tail) = input.split_at(count(a[i + 4]));
        input = tail;
        head
    });
    let (mut work, mut out) = (vec![T::ONE; count(a[2])], vec![T::ONE; count(a[3])]);
    newmark_mdof(
        MdofMatrices { m, c, k },
        count(a[0]),
        a[1],
        p,
        [u, v],
        &mut work,
        &mut out,
    )?;
    Ok(out)
}

fn energy_row<T: Float>(f: &[&str]) -> Values<T> {
    let a: Vec<T> = list(f[2]);
    let short = usize::from(f[1] == "short_out");
    let n = count(a[if f[0] == "energy_history" { 3 } else { 2 }]);
    let mut ag: Vec<T> = record(f[3]);
    ag.truncate(n);
    if f[1] == "nan_ag" {
        ag[1] = T::NAN;
    }
    if f[0] == "energy_history" {
        let sys = Sdof::new(a[0], a[1])?;
        let mut out = vec![[T::ZERO; 4]; n.saturating_sub(short)];
        energy_history(&sys, a[2], &ag, &mut out)?;
        return Ok(out.into_iter().flatten().collect());
    }
    let periods = a.get(3..).unwrap_or(&[]);
    let mut out = vec![[T::ZERO; 2]; periods.len().saturating_sub(short)];
    input_energy_spectrum(&ag, a[1], a[0], periods, &mut out)?;
    Ok(out.into_iter().flatten().collect())
}

fn ductility_row<T: Float>(f: &[&str]) -> Values<T> {
    let a: Vec<T> = list(f[3]);
    let sys = Sdof::new(a[0], a[1])?;
    let ag = &a[5..a.len() - 1];
    let mut work = vec![[T::ZERO; 4]; ag.len() + 1];
    if f[0] == "constant_ductility_spectrum" {
        let mut out = [[T::ZERO; 3]; 1];
        constant_ductility_spectrum(ag, a[4], a[1], a[2], a[3], &[a[0]], &mut work, &mut out)?;
        return Ok(out[0].to_vec());
    }
    let v = if f[0] == "ductility_demand" {
        ductility_demand(&sys, a[a.len() - 1], a[3], a[4], ag, &mut work)?
    } else {
        yield_strength_for_ductility(&sys, a[2], a[3], a[4], ag, &mut work)?
    };
    Ok(vec![v])
}

/// The pulse rows: `function method case args error u v scale k s x`; method `O` rows have
/// values, the others an error.
fn pulse<T: Float>(function: &str, text: &str) -> Report {
    let eps = T::EPSILON.to_f64();
    let mut r = Report::default();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != function {
            continue;
        }
        r.rows += 1;
        let a: Vec<T> = list(f[3]);
        let result = Sdof::new(a[0], a[1]).and_then(|sys| {
            if function == "half_sine_pulse_response" {
                half_sine_pulse_response(&sys, a[2], a[3])
            } else {
                triangular_pulse_response(&sys, a[2], a[3])
            }
        });
        if let Some(name) = f[4].strip_prefix("InvalidInput:") {
            r.error_rows += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name),
                "{line}"
            );
            continue;
        }
        let n: Vec<f64> = f[5..11].iter().map(|s| s.parse().unwrap()).collect();
        r.x_rows += 1;
        for (y, o) in result.unwrap().iter().zip(&n[..2]) {
            let err = (y.to_f64() - o).abs();
            r.worst = r.worst.max(err / (eps * n[2]));
            assert!(err <= n[3] * eps * n[2], "{line}: {}", y.to_f64());
        }
    }
    assert!(r.rows > 0, "no rows of {function}");
    r
}

/// Replays one function of `EXTRA` in the type `T`.
fn run_extra<T: Float>(function: &str) -> Report {
    let tsv = |a: &'static str, b: &'static str| if T::MANTISSA_DIGITS == 53 { a } else { b };
    let damping = tsv(
        include_str!("data/damping_matrix.tsv"),
        include_str!("data/damping_matrix_f32.tsv"),
    );
    let frf = tsv(
        include_str!("data/modal_frf.tsv"),
        include_str!("data/modal_frf_f32.tsv"),
    );
    let hist = tsv(
        include_str!("data/modal_history.tsv"),
        include_str!("data/modal_history_f32.tsv"),
    );
    let ep = tsv(
        include_str!("data/elastoplastic.tsv"),
        include_str!("data/elastoplastic_f32.tsv"),
    );
    let mdof = tsv(
        include_str!("data/newmark_mdof.tsv"),
        include_str!("data/newmark_mdof_f32.tsv"),
    );
    let energy = tsv(
        include_str!("data/energy.tsv"),
        include_str!("data/energy_f32.tsv"),
    );
    let shapes = tsv(
        include_str!("data/pulse_shapes.tsv"),
        include_str!("data/pulse_shapes_f32.tsv"),
    );
    let duct = tsv(
        include_str!("data/ductility.tsv"),
        include_str!("data/ductility_f32.tsv"),
    );
    let narrow = Layout {
        idx: 4,
        err: 5,
        o: 6,
    };
    match function {
        "modal_damping_matrix" | "modal_damping_ratios" | "rayleigh_damping_matrix" => {
            scan::<T>(damping, function, WIDE, None, damping_row)
        }
        "modal_force_frf" | "modal_ground_frf" => scan::<T>(frf, function, WIDE, None, frf_row),
        "modal_time_history" => scan::<T>(hist, function, WIDE, None, history_row),
        "newmark_bilinear" => scan::<T>(ep, function, WIDE, None, bilinear_row),
        "newmark_mdof" => scan::<T>(mdof, function, WIDE, Some(0.001), mdof_row),
        "energy_history" | "input_energy_spectrum" => {
            scan::<T>(energy, function, narrow, None, energy_row)
        }
        "half_sine_pulse_response" | "triangular_pulse_response" => pulse::<T>(function, shapes),
        // The X column of these rows is checked by the test of the function (inverse problem).
        _ => scan::<T>(duct, function, WIDE, Some(f64::INFINITY), ductility_row),
    }
}

/// One JSON line of the report, with a fixed order of keys.
fn line(report: &mut String, function: &str, method: &str, kind: &str, r: Report) {
    writeln!(
        report,
        "{{\"function\":\"{function}\",\"method\":\"{method}\",\"type\":\"{kind}\",\
         \"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
    .unwrap();
}

#[test]
fn report_equals_the_committed_file() {
    let mut report = String::new();
    for (function, method) in common::PLAN {
        let a = run::<f64>(function, method);
        line(&mut report, function, method, "f64", a);
        let b = run::<f32>(function, method);
        line(&mut report, function, method, "f32", b);
    }
    for function in EXTRA {
        let a = run_extra::<f64>(function);
        line(&mut report, function, "-", "f64", a);
        let b = run_extra::<f32>(function);
        line(&mut report, function, "-", "f32", b);
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("DYN_WRITE_REPORT").is_ok_and(|v| v == "1") {
        fs::write(&path, &report).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        return;
    }
    let committed = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(
        committed, report,
        "docs/validation-report.json differs from the measured report; \
         DYN_WRITE_REPORT=1 writes it"
    );
}
