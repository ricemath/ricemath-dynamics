# Methods of `central`

What each public function of `src/central.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## central_difference

Central difference method for `u'' + 2 zeta omega u' + omega^2 u = p` on samples `t_i = i dt`. Start: `a0 = p0 - 2 s v0 - w2 u0` (`s = zeta omega`, `w2 = omega^2`), `u_(-1) = u0 - dt v0 + dt^2 a0 / 2`. Each step: `u_(i+1) = (p_i - ca u_(i-1) - cb u_i) / kh` with `kh = 1/dt^2 + s/dt`, `ca = 1/dt^2 - s/dt`, `cb = w2 - 2/dt^2`; the velocity and acceleration of sample i are central differences of the neighbouring displacements. Stable only for `omega dt < 2`. Output `[u, v, a]` per sample, `out[0]` is the start state. The source is a book that nobody read here; the function stays in the gap list.
