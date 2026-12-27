# Methods of `central`

What each public function of `src/central.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## central_difference

Central difference method for `u'' + 2 zeta omega u' + omega^2 u = p` on samples `t_i = i dt`. Start: `a0 = p0 - 2 s v0 - w2 u0` (`s = zeta omega`, `w2 = omega^2`), `u_(-1) = u0 - dt v0 + dt^2 a0 / 2`. Each step: `u_(i+1) = (p_i - ca u_(i-1) - cb u_i) / kh` with `kh = 1/dt^2 + s/dt`, `ca = 1/dt^2 - s/dt`, `cb = w2 - 2/dt^2`; the velocity and acceleration of sample i are central differences of the neighbouring displacements. Stable only for `omega dt < 2`. Output `[u, v, a]` per sample, `out[0]` is the start state.

Derivation: Taylor series give `u_(i+1) = u_i + dt v_i + dt^2 a_i/2 + O(dt^3)` and `u_(i-1) = u_i - dt v_i + dt^2 a_i/2 + O(dt^3)`. Subtract: `v_i = (u_(i+1) - u_(i-1))/(2 dt) + O(dt^2)`. Add: `a_i = (u_(i+1) - 2 u_i + u_(i-1))/dt^2 + O(dt^2)`. Insert both in the equation at `t_i`: `(u_(i+1) - 2 u_i + u_(i-1))/dt^2 + 2 s (u_(i+1) - u_(i-1))/(2 dt) + w2 u_i = p_i`. Collect the terms of `u_(i+1)`: `u_(i+1) (1/dt^2 + s/dt) = p_i - (1/dt^2 - s/dt) u_(i-1) - (w2 - 2/dt^2) u_i`, which is `kh`, `ca`, `cb` of the code. The step needs `u_(i-1)`, so for `i = 0` the Taylor step back `u_(-1) = u0 - dt v0 + dt^2 a0/2` is used, with `a0` from the equation at `t = 0`. Stability without damping (`s = 0`, `p = 0`): try `u_i = r^i`. Then `r^2 - (2 - w2 dt^2) r + 1 = 0`. The product of the roots is 1. The roots are complex with `|r| = 1` when the discriminant `(2 - w2 dt^2)^2 - 4 <= 0`, i.e. `|2 - w2 dt^2| <= 2`, i.e. `omega dt <= 2`. For `omega dt > 2` one root has `|r| > 1` and the solution grows. The code takes `omega dt < 2`.

