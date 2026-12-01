//! The Newmark-beta time-step method for a linear SDOF system under a sampled load.
//!
//! Status: planned. Row `NEWMARK-BETA` writes this module and its test file `tests/newmark.rs`,
//! and sets `status: implemented` in `spec/newmark.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn newmark<T: Float>(sys: &Sdof<T>, gamma: T, beta: T, dt: T, p: &[T], init: [T; 2], out: &mut [[T; 3]]) -> Result<(), Error<T>>
//! ```
//!
//! The load `p` (force per unit mass, or `-ag`) is sampled at `t_i = i dt`, `i = 0 .. n`
//! (`n = p.len()`). `init = [u0, v0]`. The function writes `out[i] = [u_i, v_i, a_i]` for
//! `i < n`. `gamma = 1/2, beta = 1/4` is the average acceleration method (unconditionally
//! stable); `gamma = 1/2, beta = 1/6` is the linear acceleration method. Operation order (the
//! fixtures were measured with it; `s = zeta * omega`, `w2 = omega * omega`):
//!
//! ```text
//! a = p[0] - 2 * s * v0 - w2 * u0;  out[0] = [u0, v0, a]
//! c1 = 1 / (beta * dt * dt); c2 = 1 / (beta * dt); c3 = 1 / (2 * beta) - 1
//! c4 = gamma / (beta * dt); c5 = gamma / beta - 1; c6 = dt * (gamma / (2 * beta) - 1)
//! kh = w2 + 2 * s * c4 + c1
//! for i in 1 .. n:
//!     ph = p[i] + (c1 * u + c2 * v + c3 * a) + 2 * s * (c4 * u + c5 * v + c6 * a)
//!     un = ph / kh
//!     an = c1 * (un - u) - c2 * v - c3 * a
//!     vn = v + dt * ((1 - gamma) * a + gamma * an)
//!     (u, v, a) = (un, vn, an);  out[i] = [u, v, a]
//! ```
//!
//! Inputs, in this order: `gamma`, `beta`, `dt` finite and > 0 (`InvalidInput` `"gamma"`,
//! `"beta"`, `"dt"`); `p` not empty and each value finite (`"p"`); `init[0]`, `init[1]` finite
//! (`"u0"`, `"v0"`); `out.len() >= p.len()` (`"out"`). No allocation.
//!
//! Fixture rows: `args` = `omega,zeta,gamma,beta,dt,u0,v0,n`, `record` = the load (the first
//! `n` values); `index` = `3 * i + c` (c: 0 u, 1 v, 2 a); method `average` or `linear`; the case
//! `short_out` passes an `out` of `n - 1` rows.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
