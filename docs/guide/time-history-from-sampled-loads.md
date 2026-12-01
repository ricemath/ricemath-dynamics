# Compute time histories from sampled loads

`newmark` (Newmark-beta method), `central_difference` (explicit) and `piecewise_exact` (Nigam-Jennings type, load linear between samples) compute the displacement (m), velocity (m/s) and acceleration (m/s²) time history of a damped SDOF system from a sampled load or ground acceleration record.

## Integrate a ground acceleration record three ways

The load `p` is force per unit mass (m/s²). For ground acceleration `ag`, pass `p = -ag`.

```rust
use ricemath_dynamics::{Error, Sdof, central_difference, newmark, piecewise_exact};
let sys = Sdof::from_period(1.0_f64, 0.05)?; // period in s, zeta
let ag = [0.0, 0.5, 1.0, 0.5, 0.0, 0.0]; // m/s²
let p = ag.map(|a| -a);
let dt = 0.02; // s
let start = [0.0, 0.0]; // [u0 (m), v0 (m/s)]
let mut nm = [[0.0; 3]; 6];
let mut cd = [[0.0; 3]; 6];
let mut pe = [[0.0; 3]; 6];
newmark(&sys, 0.5, 0.25, dt, &p, start, &mut nm)?; // average acceleration
central_difference(&sys, dt, &p, start, &mut cd)?;
piecewise_exact(&sys, dt, &p, start, &mut pe)?;
for ((a, b), c) in nm.iter().zip(&cd).zip(&pe) {
    println!("newmark {} m, central {} m, exact {} m", a[0], b[0], c[0]);
    assert!((a[0] - c[0]).abs() < 1e-3 && (b[0] - c[0]).abs() < 1e-3);
}
Ok::<(), Error<f64>>(())
```

## Choose a method

- `piecewise_exact`: exact for a load that is linear between samples, for every `zeta` and step size.
- `newmark`: `gamma = 0.5, beta = 0.25` is average acceleration (unconditionally stable); `beta = 1/6` is linear acceleration.
- `central_difference`: explicit; stable only for `omega * dt < 2`.
- `piecewise_peak` returns only the largest sampled `|u|` (m) from rest.

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `gamma`, `beta` (`newmark`) | none | finite, > 0 | `InvalidInput` `"gamma"`, `"beta"` |
| `dt` | s | finite, > 0 | `InvalidInput` `"dt"` |
| `dt` (`central_difference`) | s | `omega * dt < 2` | `Unstable { limit }`, `limit = 2 / omega` |
| `p` | m/s² | not empty, finite | `InvalidInput` `"p"` |
| `u0`, `v0` | m, m/s | finite | `InvalidInput` `"u0"`, `"v0"` |
| `out` | rows `[u, v, a]` | at least `p.len()` rows | `InvalidInput` `"out"` |

Sample `i` is at time `i * dt`. Rows of `out` after `p.len()` are not changed.

## Handle errors

Match `InvalidInput { name, reason }` for bad arguments. For `Unstable { limit }`, use a step below `limit` or another method.
`Error` is non-exhaustive, so include a fallback arm.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits of the same method, in units of `eps * scale`.
It measures rounding error, not the difference between the method and the true motion.

| Function | Rows per type | `worst` `f64` | `worst` `f32` |
|---|---|---|---|
| `newmark`, average | 132 | 789 | 593 |
| `newmark`, linear | 108 | 702 | 992 |
| `central_difference` | 129 | 126 | 186 |
| `piecewise_exact` | 165 | 597 | 324 |
| `piecewise_peak` | 6 | 340 | 103 |

## Pitfalls

- Pass force per unit mass, not force. Ground motion needs the minus sign.
- A record in units of g must be converted to m/s² if you want metres.
- A peak between samples or after the last sample is not seen. Append zeros to follow free vibration.

## Related

- [Elastic earthquake response spectrum](elastic-earthquake-response-spectrum.md)
- [Step, pulse and ramp response](step-pulse-and-ramp-response.md)
- Source: [newmark](../../src/newmark.rs), [central difference](../../src/central.rs), [piecewise](../../src/piecewise.rs)
