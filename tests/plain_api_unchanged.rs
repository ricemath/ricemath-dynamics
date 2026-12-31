//! Pins the plain (no uncertainty) API: each public Rust signature of `src/`, each function of
//! `capi/include/ricemath_dynamics.h`, and the result bits (f64 and f32) of each public scalar
//! function at three normal points. The data is `tests/data/plain_api.txt`.
//!
//! The test reads the sources and the header itself and never writes the data. To write the data
//! again from the current head, run from the repository root:
//!
//! ```sh
//! tools/oracle/write_plain_api.sh
//! ```
//!
//! That script runs the ignored test `print_pins` and keeps its `pin ` lines. A new function is
//! allowed: the test fails only for a pinned line that is changed or missing.

use ricemath_dynamics::modal::cqc_correlation;
use ricemath_dynamics::pulse::{
    half_sine_pulse_response, ramp_step_response, rectangular_pulse_response, step_response,
    triangular_pulse_response,
};
use ricemath_dynamics::{
    Error, Float, Sdof, free_response, harmonic_response, rayleigh_coefficients, rayleigh_ratio,
    resonance_peak, zeta_from_decay, zeta_from_half_power,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// Hex bits of a float, f64 or f32.
trait Bits {
    fn hex(self) -> String;
}
impl Bits for f64 {
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Bits for f32 {
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    entries.sort();
    for p in entries {
        // Generated forms follow the plain function and have their own generated tests.
        if p.is_dir() && p.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Lines `sig <file> <name> | <normalised signature>` for each `pub fn` and `pub const fn` of src/.
fn rust_signatures() -> Vec<String> {
    let mut files = Vec::new();
    rs_files(&Path::new(ROOT).join("src"), &mut files);
    let mut out = Vec::new();
    for f in files {
        let rel = f
            .strip_prefix(ROOT)
            .map_or_else(|_| String::new(), |r| r.display().to_string());
        let text = fs::read_to_string(&f).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let t = lines.get(i).copied().unwrap_or("").trim_start();
            if !t.starts_with("//") && (t.starts_with("pub fn ") || t.starts_with("pub const fn "))
            {
                let mut sig = String::new();
                while let Some(l) = lines.get(i) {
                    sig.push(' ');
                    sig.push_str(l);
                    if l.contains('{') || l.trim_end().ends_with(';') {
                        break;
                    }
                    i += 1;
                }
                let sig = norm(sig.split('{').next().unwrap_or(""));
                let name = sig
                    .split("fn ")
                    .nth(1)
                    .and_then(|r| r.split(['<', '(']).next())
                    .unwrap_or("");
                out.push(format!("sig {rel} {name} | {sig}"));
            }
            i += 1;
        }
    }
    out
}

/// The header text without comments and preprocessor lines.
fn header_code() -> String {
    let text = fs::read_to_string(Path::new(ROOT).join("capi/include/ricemath_dynamics.h"))
        .unwrap_or_default();
    let mut code = String::new();
    let mut in_comment = false;
    for line in text.lines() {
        let mut rest = line;
        let mut kept = String::new();
        while !rest.is_empty() {
            if in_comment {
                if let Some((_, after)) = rest.split_once("*/") {
                    in_comment = false;
                    rest = after;
                } else {
                    rest = "";
                }
            } else if let Some((before, after)) = rest.split_once("/*") {
                kept.push_str(before);
                in_comment = true;
                rest = after;
            } else {
                kept.push_str(rest);
                rest = "";
            }
        }
        let kept = kept.split("//").next().unwrap_or("").to_string();
        if !kept.trim_start().starts_with('#') {
            code.push_str(&kept);
            code.push('\n');
        }
    }
    code
}

/// Lines `capi <name> | <declaration>` for each function of the C header.
fn c_declarations() -> Vec<String> {
    let mut out = Vec::new();
    for stmt in header_code().split(';') {
        let s = norm(stmt);
        if s.contains('(') && !s.starts_with("typedef") && !s.contains('{') && !s.contains('}') {
            let name = s
                .split('(')
                .next()
                .and_then(|h| h.split_whitespace().last())
                .unwrap_or("");
            out.push(format!("capi {name} | {s}"));
        }
    }
    out
}

fn show<T: Bits, E>(v: Result<Vec<T>, E>) -> String {
    match v {
        Ok(v) => v.into_iter().map(Bits::hex).collect::<Vec<_>>().join(" "),
        Err(_) => "err".to_string(),
    }
}

type Pulse<T> = fn(&Sdof<T>, T, T) -> Result<[T; 2], Error<T>>;

fn pin<T: Float + Bits>(ty: &str, out: &mut Vec<String>) {
    pin_static::<T>(ty, out);
    pin_response::<T>(ty, out);
}

fn pin_static<T: Float + Bits>(ty: &str, out: &mut Vec<String>) {
    let f = T::from_f64;
    let mut add = |name: &str, args: &[f64], res: String| {
        let a: Vec<String> = args.iter().map(|x| format!("{x:?}")).collect();
        out.push(format!("val {name} {ty} {} = {res}", a.join(" ")));
    };
    for (w, z) in [(6.0, 0.05), (10.0, 0.02), (30.0, 0.2)] {
        let s = Sdof::new(f(w), f(z));
        add("Sdof::new", &[w, z], show(s.map(|s| vec![s.omega, s.zeta])));
        if let Ok(s) = s {
            add("Sdof::period", &[w, z], show::<T, ()>(Ok(vec![s.period()])));
            add(
                "Sdof::damped_omega",
                &[w, z],
                show::<T, ()>(Ok(vec![s.damped_omega()])),
            );
        }
    }
    for (p, z) in [(1.0, 0.05), (0.5, 0.02), (2.0, 0.1)] {
        let s = Sdof::from_period(f(p), f(z));
        add(
            "Sdof::from_period",
            &[p, z],
            show(s.map(|s| vec![s.omega, s.zeta])),
        );
    }
    for (m, k, c) in [(1.0, 100.0, 0.5), (2.0, 800.0, 1.0), (10.0, 4000.0, 20.0)] {
        let s = Sdof::from_mass_stiffness(f(m), f(k), f(c));
        add(
            "Sdof::from_mass_stiffness",
            &[m, k, c],
            show(s.map(|s| vec![s.omega, s.zeta])),
        );
    }
    for (a, b, c, d) in [
        (6.0, 18.0, 0.05, 0.05),
        (10.0, 40.0, 0.02, 0.03),
        (5.0, 25.0, 0.04, 0.06),
    ] {
        let r = rayleigh_coefficients(f(a), f(b), f(c), f(d));
        add(
            "rayleigh_coefficients",
            &[a, b, c, d],
            show(r.map(|r| r.to_vec())),
        );
    }
    for (a0, a1, w) in [(0.5, 0.002, 10.0), (0.2, 0.001, 20.0), (1.0, 0.01, 5.0)] {
        let r = rayleigh_ratio(f(a0), f(a1), f(w));
        add("rayleigh_ratio", &[a0, a1, w], show(r.map(|r| vec![r])));
    }
    for (u0, u1, n) in [(1.0, 0.5, 3_u32), (2.0, 0.8, 5), (1.0, 0.1, 10)] {
        let r = zeta_from_decay(f(u0), f(u1), n);
        add(
            "zeta_from_decay",
            &[u0, u1, f64::from(n)],
            show(r.map(|r| vec![r])),
        );
    }
    for (a, b) in [(9.5, 10.5), (4.8, 5.3), (19.0, 21.0)] {
        let r = zeta_from_half_power(f(a), f(b));
        add("zeta_from_half_power", &[a, b], show(r.map(|r| vec![r])));
    }
    for (b, z) in [(0.8, 0.05), (1.5, 0.02), (0.5, 0.1)] {
        let r = cqc_correlation(f(b), f(z));
        add("cqc_correlation", &[b, z], show(r.map(|r| vec![r])));
    }
    for (z, r) in [(0.05, 0.5), (0.1, 1.0), (0.2, 2.0)] {
        let h = harmonic_response(f(z), f(r));
        add("harmonic_response", &[z, r], show(h.map(|r| r.to_vec())));
    }
    for z in [0.05, 0.1, 0.2] {
        add(
            "resonance_peak",
            &[z],
            show(resonance_peak(f(z)).map(|r| r.to_vec())),
        );
    }
}

fn pin_response<T: Float + Bits>(ty: &str, out: &mut Vec<String>) {
    let f = T::from_f64;
    let mut add = |name: &str, args: &[f64], res: String| {
        let a: Vec<String> = args.iter().map(|x| format!("{x:?}")).collect();
        out.push(format!("val {name} {ty} {} = {res}", a.join(" ")));
    };
    let Ok(sys) = Sdof::new(f(6.0), f(0.05)) else {
        return;
    };
    for (u0, v0, t) in [(1.0, 0.0, 0.5), (0.5, 2.0, 1.3), (0.0, 1.0, 2.7)] {
        let r = free_response(&sys, f(u0), f(v0), f(t));
        add("free_response", &[u0, v0, t], show(r.map(|r| r.to_vec())));
    }
    for t in [0.5, 1.3, 2.7] {
        add(
            "step_response",
            &[t],
            show(step_response(&sys, f(t)).map(|r| r.to_vec())),
        );
    }
    let pulses: [(&str, Pulse<T>); 4] = [
        (
            "rectangular_pulse_response",
            rectangular_pulse_response::<T>,
        ),
        ("ramp_step_response", ramp_step_response::<T>),
        ("half_sine_pulse_response", half_sine_pulse_response::<T>),
        ("triangular_pulse_response", triangular_pulse_response::<T>),
    ];
    for (name, g) in pulses {
        for (td, t) in [(1.0, 0.5), (1.0, 2.0), (0.5, 3.1)] {
            add(
                name,
                &[td, t],
                show(g(&sys, f(td), f(t)).map(|r| r.to_vec())),
            );
        }
    }
}

fn current_values() -> Vec<String> {
    let mut v = Vec::new();
    pin::<f64>("f64", &mut v);
    pin::<f32>("f32", &mut v);
    v
}

/// The key of a pinned line: the text before ` = ` (values) or before ` | ` (signatures).
fn key_of(line: &str) -> &str {
    line.split_once(" = ")
        .or_else(|| line.split_once(" | "))
        .map_or(line, |(k, _)| k)
}

#[test]
#[ignore = "prints the pin data; run through tools/oracle/write_plain_api.sh"]
fn print_pins() {
    use std::io::Write;
    let mut all = rust_signatures();
    all.extend(c_declarations());
    all.extend(current_values());
    let mut out = std::io::stdout().lock();
    for l in all {
        let _ = writeln!(out, "pin {l}");
    }
}

fn pinned() -> Vec<String> {
    let text =
        fs::read_to_string(Path::new(ROOT).join("tests/data/plain_api.txt")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

fn check(kind: &str, pins: &[String], now: &[String]) {
    let mut current: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for l in now {
        current.entry(key_of(l)).or_default().push(l);
    }
    let mut bad = Vec::new();
    for p in pins.iter().filter(|l| l.starts_with(kind)) {
        match current.get(key_of(p)) {
            None => bad.push(format!("missing: {p}")),
            Some(ls) if !ls.contains(&p.as_str()) => {
                bad.push(format!("changed: {p}\n   now: {}", ls.join("\n   now: ")));
            }
            Some(_) => {}
        }
    }
    assert!(
        bad.is_empty(),
        "{} pinned lines of kind {kind} differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn pinned_data_is_present_and_complete() {
    let pins = pinned();
    let count = |k: &str| pins.iter().filter(|l| l.starts_with(k)).count();
    assert!(count("sig ") >= 40, "too few pinned Rust signatures");
    assert!(count("capi ") >= 50, "too few pinned C functions");
    assert!(count("val ") >= 3 * 2 * 18, "too few pinned results");
}

#[test]
fn rust_signatures_are_unchanged() {
    check("sig ", &pinned(), &rust_signatures());
}

#[test]
fn c_header_functions_are_unchanged() {
    check("capi ", &pinned(), &c_declarations());
}

#[test]
fn scalar_result_bits_are_unchanged() {
    check("val ", &pinned(), &current_values());
}

/// The version of libm is exact: a second version in one build makes two ricemath libraries unusable together.
#[test]
fn libm_version_is_exact() {
    let text = fs::read_to_string(Path::new(ROOT).join("Cargo.toml")).unwrap_or_default();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .unwrap_or_default();
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be pinned to =0.2.16, got: {line}"
    );
    assert!(!line.contains("force-soft-floats"), "no force-soft-floats");
}
