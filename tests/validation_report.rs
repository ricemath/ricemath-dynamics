//! The validation report: the replay of every (function, method) pair of the plan, f64 then
//! f32, compared with `docs/validation-report.json`. `DYN_WRITE_REPORT=1` writes the file.

mod common;

use core::fmt::Write as _;
use std::fs;
use std::path::Path;

use common::{Case, Report};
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
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("DYN_WRITE_REPORT").is_ok_and(|v| v == "1") {
        fs::write(&path, &report).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        return;
    }
    let committed = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(
        committed,
        report.lines().take(12).collect::<Vec<_>>().join("\n"),
        "docs/validation-report.json differs from the measured report; \
         DYN_WRITE_REPORT=1 writes it"
    );
}
