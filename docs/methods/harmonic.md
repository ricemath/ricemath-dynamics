# Methods of `harmonic`

What each public function of `src/harmonic.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## harmonic_response

Calculates the steady-state factors of the system under a harmonic force at the frequency ratio `r = forcing / natural`: `[rd, rv, ra, phase, tr]` in the code order of the array.

Derivation: for `u'' + 2 zeta omega u' + omega^2 u = p0 exp(i w t)` take `u = U exp(i w t)`. Then `U (omega^2 - w^2 + 2 i zeta omega w) = p0`, so with `r = w / omega`, `U omega^2 / p0 = 1 / ((1 - r^2) + i 2 zeta r)`. Write `d = (1 - r)(1 + r)` and `q = 2 zeta r`. The displacement amplification is the modulus `rd = 1 / hypot(d, q)` and the phase lag is `atan2(q, d)` in `[0, pi]`. The velocity amplitude is `w` times the displacement amplitude, so `rv = r rd`; the acceleration amplitude is `w^2` times, so `ra = r (r rd)`. The force passed through the spring and damper is `k U + c i w U = k U (1 + i 2 zeta r)`, so the transmissibility is `tr = rd hypot(1, q)`.

Range: `zeta` finite and >= 0, `r` finite and >= 0; `zeta = 0` with `r = 1` has no finite steady state and is an error.

## resonance_peak

Calculates `[r_peak, rd_peak]`: the frequency ratio where the displacement amplification is largest, and its value.

Derivation: `Rd = 1 / sqrt(f)` with `f(x) = (1 - x)^2 + 4 zeta^2 x`, `x = r^2 >= 0`. `f'(x) = -2 (1 - x) + 4 zeta^2 = 0` gives `x = 1 - 2 zeta^2`, a minimum of `f` (`f'' = 2 > 0`). It is in the range only when `x > 0`. Then `f = (2 zeta^2)^2 + 4 zeta^2 (1 - 2 zeta^2) = 4 zeta^2 (1 - zeta^2)`, so `r_peak = sqrt(x)` and `rd_peak = 1 / (2 zeta sqrt((1 - zeta)(1 + zeta)))`. When `x <= 0`, `f' >= 0` for all `x >= 0`, so the largest `Rd` is at `r = 0` and the code returns `[0, 1]`. Range: `zeta` finite and > 0.
