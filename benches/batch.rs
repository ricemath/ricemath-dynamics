//! Dependency-free batch timings and checks of the published benchmark table.

use core::hint::black_box;
use core::time::Duration;
use ricemath_dynamics::batch::{batch_kernel, cqc_correlation_batch, rayleigh_ratio_batch};
use ricemath_dynamics::{Float, cqc_correlation, rayleigh_ratio};
use std::io::{self, Write};
use std::time::Instant;

const FUNCTIONS: [&str; 2] = ["rayleigh_ratio_batch", "cqc_correlation_batch"];
const COUNTS: [usize; 3] = [64, 1_000, 100_000];
const HEADER: &str = "| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |";

#[test]
fn document_has_all_measurements_and_repeat_command() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))?;
    assert!(doc.lines().any(|line| line == HEADER));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(rows.len(), FUNCTIONS.len() * 2 * COUNTS.len());
    for function in FUNCTIONS {
        for kind in ["f32", "f64"] {
            for n in COUNTS {
                let prefix = format!("| `{function}` | {kind} | {n} |");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "missing or duplicate row: {prefix}");
                for row in matches {
                    let cells: Vec<_> = row.split('|').map(str::trim).collect();
                    assert_eq!(cells.len(), 8);
                    for cell in cells.iter().skip(4).take(3) {
                        let value: f64 = cell.parse()?;
                        assert!(value.is_finite() && value > 0.0);
                    }
                }
            }
        }
    }
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture"));
    Ok(())
}

#[test]
fn readme_explains_feature_and_bit_identity() -> Result<(), io::Error> {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))?;
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("same bits as the scalar function"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
    Ok(())
}

#[cfg(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64")))]
fn force_scalar(value: bool) {
    use core::sync::atomic::Ordering;
    ricemath_dynamics::batch::FORCE_SCALAR_KERNEL.store(value, Ordering::Relaxed);
}

#[cfg(not(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64"))))]
fn force_scalar(_: bool) {}

fn elapsed(mut run: impl FnMut(), n: usize) -> f64 {
    // Warm the code and data. Take the median of five independent time windows.
    run();
    let mut samples = [0.0_f64; 5];
    for sample in &mut samples {
        let start = Instant::now();
        let mut iterations = 0_u32;
        loop {
            run();
            iterations += 1;
            if start.elapsed() >= Duration::from_millis(20) {
                break;
            }
        }
        let count = f64::from(u32::try_from(n).unwrap_or(u32::MAX));
        *sample = start.elapsed().as_secs_f64() * 1e9 / (f64::from(iterations) * count);
    }
    samples.sort_by(f64::total_cmp);
    samples.get(2).copied().unwrap_or_default()
}

fn measure<T: Float>(kind: &str, output: &mut impl Write) -> io::Result<()> {
    for n in COUNTS {
        let inputs = |base| {
            (0..n)
                .map(|i| {
                    T::from_f64(base + f64::from(u32::try_from(i % 17).unwrap_or(0)) * 0.03125)
                })
                .collect::<Vec<_>>()
        };
        let (a0, a1, omega) = (inputs(0.1), inputs(0.01), inputs(0.5));
        for function in FUNCTIONS {
            let mut out = vec![T::ZERO; n];
            let scalar = |out: &mut [T]| {
                for (((slot, &x), &y), &w) in out
                    .iter_mut()
                    .zip(black_box(&a0))
                    .zip(black_box(&a1))
                    .zip(black_box(&omega))
                {
                    let result = if function == "rayleigh_ratio_batch" {
                        rayleigh_ratio(x, y, w)
                    } else {
                        cqc_correlation(x, y)
                    };
                    *slot = result.unwrap_or(T::NAN);
                }
            };
            scalar(&mut out);
            let reference = out.clone();
            let direct = elapsed(
                || {
                    scalar(&mut out);
                    black_box(&out);
                },
                n,
            );
            let mut times = [0.0; 2];
            for (time, forced) in times.iter_mut().zip([true, false]) {
                force_scalar(forced);
                let mut batch = || {
                    let result = if function == "rayleigh_ratio_batch" {
                        rayleigh_ratio_batch(
                            black_box(&a0),
                            black_box(&a1),
                            black_box(&omega),
                            &mut out,
                        )
                    } else {
                        cqc_correlation_batch(black_box(&a0), black_box(&a1), &mut out)
                    };
                    assert!(result.is_ok());
                    black_box(&out);
                };
                *time = elapsed(&mut batch, n);
                for (actual, expected) in out.iter().zip(&reference) {
                    assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
                }
            }
            let [scalar_batch, simd_batch] = times;
            writeln!(
                output,
                "| `{function}` | {kind} | {n} | {direct:.3} | {scalar_batch:.3} | {simd_batch:.3} |"
            )?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "run explicitly in release mode to measure the batch functions"]
fn timings() -> io::Result<()> {
    force_scalar(false);
    assert!(
        matches!(batch_kernel(), "avx2" | "neon"),
        "SIMD kernel required; enable simd on supported hardware"
    );
    let mut output = io::stdout().lock();
    writeln!(output, "Kernel: {}\n{HEADER}", batch_kernel())?;
    writeln!(output, "|---|---|---:|---:|---:|---:|")?;
    measure::<f32>("f32", &mut output)?;
    measure::<f64>("f64", &mut output)
}
