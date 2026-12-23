//! Dependency-free time per call of the three most used scalar functions (plain calls).

use core::hint::black_box;
use core::time::Duration;
use ricemath_dynamics::pulse::step_response;
use ricemath_dynamics::{Sdof, free_response, harmonic_response};
use std::io::{self, Write};
use std::time::Instant;

const WINDOWS: usize = 5;
const MIN_WINDOW: Duration = Duration::from_millis(20);

/// Median nanoseconds per call of `call`, over `WINDOWS` windows of at least `MIN_WINDOW`.
fn ns_per_call(mut call: impl FnMut(u32)) -> f64 {
    call(0);
    let mut samples = Vec::with_capacity(WINDOWS);
    for _ in 0..WINDOWS {
        let mut calls: u64 = 0;
        let start = Instant::now();
        while start.elapsed() < MIN_WINDOW {
            for i in 0..1024_u32 {
                call(i);
            }
            calls += 1024;
        }
        samples.push(
            start.elapsed().as_secs_f64() * 1e9
                / f64::from(u32::try_from(calls).unwrap_or(u32::MAX)),
        );
    }
    samples.sort_by(f64::total_cmp);
    samples.get(WINDOWS / 2).copied().unwrap_or(f64::NAN)
}

#[test]
fn timed_calls_return_finite_results() -> Result<(), Box<dyn core::error::Error>> {
    let Ok(sys) = Sdof::new(6.0_f64, 0.05) else {
        return Err("sdof".into());
    };
    assert!(free_response(&sys, 1.0, 0.0, 0.5).is_ok());
    assert!(harmonic_response(0.05_f64, 0.5).is_ok());
    assert!(step_response(&sys, 0.5).is_ok());
    Ok(())
}

/// Opt-in timing run. Prints one line per function and type.
#[test]
#[ignore = "timing run: see docs/benchmarks.md"]
fn plain_call_timings() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = io::stdout().lock();
    let sys64 = Sdof::new(6.0_f64, 0.05).map_err(|_| "sdof f64")?;
    let sys32 = Sdof::new(6.0_f32, 0.05).map_err(|_| "sdof f32")?;
    let t64 = |i: u32| 0.01 + f64::from(i % 17) * 0.1;
    let t32 = |i: u32| 0.01 + f32::from(u16::try_from(i % 17).unwrap_or(0)) * 0.1;
    let rows = [
        (
            "free_response",
            "f64",
            ns_per_call(|i| {
                black_box(free_response(black_box(&sys64), 1.0, 0.5, t64(i)).ok());
            }),
        ),
        (
            "free_response",
            "f32",
            ns_per_call(|i| {
                black_box(free_response(black_box(&sys32), 1.0, 0.5, t32(i)).ok());
            }),
        ),
        (
            "harmonic_response",
            "f64",
            ns_per_call(|i| {
                black_box(harmonic_response(0.05_f64, black_box(t64(i))).ok());
            }),
        ),
        (
            "harmonic_response",
            "f32",
            ns_per_call(|i| {
                black_box(harmonic_response(0.05_f32, black_box(t32(i))).ok());
            }),
        ),
        (
            "step_response",
            "f64",
            ns_per_call(|i| {
                black_box(step_response(black_box(&sys64), t64(i)).ok());
            }),
        ),
        (
            "step_response",
            "f32",
            ns_per_call(|i| {
                black_box(step_response(black_box(&sys32), t32(i)).ok());
            }),
        ),
    ];
    for (name, ty, ns) in rows {
        writeln!(out, "{name} {ty} {ns:.3}")?;
    }
    Ok(())
}
