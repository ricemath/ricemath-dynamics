# Methods of `system`

What each public function of `src/system.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## Sdof::damped_omega

Definition: the damped circular frequency is `omega_d = omega sqrt(1 - zeta^2)` for `zeta < 1`; the code computes `omega * sqrt((1 - zeta) (1 + zeta))`. For `zeta >= 1` there is no oscillation and the function returns 0. No error.

## Sdof::from_mass_stiffness

Derivation: the equation `m u'' + c u' + k u = P(t)` divided by `m` is `u'' + (c/m) u' + (k/m) u = P/m`. Compare with `u'' + 2 zeta omega u' + omega^2 u = p`: `omega^2 = k/m` and `2 zeta omega = c/m`, so `zeta = c / (2 m omega) = c / (2 sqrt(k m))`. The code computes `omega = sqrt(k / m)` and `zeta = c / (2 (sqrt(k) sqrt(m)))`. Inputs: `m`, `k` finite and > 0, `c` finite and >= 0 (`InvalidInput` otherwise); the result goes through `Sdof::new`.

## Sdof::from_period

Definition: `omega = TAU / period`, with `TAU = 2 pi`. The function checks `period` finite and > 0 and `zeta` finite and >= 0, then calls `Sdof::new` (so a result that is subnormal or not finite is an error of `omega`).

## Sdof::new

Definition: the system `u'' + 2 zeta omega u' + omega^2 u = p` is stored as the two numbers `omega` (rad/s) and `zeta` (dimensionless). The function checks `omega` finite and > 0 and not subnormal, and `zeta` finite and >= 0; otherwise it returns `InvalidInput` with the name of the argument. No other step.

## Sdof::period

Definition: the period of the undamped motion is `T = TAU / omega` (TAU = 2 pi), in the time unit of `omega`. One division; no error.
