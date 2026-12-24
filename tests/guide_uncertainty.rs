//! Executable examples of the guide page `docs/guide/numbers-with-an-uncertainty.md`.
//!
//! Each `rust` block of the page is followed by a `text` block. A test here holds a copy of the
//! block. It checks that the copy equals the page block, runs the copy and compares what it prints
//! with the `text` block. It also checks that each call of another language that the page shows
//! is in the page of that language.

use core::cell::RefCell;
use ricemath_dynamics::Error;
use ricemath_dynamics::uncertain::UncertainError;

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Collects what an example prints, so that the test can compare it with the page.
macro_rules! println {
    ($($arg:tt)*) => {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(&format!($($arg)*));
            printed.push('\n');
        })
    };
}

/// Gives each `rust` block of the page with the `text` block that follows it.
fn examples() -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = GUIDE;
    while let Some((_, after)) = rest.split_once("```rust\n") {
        let (code, tail) = after.split_once("```").expect("end of rust block");
        let tail = tail.trim_start();
        let tail = tail
            .strip_prefix("```text\n")
            .expect("a text block follows a rust block");
        let (output, next) = tail.split_once("```").expect("end of text block");
        found.push((code.to_string(), output.to_string()));
        rest = next;
    }
    found
}

fn squeeze(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Checks example `index`: the copy equals the page block, and its output equals the text block.
fn check(index: usize, copy: &str, run: impl FnOnce()) {
    PRINTED.with(|printed| printed.borrow_mut().clear());
    run();
    let all = examples();
    assert_eq!(all.len(), 4, "the page has 4 runnable examples");
    let (code, output) = all.get(index).expect("page example");
    assert_eq!(
        squeeze(code),
        squeeze(copy),
        "example {index}: copy differs"
    );
    let printed = PRINTED.with(|printed| printed.borrow().clone());
    assert_eq!(&printed, output, "example {index}: output differs");
}

#[test]
fn plain_call() {
    check(
        0,
        stringify!(
            use ricemath_dynamics::{Error, resonance_peak};

            fn main() -> Result<(), Error<f64>> {
                let [ratio, amplification] = resonance_peak(0.05_f64)?;
                println!("ratio = {:.4}, amplification = {:.3}", ratio, amplification);
                Ok(())
            }
        ),
        || {
            use ricemath_dynamics::resonance_peak;
            let run = || -> Result<(), Error<f64>> {
                let [ratio, amplification] = resonance_peak(0.05_f64)?;
                println!("ratio = {:.4}, amplification = {:.3}", ratio, amplification);
                Ok(())
            };
            assert!(run().is_ok());
        },
    );
}

#[test]
fn uncertain_call() {
    check(
        1,
        stringify!(
            use ricemath_dynamics::harmonic::resonance_peak_u;
            use ricemath_dynamics::uncertain::{Measured, UncertainError};

            fn main() -> Result<(), UncertainError<f64>> {
                let zeta = Measured::new(0.05_f64, 0.002)?;
                let peak = resonance_peak_u(zeta)?;
                if let (Ok(ratio), Ok(amp)) = (peak.ratio, peak.amplification) {
                    println!("ratio = {:.4} +/- {:.4}", ratio.value, ratio.std_dev);
                    println!("amplification = {:.3} +/- {:.3}", amp.value, amp.std_dev);
                }
                Ok(())
            }
        ),
        || {
            use ricemath_dynamics::harmonic::resonance_peak_u;
            use ricemath_dynamics::uncertain::Measured;
            let run = || -> Result<(), UncertainError<f64>> {
                let zeta = Measured::new(0.05_f64, 0.002)?;
                let peak = resonance_peak_u(zeta)?;
                if let (Ok(ratio), Ok(amp)) = (peak.ratio, peak.amplification) {
                    println!("ratio = {:.4} +/- {:.4}", ratio.value, ratio.std_dev);
                    println!("amplification = {:.3} +/- {:.3}", amp.value, amp.std_dev);
                }
                Ok(())
            };
            assert!(run().is_ok());
        },
    );
}

#[test]
fn warning_near_a_limit() {
    check(
        2,
        stringify!(
            use ricemath_dynamics::harmonic::resonance_peak_u;
            use ricemath_dynamics::uncertain::{Measured, UncertainError};

            fn main() -> Result<(), UncertainError<f64>> {
                let peak = resonance_peak_u(Measured::new(0.05_f64, 0.03)?)?;
                match peak.amplification {
                    Ok(amp) => println!("{amp}"),
                    Err(why) => println!("{why}"),
                }
                Ok(())
            }
        ),
        || {
            use ricemath_dynamics::harmonic::resonance_peak_u;
            use ricemath_dynamics::uncertain::Measured;
            let run = || -> Result<(), UncertainError<f64>> {
                let peak = resonance_peak_u(Measured::new(0.05_f64, 0.03)?)?;
                match peak.amplification {
                    Ok(amp) => println!("{amp}"),
                    Err(why) => println!("{why}"),
                }
                Ok(())
            };
            assert!(run().is_ok());
        },
    );
}

#[test]
fn correlated_inputs() {
    check(
        3,
        stringify!(
            use ricemath_dynamics::harmonic::harmonic_response_propagate;
            use ricemath_dynamics::uncertain::UncertainError;

            fn main() -> Result<(), UncertainError<f64>> {
                let values = [0.05_f64, 0.9];
                let std_dev = [0.005, 0.05];
                let corr = [[1.0, 0.8], [0.8, 1.0]];
                let alone = harmonic_response_propagate(values, std_dev, None)?;
                let linked = harmonic_response_propagate(values, std_dev, Some(&corr))?;
                if let (Ok(a), Ok(b)) = (alone.outputs[0], linked.outputs[0]) {
                    println!("independent: {:.4} +/- {:.4}", a.value, a.std_dev);
                    println!("correlated: {:.4} +/- {:.4}", b.value, b.std_dev);
                }
                Ok(())
            }
        ),
        || {
            use ricemath_dynamics::harmonic::harmonic_response_propagate;
            let run = || -> Result<(), UncertainError<f64>> {
                let values = [0.05_f64, 0.9];
                let std_dev = [0.005, 0.05];
                let corr = [[1.0, 0.8], [0.8, 1.0]];
                let alone = harmonic_response_propagate(values, std_dev, None)?;
                let linked = harmonic_response_propagate(values, std_dev, Some(&corr))?;
                if let (Ok(a), Ok(b)) = (alone.outputs[0], linked.outputs[0]) {
                    println!("independent: {:.4} +/- {:.4}", a.value, a.std_dev);
                    println!("correlated: {:.4} +/- {:.4}", b.value, b.std_dev);
                }
                Ok(())
            };
            assert!(run().is_ok());
        },
    );
}

/// The call lines of the other languages on the page are the lines of the page of that language.
#[test]
fn calls_of_other_languages_match_their_pages() {
    let pages = [
        (
            include_str!("../docs/python.md"),
            "measured = d.resonance_peak(u(0.05, 0.002))",
        ),
        (
            include_str!("../r/README.md"),
            "measured <- resonance_peak(u(0.05, 0.002))",
        ),
        (
            include_str!("../wasm/js/README.md"),
            "const measured = m.f64.resonancePeak({ value: 0.05, stdDev: 0.002 });",
        ),
        (
            include_str!("../docs/perl.md"),
            "my $measured = resonance_peak( { value => 0.05, std_dev => 0.002 } );",
        ),
        (
            include_str!("../docs/go.md"),
            "dynamics.Measured[float64]{Value: 0.5, StdDev: 0.01},",
        ),
        (
            include_str!("../java/README.md"),
            "Uncertain[] measured = Dynamics.harmonicResponse(new Measured(0.05, 0.005), new Measured(0.5, 0.01));",
        ),
    ];
    for (page, line) in pages {
        assert!(page.contains(line), "page lacks: {line}");
        assert!(GUIDE.contains(line), "guide lacks: {line}");
    }
}
