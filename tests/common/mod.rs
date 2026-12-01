//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function (and method) over all its rows of `tests/fixtures/cases.tsv`
//! (f64) or `cases_f32.tsv` (f32). The checks of the routes O and X are written in the header
//! of each fixture file and in the doc of [`replay`]. The helper collects every failed check
//! and panics at the end with the text `failed rows` and the list.
//! `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! Every test file calls [`replay`], and [`replay`] uses every item of this module (it checks
//! the syntax of each row with the accessors of [`Case`]), so no item here is unused in a test
//! file.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

use ricemath_dynamics::{Error, Float};

/// The (function, method) pairs of the plan: both fixture files hold rows of each.
pub(crate) const PLAN: [(&str, &str); 23] = [
    ("sdof", "mks"),
    ("sdof", "period"),
    ("free_response", "-"),
    ("harmonic_response", "-"),
    ("resonance_peak", "-"),
    ("step_response", "-"),
    ("rectangular_pulse_response", "-"),
    ("ramp_step_response", "-"),
    ("newmark", "average"),
    ("newmark", "linear"),
    ("central_difference", "-"),
    ("piecewise_exact", "-"),
    ("piecewise_peak", "-"),
    ("response_spectrum", "-"),
    ("rayleigh_coefficients", "-"),
    ("rayleigh_ratio", "-"),
    ("zeta_from_decay", "-"),
    ("zeta_from_half_power", "-"),
    ("modes", "-"),
    ("participation", "-"),
    ("srss", "-"),
    ("cqc_correlation", "-"),
    ("cqc", "-"),
];

/// A number field (`nan`, `inf`, `-inf`, shortest round-trip text); `-` gives NaN.
fn num(field: &str) -> f64 {
    if field == "-" {
        return f64::NAN;
    }
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// One row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `method` (`-` for none).
    pub(crate) method: String,
    /// Column `case`: the name of the case (`short_out`, `short_work`: pass a short slice).
    pub(crate) label: String,
    args: Vec<f64>,
    /// Column `record`: `-` or the name of a record of `tests/fixtures/records.tsv`.
    pub(crate) record: String,
    /// Column `index`: the component of the result that the row checks.
    pub(crate) index: usize,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value (NaN for an error row).
    pub(crate) o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
    /// The values of the record of the row (all of them, as f64), empty for `-`.
    rec: Vec<f64>,
}

impl Case {
    /// The argument `i` of column `args` in the type (NaN when missing).
    pub(crate) fn arg<T: Float>(&self, i: usize) -> T {
        T::from_f64(self.args.get(i).copied().unwrap_or(f64::NAN))
    }

    /// All arguments from `from` on, in the type.
    pub(crate) fn args<T: Float>(&self, from: usize) -> Vec<T> {
        self.args
            .iter()
            .skip(from)
            .map(|v| T::from_f64(*v))
            .collect()
    }

    /// The argument `i` as a count (0 when missing, negative or not whole).
    pub(crate) fn count(&self, i: usize) -> usize {
        let v = self.args.get(i).copied().unwrap_or(0.0);
        format!("{v}").parse().unwrap_or(0)
    }

    /// The first `n` values of the record of the row, in the type.
    pub(crate) fn record<T: Float>(&self, n: usize) -> Vec<T> {
        self.rec.iter().take(n).map(|v| T::from_f64(*v)).collect()
    }

    /// True when the case asks for a short output or work slice.
    pub(crate) fn short(&self) -> bool {
        self.label == "short_out" || self.label == "short_work"
    }
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function and method.
    pub(crate) rows: usize,
    /// The rows that must give an error.
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest route O error, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// Reads `tests/fixtures/records.tsv`: (name, values).
fn records() -> Vec<(String, Vec<f64>)> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "records.tsv",
    ]
    .iter()
    .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| {
            let (name, vals) = l.split_once('\t').expect("records.tsv: bad line");
            (name.to_string(), vals.split(',').map(num).collect())
        })
        .collect()
}

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32), with the file checks.
fn read<T: Float>() -> (String, Vec<Case>) {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let recs = records();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().expect("no column line").split('\t').collect();
    let want = [
        "function", "method", "case", "args", "record", "index", "error", "o", "scale", "k", "x",
    ];
    assert_eq!(columns, want, "{name}: columns");
    let cases: Vec<Case> = lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), want.len(), "{name}: bad row {l:?}");
            let record = f[4].to_string();
            let rec = if record == "-" {
                Vec::new()
            } else {
                recs.iter()
                    .find(|(n, _)| *n == record)
                    .map_or_else(|| panic!("{name}: no record {record}"), |(_, v)| v.clone())
            };
            Case {
                function: f[0].to_string(),
                method: f[1].to_string(),
                label: f[2].to_string(),
                args: if f[3].is_empty() {
                    Vec::new()
                } else {
                    f[3].split(',').map(num).collect()
                },
                record,
                index: f[5].parse().expect("index"),
                error: f[6].to_string(),
                o: num(f[7]),
                scale: num(f[8]),
                k: num(f[9]),
                x: (f[10] != "-").then(|| num(f[10])),
                rec,
            }
        })
        .collect();
    check_file(name, &cases);
    (name.to_string(), cases)
}

/// The file checks: every (function, method) of the plan has rows; value rows have a bound
/// (`k` at least 16, `scale` greater than 0, a finite `o`); error rows have none; the
/// accessors of [`Case`] parse every row.
fn check_file(name: &str, cases: &[Case]) {
    for (function, method) in PLAN {
        assert!(
            cases
                .iter()
                .any(|c| c.function == function && c.method == method),
            "{name}: no rows of {function} {method}"
        );
    }
    for c in cases {
        if c.error == "-" {
            assert!(
                c.k >= 16.0 && c.scale > 0.0 && c.o.is_finite(),
                "{name}: {c:?}"
            );
        } else {
            assert!(
                c.o.is_nan() && c.k.is_nan() && c.x.is_none(),
                "{name}: {c:?}"
            );
        }
        let n = c.count(0);
        let _ = (c.arg::<f64>(0), c.args::<f32>(1).len(), c.record::<f64>(n));
        let _ = (c.short(), &c.method, &c.label);
        assert!(c.record == "-" || !c.rec.is_empty(), "{name}: {c:?}");
    }
}

/// True when `got` is the error that the column `error` names (`InvalidInput:<name>`,
/// `Unstable`, `NotPositiveDefinite`, `NotConverged`).
fn error_matches<T>(want: &str, got: &Error<T>) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => matches!(
            (want, got),
            ("Unstable", Error::Unstable { .. })
                | ("NotPositiveDefinite", Error::NotPositiveDefinite { .. })
                | ("NotConverged", Error::NotConverged { .. })
        ),
    }
}

/// Replays every row of `function` and `method` (`-` for none) through `f(case)`, which
/// gives the whole result vector of the row (the row checks `values[index]`).
///
/// - Column `error` not `-`: `f` must return that error.
/// - Route O: `|y - o| <= k * eps * scale`, `eps` the `EPSILON` of `T`.
/// - Route X, where the row has an `x`: `|y - x| <= k * eps * scale + |x - o|`.
pub(crate) fn replay<T, F>(function: &str, method: &str, mut f: F) -> Report
where
    T: Float,
    F: FnMut(&Case) -> Result<Vec<T>, Error<T>>,
{
    let (name, cases) = read::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let eps = T::EPSILON.to_f64();
    for c in cases
        .iter()
        .filter(|c| c.function == function && c.method == method)
    {
        report.rows += 1;
        let at = format!(
            "{name} {function} {method} {} record={} index={}",
            c.label, c.record, c.index
        );
        let got = f(c);
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        let values = match got {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{at}: expected {:e}, got the error {e:?}", c.o));
                continue;
            }
        };
        let Some(y) = values.get(c.index).map(|v| v.to_f64()) else {
            failures.push(format!("{at}: no value {}", c.index));
            continue;
        };
        let bound = c.k * eps * c.scale;
        report.worst = report.worst.max((y - c.o).abs() / (eps * c.scale));
        if (y - c.o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                c.o,
                (y - c.o).abs()
            ));
        }
        if let Some(x) = c.x {
            report.x_rows += 1;
            if (y - x).abs() > bound + (x - c.o).abs() {
                failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
            }
        }
    }
    assert!(report.rows > 0, "{name}: no rows of {function} {method}");
    assert!(
        failures.is_empty(),
        "{name}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    eprintln!(
        "{name} {function} {method}: rows {} error rows {} x rows {} worst {:.3}",
        report.rows, report.error_rows, report.x_rows, report.worst
    );
    report
}
