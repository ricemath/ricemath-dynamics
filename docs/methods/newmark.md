# Methods of `newmark`

What each public function of `src/newmark.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## newmark

Newmark-beta steps for `u'' + 2 zeta omega u' + omega^2 u = p` on samples `t_i = i dt` with the user's `gamma` and `beta`. Constants: `c1 = 1/(beta dt^2)`, `c2 = 1/(beta dt)`, `c3 = 1/(2 beta) - 1`, `c4 = gamma/(beta dt)`, `c5 = gamma/beta - 1`, `c6 = dt (gamma/(2 beta) - 1)`, `kh = w2 + 2 s c4 + c1`. Each step: `ph = p_i + (c1 u + c2 v + c3 a) + 2 s (c4 u + c5 v + c6 a)`, `u' = ph / kh`, `a' = c1 (u' - u) - c2 v - c3 a`, `v' = v + dt ((1 - gamma) a + gamma a')`. Start `a0 = p0 - 2 s v0 - w2 u0`. The Newmark (1959) paper was not read (`read: none`; the publication data were checked in Crossref), so the function stays in the gap list.

## newmark_bilinear

Steps a bilinear kinematic spring (initial stiffness `omega^2`, yield force per unit mass, post-yield stiffness `hardening omega^2`) from rest by average-acceleration Newmark. Details are in the rustdoc and spec; the source is a book that nobody read here. It stays in the gap list.

## newmark_mdof

Average-acceleration Newmark for `M a + C v + K u = p` with row-major matrices, load rows of `n` values and `init = [u0, v0]`; the output is `[u, v, a]` for each sample; no allocation. Details are in the rustdoc and spec; the Newmark (1959) paper was not read, so it stays in the gap list.

## newmark_mdof_work_len

Definition: the work length of `newmark_mdof` is `2 n n + 2 n`, saturating at `usize::MAX` on overflow.
