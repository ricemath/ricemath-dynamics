# Compute free vibration of a damped SDOF system

`free_response` gives the displacement (m), velocity (m/s) and acceleration (m/s²) of a damped single-degree-of-freedom (SDOF) mass-spring-damper at time `t` (s), from an initial displacement and velocity, with no load.
It is the closed-form solution for underdamped, critically damped and overdamped systems.

## Compute the state of a released oscillator

Mass 2 kg, stiffness 800 N/m and viscous damping 4 N·s/m give `omega` = 20 rad/s and damping ratio `zeta` = 0.05.
Release it from 0.01 m at rest and read the state at 0.5 s.

```rust
use ricemath_dynamics::{Error, Sdof, free_response};
let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0)?; // kg, N/m, N·s/m
let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.5)?; // m, m/s, s
println!("u = {u} m, v = {v} m/s, a = {a} m/s^2");
assert!(u.abs() < 0.01);
Ok::<(), Error<f64>>(())
```

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `m` | kg | finite, > 0 | `InvalidInput` `"m"` |
| `k` | N/m | finite, > 0 | `InvalidInput` `"k"` |
| `c` | N·s/m | finite, >= 0 | `InvalidInput` `"c"` |
| `u0` | m | finite | `InvalidInput` `"u0"` |
| `v0` | m/s | finite | `InvalidInput` `"v0"` |
| `t` | s | finite, >= 0 | `InvalidInput` `"t"` |

If you know `omega` (rad/s) and `zeta`, use `Sdof::new`. If you know the natural period (s), use `Sdof::from_period`.
The spec records tests of `zeta` from 0 to 1e4, including values at and next to critical damping.

## Handle errors

Each call returns `Result<_, Error<T>>`. `InvalidInput { name, reason }` names the first argument that failed.
`free_response` also returns `InvalidInput` `"t"` when the response is not finite in the type.
`from_mass_stiffness` returns `"omega"` or `"zeta"` when the computed value is not usable in the type.
`Error` is non-exhaustive, so include a fallback arm when you match it.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits, divided by `eps * scale`; it is not a relative error.

| Function | Type | Fixture rows | `worst` |
|---|---|---|---|
| `free_response` | `f64` | 605 | 0.985 |
| `free_response` | `f32` | 605 | 0.564 |
| `Sdof::from_mass_stiffness` | `f64` | 36 | 1.25 |
| `Sdof::from_mass_stiffness` | `f32` | 36 | 0.599 |

These are measurements on fixtures, not a guarantee for every input.

## Pitfalls

- `omega` is in rad/s, not Hz: multiply hertz by `2 pi`.
- `zeta` is a ratio: 5 % damping is `0.05`.
- A weight in newtons is not a mass in kilograms.
- `Sdof::damped_omega` is 0 for `zeta >= 1`; check before you divide by it.
- In `f32` a very small period (for example `1e-40` s) overflows `omega`; use `f64`.

## Related

- [Step, pulse and ramp response](step-pulse-and-ramp-response.md)
- [Time histories from sampled loads](time-history-from-sampled-loads.md)
- [`free_response` source and rustdoc](../../src/free.rs), [`Sdof`](../../src/system.rs), [spec](../../spec/free.yaml)
