# Compute an elastic earthquake response spectrum

`response_spectrum` computes the elastic response spectrum of a ground acceleration record (m/s²): spectral displacement SD (m), pseudo-velocity PSV (m/s) and pseudo-acceleration PSA (m/s²) for each natural period (s) and one damping ratio.
It uses the piecewise exact method (Nigam and Jennings) from rest.

## Compute SD, PSV and PSA from an accelerogram

Each output row is `[SD, PSV, PSA]`, in the order of `periods`. `PSV = omega * SD`, `PSA = omega^2 * SD` and `omega = 2 pi / T`.

```rust
use ricemath_dynamics::{Error, response_spectrum};
let ag = [0.0_f64, 0.2, -0.1, 0.0]; // m/s²
let periods = [0.2, 1.0, 2.0]; // s
let mut out = [[0.0; 3]; 3];
response_spectrum(&ag, 0.01, 0.05, &periods, &mut out)?; // dt in s, zeta
for (t, [sd, psv, psa]) in periods.iter().zip(out) {
    println!("T = {t} s: SD = {sd} m, PSV = {psv} m/s, PSA = {psa} m/s^2");
    assert!(sd >= 0.0 && psv >= 0.0 && psa >= 0.0);
}
Ok::<(), Error<f64>>(())
```

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `ag` | m/s² | not empty, finite | `InvalidInput` `"ag"` |
| `dt` | s | finite, > 0 | `InvalidInput` `"dt"` |
| `zeta` | none | finite, >= 0 | `InvalidInput` `"zeta"` |
| `periods` | s | not empty, finite, > 0 | `InvalidInput` `"periods"` |
| `out` | rows | at least one per period | `InvalidInput` `"out"` |

The spec records tests of periods from 0.02 to 10 s with `dt` = 0.01 s.
You do not change the sign of `ag`: the peak of `|u|` is the same for `ag` and `-ag`.

## Handle errors

Arguments are checked in the order of the table. A period so small that `2 pi / T` overflows gives `InvalidInput` `"omega"`.
`Error` is non-exhaustive, so include a fallback arm when you match it.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits in units of `eps * scale`; it is not a relative error.

| Function | Type | Fixture rows | `worst` |
|---|---|---|---|
| `response_spectrum` | `f64` | 53 | 340 |
| `response_spectrum` | `f32` | 53 | 103 |

These are measurements on fixtures, not a guarantee for every input.

## Pitfalls

- A record in units of g gives results in g-based units; convert to m/s² to get SD in metres.
- `periods` holds periods in seconds, not frequencies in Hz.
- Peaks are taken at sample times only. A peak between samples is not searched.
- The record ends the calculation. Append zeros to include the free vibration after it, which matters for long periods.
- PSA is a pseudo-acceleration, not the total acceleration. The spectrum is elastic and is not a design-code spectrum.
- In `f32` a very small period (for example `1e-40` s) overflows; use `f64`.

## Related

- [Time histories from sampled loads](time-history-from-sampled-loads.md) for the full history of one oscillator
- Peak of one oscillator: [`piecewise_peak`](../../src/piecewise.rs)
- Combine modal peaks: [`srss` and `cqc`](../../src/modal.rs)
- [Source and rustdoc](../../src/spectrum.rs), [spec](../../spec/spectrum.yaml)
