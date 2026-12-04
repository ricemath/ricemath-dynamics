//! Emit native call results for every fixture operation expressible by the call protocol.
use ricemath_dynamics::Float;
use ricemath_dynamics_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
type ResultOf<T> = Result<T, Box<dyn core::error::Error>>;
const RECORDS: &str = include_str!("../../tests/fixtures/records.tsv");
macro_rules! tables {
    ($($name:literal),*) => { [$(($name, include_str!(concat!("../../tests/", $name)))),*] };
}
const TABLES: [(&str, &str); 20] = tables![
    "fixtures/cases.tsv",
    "fixtures/cases_f32.tsv",
    "data/damping_matrix.tsv",
    "data/damping_matrix_f32.tsv",
    "data/ductility.tsv",
    "data/ductility_f32.tsv",
    "data/elastoplastic.tsv",
    "data/elastoplastic_f32.tsv",
    "data/energy.tsv",
    "data/energy_f32.tsv",
    "data/modal_frf.tsv",
    "data/modal_frf_f32.tsv",
    "data/modal_history.tsv",
    "data/modal_history_f32.tsv",
    "data/newmark_mdof.tsv",
    "data/newmark_mdof_f32.tsv",
    "data/pulse_shapes.tsv",
    "data/pulse_shapes_f32.tsv",
    "data/spectrum_total.tsv",
    "data/spectrum_total_f32.tsv"
];
fn at<T>(s: &[T], i: usize) -> ResultOf<&T> {
    s.get(i).ok_or_else(|| format!("missing item {i}").into())
}
fn tail(s: &[f64], i: usize) -> &[f64] {
    s.get(i..).unwrap_or_default()
}
fn num(s: &str) -> ResultOf<Vec<f64>> {
    if s.is_empty() || s == "-" {
        return Ok(Vec::new());
    }
    s.split(',').map(|v| Ok(v.parse()?)).collect()
}
fn count(x: f64) -> ResultOf<usize> {
    Ok(x.to_string().parse()?)
}
fn cat(s: &[&[f64]]) -> Vec<f64> {
    s.iter().flat_map(|x| x.iter().copied()).collect()
}
fn record(name: &str, n: usize, nan: bool) -> ResultOf<Vec<f64>> {
    let line = RECORDS
        .lines()
        .find_map(|s| s.strip_prefix(name)?.strip_prefix('\t'))
        .ok_or_else(|| format!("missing record {name}"))?;
    let mut r = num(line)?;
    r.truncate(n);
    if nan {
        *r.get_mut(1).ok_or("short NaN record")? = f64::NAN;
    }
    Ok(r)
}
fn frf(name: &str, a: &[f64]) -> ResultOf<Vec<f64>> {
    let x = |i| at(a, i).copied();
    let n = |i| count(x(i)?);
    Ok(if n(0)? == 0 {
        vec![0.0, 0.0, 0.0]
    } else {
        let k = n(0)?;
        let phi_end = 3 + k + k * k;
        let end = if name == "modal_force_frf" {
            phi_end + 2 * k
        } else {
            phi_end + k
        };
        let input = if name == "modal_force_frf" {
            cat(&[
                a.get(3..phi_end).ok_or("FRF shape")?,
                a.get(phi_end + k..end).ok_or("FRF force")?,
            ])
        } else {
            a.get(3..end).ok_or("FRF basis")?.to_vec()
        };
        cat(&[&[x(1)?, x(2)?, x(0)?], &input])
    })
}
// None means the protocol cannot express this constructor, slice length or count.
fn arguments(
    file: &str,
    name: &str,
    label: &str,
    text: &str,
    rec: &str,
) -> ResultOf<Option<Vec<f64>>> {
    if name == "sdof" || label.starts_with("short_") {
        return Ok(None);
    }
    let a = num(text.split(';').next().unwrap_or_default())?;
    let x = |i| at(&a, i).copied();
    let n = |i| count(x(i)?);
    let r = |i| record(rec, n(i)?, label == "nan_ag");
    let out = if file.contains("damping_matrix") {
        let groups: Vec<Vec<f64>> = text.split(';').map(num).collect::<ResultOf<_>>()?;
        let g = |i| at(&groups, i).map(Vec::as_slice);
        let k = label.parse::<f64>()?;
        match name {
            "rayleigh_damping_matrix" => cat(&[g(0)?, &[k], g(1)?, g(2)?]),
            "modal_damping_matrix" => cat(&[&[k], g(1)?, g(3)?, g(4)?, g(5)?]),
            _ => cat(&[&[k], g(6)?, g(3)?, g(4)?]),
        }
    } else if file.contains("modal_frf") {
        frf(name, &a)?
    } else if file.contains("modal_history") {
        let stored = (1..16)
            .find(|m| m * (m + 2) == a.len().saturating_sub(5))
            .ok_or("basis shape")?;
        if n(0)? != stored {
            return Ok(None);
        }
        cat(&[&[x(2)?, x(3)?, x(0)?, x(1)?], tail(&a, 5), &r(4)?])
    } else if file.contains("newmark_mdof") {
        let Ok(k) = n(0) else {
            return Ok(None);
        };
        let counts = [k * k, k * k, k * k, k, k];
        for (i, wanted) in counts.into_iter().enumerate() {
            if n(i + 4)? != wanted {
                return Ok(None);
            }
        }
        let samples = n(9)?;
        if k == 0
            || samples % k != 0
            || n(2)? < ricemath_dynamics::newmark::newmark_mdof_work_len(k)
            || n(3)? < 3 * samples
        {
            return Ok(None);
        }
        cat(&[&[x(0)?, x(1)?], tail(&a, 10)])
    } else if file.contains("ductility") {
        let (&last, body) = a.split_last().ok_or("ductility shape")?;
        match name {
            "ductility_demand" => cat(&[&[x(0)?, x(1)?, last, x(3)?, x(4)?], tail(body, 5)]),
            "constant_ductility_spectrum" => {
                cat(&[&[x(4)?, x(1)?, x(2)?, x(3)?, 1.0, x(0)?], tail(body, 5)])
            }
            _ => body.to_vec(),
        }
    } else {
        match name {
            "newmark" => cat(&[a.get(..7).ok_or("newmark shape")?, &r(7)?]),
            "central_difference" | "piecewise_exact" => {
                cat(&[a.get(..5).ok_or("history shape")?, &r(5)?])
            }
            "piecewise_peak" | "energy_history" => {
                cat(&[a.get(..3).ok_or("energy shape")?, &r(3)?])
            }
            "response_spectrum" | "response_spectrum_total" => {
                cat(&[&[x(0)?, x(1)?, 1.0, x(3)?], &r(2)?])
            }
            "input_energy_spectrum" => cat(&[
                &[x(1)?, x(0)?, f64::from(u32::try_from(a.len() - 3)?)],
                tail(&a, 3),
                &r(2)?,
            ]),
            _ => a,
        }
    };
    Ok(Some(out))
}
fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn emit<T: Float>(
    w: &mut impl Write,
    f: u32,
    label: &str,
    args: &[f64],
    want: &str,
) -> ResultOf<()> {
    let mut out = Vec::new();
    let (status, field, kind) = match call::<T>(f, args, &mut out) {
        Ok(()) => (0, String::from("-"), "-"),
        Err(Fault::BadCall(why)) => return Err(format!("{label}: BadCall: {why}").into()),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            if let Some(index) = want.strip_prefix("NotPositiveDefinite:") {
                if d.index != index.parse::<u64>()? {
                    return Err(format!("{label}: wrong error index").into());
                }
            }
            let mut field: String = d
                .field
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| char::from(c.to_ne_bytes()[0]))
                .collect();
            if field.is_empty() {
                field.push('-');
            }
            let kind = match d.code & 255 {
                1 => "InvalidInput",
                2 => "Unstable",
                3 => "NotPositiveDefinite",
                4 => "NotConverged",
                _ => "unknown",
            };
            (d.code, field, kind)
        }
    };
    let expected = want.split(':').next().unwrap_or_default();
    if kind != expected
        || (kind == "InvalidInput" && want.split(':').nth(1) != Some(field.as_str()))
    {
        return Err(format!("{label}: expected {want}, got {kind}:{field}").into());
    }
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    writeln!(
        w,
        "R\t{precision}\t{f}\t{label}\t{}\t{}\t{status}\t{field}",
        hex(args),
        hex(&out)
    )?;
    Ok(())
}
fn run(mut w: impl Write, mut skipped_output: impl Write) -> ResultOf<()> {
    let mut total = 0;
    let mut skipped = 0;
    for (file, text) in TABLES {
        let mut lines = text
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'));
        let header: Vec<_> = lines.next().ok_or("no header")?.split('\t').collect();
        for (i, line) in lines.enumerate() {
            let fields: Vec<_> = line.split('\t').collect();
            let col = |name| -> ResultOf<&str> {
                Ok(*at(
                    &fields,
                    header
                        .iter()
                        .position(|&h| h == name)
                        .ok_or("missing column")?,
                )?)
            };
            let name = col("function")?;
            let label = format!("{file}:{}:{}", i + 1, col("case")?);
            let Some(args) = arguments(
                file,
                name,
                col("case")?,
                col("args")?,
                col("record").unwrap_or("-"),
            )?
            else {
                writeln!(skipped_output, "SKIPPED: {label} ({name})")?;
                skipped += 1;
                continue;
            };
            let f = u32::try_from(
                FUNCTION_NAMES
                    .iter()
                    .position(|s| s.to_bytes() == name.as_bytes())
                    .ok_or("unknown function")?,
            )?;
            if file.contains("_f32") {
                emit::<f32>(&mut w, f, &label, &args, col("error")?)?;
            } else {
                emit::<f64>(&mut w, f, &label, &args, col("error")?)?;
            }
            total += 1;
        }
    }
    // Work-length helpers have no standalone fixture; exercise both using a fixture dimension.
    for f in [11, 15] {
        emit::<f64>(&mut w, f, "work_len", &[3.0], "-")?;
        emit::<f32>(&mut w, f, "work_len", &[3.0], "-")?;
        total += 2;
    }
    if skipped != 156 {
        return Err(format!("skip count changed: {skipped}").into());
    }
    writeln!(w, "END {total}")?;
    Ok(())
}
fn main() -> ResultOf<()> {
    run(io::BufWriter::new(io::stdout().lock()), io::stderr().lock())
}

#[test]
fn fixture_rows_and_fixed_protocol_skips() -> ResultOf<()> {
    run(io::sink(), io::sink())
}
