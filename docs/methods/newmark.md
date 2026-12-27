# Methods of `newmark`

What each public function of `src/newmark.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## newmark

Newmark-beta steps for `u'' + 2 zeta omega u' + omega^2 u = p` on samples `t_i = i dt` with the user's `gamma` and `beta`. Constants: `c1 = 1/(beta dt^2)`, `c2 = 1/(beta dt)`, `c3 = 1/(2 beta) - 1`, `c4 = gamma/(beta dt)`, `c5 = gamma/beta - 1`, `c6 = dt (gamma/(2 beta) - 1)`, `kh = w2 + 2 s c4 + c1`. Each step: `ph = p_i + (c1 u + c2 v + c3 a) + 2 s (c4 u + c5 v + c6 a)`, `u' = ph / kh`, `a' = c1 (u' - u) - c2 v - c3 a`, `v' = v + dt ((1 - gamma) a + gamma a')`. Start `a0 = p0 - 2 s v0 - w2 u0`.

Derivation: the scheme is defined by two relations (a family with the two parameters `gamma` and `beta`): `u1 = u0 + dt v0 + dt^2 ((1/2 - beta) a0 + beta a1)` and `v1 = v0 + dt ((1 - gamma) a0 + gamma a1)`, with the equation of motion `m a1 + c v1 + k u1 = p1` satisfied at `t1`. Solve the first for `a1`: `beta dt^2 a1 = u1 - u0 - dt v0 - dt^2 (1/2 - beta) a0`, so `a1 = c1 (u1 - u0) - c2 v0 - c3 a0` with `c1 = 1/(beta dt^2)`, `c2 = 1/(beta dt)` and `c3 = (1/2 - beta)/beta = 1/(2 beta) - 1`. Put this `a1` into the second: `v1 = v0 + dt (1 - gamma) a0 + dt gamma (c1 (u1 - u0) - c2 v0 - c3 a0)`. Collect: the factor of `(u1 - u0)` is `dt gamma c1 = gamma/(beta dt) = c4`; of `v0` it is `1 - gamma/beta = -c5` with `c5 = gamma/beta - 1`; of `a0` it is `dt (1 - gamma - gamma c3) = dt (1 - gamma/(2 beta)) = -c6` with `c6 = dt (gamma/(2 beta) - 1)`. So `v1 = c4 (u1 - u0) - c5 v0 - c6 a0`. Put `a1` and `v1` into `m a1 + c v1 + k u1 = p1`: `m (c1 (u1 - u0) - c2 v0 - c3 a0) + c (c4 (u1 - u0) - c5 v0 - c6 a0) + k u1 = p1`. Move the known terms to the right: `(k + c4 c + c1 m) u1 = p1 + m (c1 u0 + c2 v0 + c3 a0) + c (c4 u0 + c5 v0 + c6 a0)`. With `m = 1`, `c = 2 s`, `k = w2` this is `kh u1 = ph` of the code. Then `a1` and `v1` follow from the two relations. For `gamma = 1/2`, `beta = 1/4` the acceleration is constant in the step, `a = (a0 + a1)/2`: integrating twice gives the first relation (`dt^2 (a0 + a1)/4 = dt^2 ((1/4) a0 + (1/4) a1)`) and the second. The two constants `gamma` and `beta` are those the user passes.

## newmark_bilinear

Steps a bilinear kinematic spring (initial stiffness `omega^2`, yield force per unit mass, post-yield stiffness `hardening omega^2`) from rest by average-acceleration Newmark. Output rows `[u, v, a, fs]`.

Derivation: the step is that of `newmark` with `gamma = 1/2`, `beta = 1/4` (`c1 = 4/dt^2`, `c2 = 4/dt`, `c4 = 2/dt`, `c3 = c5 = 1`, `c6 = 0`), but the term `k u1` of the equation of motion is the restoring force `f(u1)` of the spring: `a1 + c v1 + f(u1) = p1` per unit mass, with `c = 2 zeta omega`. Put `ph = p1 + (c1 u0 + c2 v0 + a0) + c (c4 u0 + v0)` and `dynamic = c1 + c c4`; the equation is `dynamic u1 + f(u1) = ph`, a scalar equation. The spring is elastic-plastic with kinematic hardening: elastic line `f = k u - (1 - h) k up` with `k = omega^2` and plastic offset `up` (the elastic line passes through the last point of the hardening line); it yields when `|k (u - up)| > fy`; on the hardening line `f = h k u + (1 - h) s fy`, `s = +-1` the sign of the yield side, `h = hardening`. The branch test of the code: first assume the elastic branch, `un = (ph + (1 - h) k up)/(dynamic + k)` and the trial force `k (un - up)`. If `|trial| <= fy` the branch is consistent, and `fs = k un - (1 - h) k up`. If `|trial| > fy`, the step is on the hardening line of the side of the sign of the trial: `dynamic u1 + h k u1 + (1 - h) s fy = ph`, so `un = (ph - (1 - h) s fy)/(dynamic + h k)`, the new offset is `up = un - s fy/k` and `fs = h k un + (1 - h) s fy`. Each step solves one linear scalar equation for the branch that is consistent. Unloading from the hardening line uses the elastic line through the new offset in the next step. Then `a1 = c1 (u1 - u0) - c2 v0 - a0` and `v1 = v0 + dt (a0 + a1)/2`.

## newmark_mdof

Average-acceleration Newmark for `M a + C v + K u = p` with row-major matrices, load rows of `n` values and `init = [u0, v0]`; the output is `[u, v, a]` for each sample; no allocation.

Derivation: the scheme and its constants are those of `newmark` with `gamma = 1/2` and `beta = 1/4`, so `c1 = 4/dt^2`, `c2 = 4/dt`, `c3 = 1`, `c4 = 2/dt`, `c5 = 1`, `c6 = 0`. The derivation of `newmark` holds for vectors and matrices when `m`, `c`, `k` are `M`, `C`, `K` (the relations are linear in the vectors, and the factors are scalars): `(K + c4 C + c1 M) u1 = p1 + M (c1 u0 + c2 v0 + c3 a0) + C (c4 u0 + c5 v0 + c6 a0)`. The code forms the effective matrix `K + c4 C + c1 M` once, solves the `n` by `n` system for `u1` at each sample with the work slice (`newmark_mdof_work_len`), then `a1 = c1 (u1 - u0) - c2 v0 - c3 a0` and `v1 = v0 + dt (a0 + a1)/2`. The start acceleration solves `M a0 = p0 - C v0 - K u0`.

## newmark_mdof_work_len

Definition: the work length of `newmark_mdof` is `2 n n + 2 n`, saturating at `usize::MAX` on overflow.
