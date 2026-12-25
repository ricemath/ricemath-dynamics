# Methods of `free`

What each public function of `src/free.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## free_response

Free vibration of the system from `u(0) = u0`, `u'(0) = v0`, in one formula for every `zeta`: with `sigma = zeta omega` and `b2 = omega^2 (1 - zeta)(1 + zeta)`, `u = E C u0 + E S (v0 + sigma u0)`, `v = E C v0 - E S (sigma v0 + omega^2 u0)`, `a = -2 sigma v - omega^2 u`, `E = exp(-sigma t)`. `C`, `S` are `cos(bt)`, `sin(bt)/b` for `b2 > 0`, hyperbolic forms for `b2 < 0`, `1` and `t` for `b2 = 0`. The internal `transition` evaluates `E C` and `E S` by a power series in `-b2 t^2` when `|b2| t^2 < 1/16` and by two exponentials for `b2 < 0`. Output `[u, v, a]` at time `t >= 0`. The source is a book that nobody read; no derivation is written here, so it stays in the gap list.
