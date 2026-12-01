//! The central difference time-step method (explicit) for a linear SDOF system.
//!
//! Status: planned. Row `CENTRAL-DIFFERENCE` writes this module and its test file `tests/central.rs`,
//! and sets `status: implemented` in `spec/central.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn central_difference<T: Float>(sys: &Sdof<T>, dt: T, p: &[T], init: [T; 2], out: &mut [[T; 3]]) -> Result<(), Error<T>>
//! ```
//!
//! Same sampling and output as `crate::newmark` (`out[i] = [u_i, v_i, a_i]`, `i < n`). The
//! method is stable only for `omega * dt < 2`. Operation order (`s = zeta * omega`,
//! `w2 = omega * omega`):
//!
//! ```text
//! a = p[0] - 2 * s * v0 - w2 * u0;  out[0] = [u0, v0, a]
//! um = u0 - dt * v0 + dt * dt / 2 * a          (u at t = -dt)
//! kh = 1 / (dt * dt) + s / dt;  ca = 1 / (dt * dt) - s / dt;  cb = w2 - 2 / (dt * dt)
//! u = u0
//! for i in 0 .. n:
//!     un = (p[i] - ca * um - cb * u) / kh      (u at t_(i+1))
//!     i >= 1: out[i] = [u, (un - um) / (2 * dt), (un - 2 * u + um) / (dt * dt)]
//!     (um, u) = (u, un)
//! ```
//!
//! Inputs, in this order: `dt` finite and > 0 (`InvalidInput` `"dt"`); `p` not empty, each
//! value finite (`"p"`); `init` finite (`"u0"`, `"v0"`); `out.len() >= p.len()` (`"out"`); then
//! `omega * dt >= 2` gives `Error::Unstable { limit: 2 / omega }`.
//!
//! Fixture rows: `args` = `omega,zeta,dt,u0,v0,n`, `record`, `index` = `3 * i + c`; the case
//! `short_out` passes `n - 1` rows; the case `unstable` must give `Unstable`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
