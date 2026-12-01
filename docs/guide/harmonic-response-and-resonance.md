# Compute harmonic response and resonance

`harmonic_response` gives the steady-state dynamic amplification factor (magnification factor), phase lag (rad) and transmissibility of a damped SDOF system under a harmonic (sinusoidal) force.
`resonance_peak` gives the frequency ratio where the displacement amplification is largest. All inputs are dimensionless.

## Compute the factors at a frequency ratio and find the peak

`zeta` is the damping ratio. `r` is the forcing frequency divided by the natural frequency.

```rust
use ricemath_dynamics::{Error, harmonic_response, resonance_peak};
let zeta = 0.05_f64; // dimensionless
let [rd, phase, rv, ra, tr] = harmonic_response(zeta, 1.0)?; // r = 1
println!("Rd = {rd}, phase = {phase} rad, Rv = {rv}, Ra = {ra}, TR = {tr}");
let [r_peak, rd_peak] = resonance_peak(zeta)?;
println!("peak Rd = {rd_peak} at r = {r_peak}");
assert!((rd - 10.0).abs() < 1e-12);
assert!(r_peak < 1.0 && rd_peak > rd);
Ok::<(), Error<f64>>(())
```

| Result | Meaning |
|---|---|
| `rd`, `rv`, `ra` | displacement, velocity and acceleration amplification |
| `phase` | phase lag of the displacement behind the force, in `[0, pi]` rad |
| `tr` | transmissibility |

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `zeta` (`harmonic_response`) | none | finite, >= 0 | `InvalidInput` `"zeta"` |
| `r` | none | finite, >= 0 | `InvalidInput` `"r"` |
| `zeta` = 0 with `r` = 1 | none | not allowed | `InvalidInput` `"r"`: no finite steady state |
| `zeta` (`resonance_peak`) | none | finite, > 0 | `InvalidInput` `"zeta"` |

When `1 - 2 * zeta^2 <= 0`, there is no peak above `r = 0`, and `resonance_peak` returns `[0, 1]`.

## Handle errors

Both functions return `Result<_, Error<T>>`. Match `InvalidInput { name, reason }` to find the failed argument.
Arguments are checked in order. `Error` is non-exhaustive, so include a fallback arm.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits in units of `eps * scale`; it is not a relative error.

| Function | Type | Fixture rows | `worst` |
|---|---|---|---|
| `harmonic_response` | `f64` | 279 | 1.64 |
| `harmonic_response` | `f32` | 279 | 1.23 |
| `resonance_peak` | `f64` | 15 | 1.00 |
| `resonance_peak` | `f32` | 15 | 0.432 |

These are measurements on fixtures, not a guarantee for every input.

## Pitfalls

- `r` is a ratio, not a forcing frequency in Hz or rad/s. Use one unit for both frequencies.
- `r_peak` is also a ratio: multiply it by the natural frequency to get a frequency.
- Write 5 % damping as `0.05`.
- `phase` is in radians, not degrees.
- The result is the steady state only; it holds no transient.

## Related

- [Free vibration of a damped SDOF system](free-vibration-of-damped-sdof.md)
- [Step, pulse and ramp response](step-pulse-and-ramp-response.md)
- Half-power damping estimate: [`zeta_from_half_power`](../../src/damping.rs)
- [Source and rustdoc](../../src/harmonic.rs), [spec](../../spec/harmonic.yaml)
