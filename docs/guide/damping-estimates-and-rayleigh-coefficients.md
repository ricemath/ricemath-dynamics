# Estimate damping and fit Rayleigh coefficients

`zeta_from_decay` (logarithmic decrement) and `zeta_from_half_power` (half-power bandwidth method) estimate the damping ratio `zeta` (dimensionless) from a measurement. `rayleigh_coefficients` fits Rayleigh damping (mass- and stiffness-proportional, `c = a0 m + a1 k`) with `a0` in 1/s and `a1` in s. `rayleigh_ratio` gives `zeta` at any circular frequency (rad/s).

## Estimate damping from a free decay or a resonance curve

```rust
use ricemath_dynamics::{Error, zeta_from_decay, zeta_from_half_power};
// Two peaks of the same sign, one period apart: the amplitude halves.
let from_decay = zeta_from_decay(1.0_f64, 0.5, 1)?; // peaks in one unit, cycles
// Half-power frequencies (peak amplitude / sqrt(2)), both in Hz.
let from_width = zeta_from_half_power(0.9_f64, 1.1)?;
println!("decay: zeta = {from_decay}, half power: zeta = {from_width}");
assert!((from_decay - 0.1097).abs() < 1e-4);
assert!((from_width - 0.0976).abs() < 1e-4);
Ok::<(), Error<f64>>(())
```

## Fit Rayleigh damping to two frequencies

```rust
use ricemath_dynamics::{Error, rayleigh_coefficients, rayleigh_ratio};
let w1 = 2.0 * core::f64::consts::PI; // rad/s (1 Hz)
let w2 = 5.0 * w1; // rad/s (5 Hz)
let [a0, a1] = rayleigh_coefficients(w1, w2, 0.05, 0.05)?;
println!("a0 = {a0} 1/s, a1 = {a1} s");
let mid = rayleigh_ratio(a0, a1, 3.0 * w1)?;
println!("zeta at 3 Hz = {mid}");
assert!((rayleigh_ratio(a0, a1, w2)? - 0.05).abs() < 1e-12);
assert!(mid < 0.05);
Ok::<(), Error<f64>>(())
```

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `u_first` | any displacement unit | finite, > 0 | `InvalidInput` `"u_first"` |
| `u_last` | same as `u_first` | finite, > 0, <= `u_first` | `InvalidInput` `"u_last"` |
| `cycles` | periods | >= 1 | `InvalidInput` `"cycles"` |
| `f1`, `f2` | one frequency unit | finite, 0 < `f1` < `f2` | `InvalidInput` `"f1"`, `"f2"` |
| `omega_i`, `omega_j` | rad/s | finite, > 0, different | `InvalidInput` `"omega_i"`, `"omega_j"` |
| `zeta_i`, `zeta_j` | none | finite, >= 0 | `InvalidInput` `"zeta_i"`, `"zeta_j"` |
| `a0`, `a1` | 1/s, s | finite, any sign | `InvalidInput` `"a0"`, `"a1"` |
| `omega` (`rayleigh_ratio`) | rad/s | finite, > 0 | `InvalidInput` `"omega"` |

## Handle errors

Match `InvalidInput { name, reason }`; `name` is the first argument that failed. `Error` is non-exhaustive, so include a fallback arm.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits, in units of `eps * scale`; it is not a relative error. These are fixture measurements, not a guarantee for every input. They say nothing about the quality of your measurement.

| Function | Rows per type | `worst` `f64` | `worst` `f32` |
|---|---|---|---|
| `rayleigh_coefficients` | 14 | 0.534 | 0.535 |
| `rayleigh_ratio` | 4 | 0 | 0.188 |
| `zeta_from_decay` | 8 | 25.2 | 33.8 |
| `zeta_from_half_power` | 7 | 0.610 | 0.417 |

## Pitfalls

- `cycles` counts periods between the two peaks, not the number of peaks.
- Half-power points are at the peak amplitude over `sqrt(2)`, not at half the peak amplitude.
- `rayleigh_coefficients` needs `omega` in rad/s, not Hz, and `zeta` as a ratio (0.05, not 5).
- The Rayleigh fit gives `zeta_i` and `zeta_j` at the two chosen frequencies; other frequencies get other ratios. Coefficients may be negative.

## Related

- [Free vibration of a damped SDOF system](free-vibration-of-damped-sdof.md), [Harmonic response and resonance](harmonic-response-and-resonance.md), [Guide index](index.md)
- [Source and rustdoc](../../src/damping.rs), [spec](../../spec/damping.yaml)
