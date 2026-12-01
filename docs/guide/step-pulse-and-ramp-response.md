# Compute step, pulse, and ramp response

`step_response`, `rectangular_pulse_response` and `ramp_step_response` give the closed-form (Duhamel integral) response of a damped SDOF system from rest to a step load, a rectangular pulse and a ramp to a constant load.
They return normalized `[u, v]`: displacement divided by the static deflection `p0 / k`, and velocity (1/s) divided by it.

## Compute the response to a suddenly applied force

A force of 1000 N acts on a spring of 20000 N/m. The natural period is 0.5 s and the system is undamped.
The pulse lasts 0.25 s and the ramp rises in 0.5 s. All results are read at 0.25 s.

```rust
use ricemath_dynamics::{
    Error, Sdof, ramp_step_response, rectangular_pulse_response, step_response,
};
let sys = Sdof::from_period(0.5_f64, 0.0)?; // period in s, zeta
let u_static = 1000.0 / 20000.0; // p0 (N) / k (N/m) = m
let [u, v] = step_response(&sys, 0.25)?; // t in s
println!("step: u = {} m, v = {} m/s", u * u_static, v * u_static);
let [up, _] = rectangular_pulse_response(&sys, 0.25, 0.25)?; // td, t in s
let [ur, _] = ramp_step_response(&sys, 0.5, 0.25)?; // rise time, t in s
println!("pulse: {} m, ramp: {} m", up * u_static, ur * u_static);
assert!((u - 2.0).abs() < 1e-12 && (up - u).abs() < 1e-12);
assert!(ur < u);
Ok::<(), Error<f64>>(())
```

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `period` | s | finite, > 0 | `InvalidInput` `"period"` |
| `zeta` | none | finite, >= 0 | `InvalidInput` `"zeta"` |
| `t` | s | finite, >= 0 | `InvalidInput` `"t"` |
| `td` (pulse duration) | s | finite, > 0 | `InvalidInput` `"td"` |
| `tr` (rise time) | s | finite, > 0 | `InvalidInput` `"tr"` |

## Handle errors

Match `InvalidInput { name, reason }`. `td` or `tr` is checked before `t`.
If an internal free-vibration state is not finite in the type (for example `-1 / tr`), the name is `"u0"`, `"v0"` or `"t"`.
`Error` is non-exhaustive, so include a fallback arm.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits in units of `eps * scale`; it is not a relative error.

| Function | Type | Fixture rows | `worst` |
|---|---|---|---|
| `step_response` | `f64` / `f32` | 49 each | 0.352 / 0.345 |
| `rectangular_pulse_response` | `f64` / `f32` | 97 each | 0.362 / 0.523 |
| `ramp_step_response` | `f64` / `f32` | 97 each | 4.00 / 4.00 |

The spec records tests at `zeta` = 0, 0.05, 1 and 2. These are measurements, not a guarantee for every input.

## Pitfalls

- `u` is not a length. Multiply `u` and `v` by `p0 / k`.
- Do not swap `td` and `t`. Measure `t` from the start of the load, not from the end of the pulse.
- `tr` is a rise time, not a load rate. For `tr = 0`, use `step_response`.
- Keep `t`, `td`, `tr` and the period in one time unit.

## Related

- [Free vibration of a damped SDOF system](free-vibration-of-damped-sdof.md)
- [Time histories from sampled loads](time-history-from-sampled-loads.md) for any other load shape
- [Source and rustdoc](../../src/pulse.rs), [spec](../../spec/pulse.yaml)
