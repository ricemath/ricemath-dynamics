//! The exact solution of a linear SDOF system for a load that is linear between samples
//! (piecewise exact method), and the peak displacement from rest.
//!
//! [`piecewise_exact`] writes every sample `[u, v, a]`; [`piecewise_peak`] returns the largest
//! absolute displacement from rest. Replay and route P tests are in `tests/piecewise.rs`; the
//! formulas and validation routes are in `spec/piecewise.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn piecewise_exact<T: Float>(sys: &Sdof<T>, dt: T, p: &[T], init: [T; 2], out: &mut [[T; 3]]) -> Result<(), Error<T>>
//! pub fn piecewise_peak<T: Float>(sys: &Sdof<T>, dt: T, p: &[T]) -> Result<T, Error<T>>
//! ```
//!
//! Between two samples the load is `p_i + (p_(i+1) - p_i) tau / dt`. The particular solution is
//! `(p_i + dp tau / dt) / w2 - 2 s dp / (dt w2^2)`; the rest is a free vibration. Get
//! `(ec, es) = crate::free::transition(sys, dt)` once (seed, crate-internal: `E C` and `E S`
//! at `dt`), then (`s = zeta * omega`, `w2 = omega * omega`):
//!
//! ```text
//! out[0] = [u0, v0, p[0] - 2 * s * v0 - w2 * u0]
//! for i in 0 .. n - 1:
//!     dp = p[i+1] - p[i]
//!     up0 = p[i] / w2 - 2 * s * dp / (dt * w2 * w2);  vp = dp / (dt * w2)
//!     x0 = u - up0;  y0 = v - vp
//!     u = up0 + dp / w2 + (ec * x0 + es * (y0 + s * x0))
//!     v = vp + (ec * y0 - es * (s * y0 + w2 * x0))
//!     out[i+1] = [u, v, p[i+1] - 2 * s * v - w2 * u]
//! ```
//!
//! `piecewise_peak` runs the same steps from rest (`u0 = v0 = 0`) without an output slice and
//! gives `max |u_i|` over every sample (the response spectrum row calls it).
//!
//! Inputs, in this order: `dt` finite and > 0 (`InvalidInput` `"dt"`); `p` not empty, each
//! value finite (`"p"`); `init` finite (`"u0"`, `"v0"`); `out.len() >= p.len()` (`"out"`).
//!
//! Fixture rows: `piecewise_exact` (`args` = `omega,zeta,dt,u0,v0,n`, `record`, `index` =
//! `3 * i + c`, the case `short_out` passes `n - 1` rows) and `piecewise_peak` (`args` =
//! `omega,zeta,dt,n`, `index` 0).
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
