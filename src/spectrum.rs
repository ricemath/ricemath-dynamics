//! The elastic response spectrum of a ground acceleration record: spectral displacement,
//! pseudo-velocity and pseudo-acceleration for each period.
//!
//! Status: planned. Row `RESPONSE-SPECTRUM` writes this module and its test file `tests/spectrum.rs`,
//! and sets `status: implemented` in `spec/spectrum.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn response_spectrum<T: Float>(ag: &[T], dt: T, zeta: T, periods: &[T], out: &mut [[T; 3]]) -> Result<(), Error<T>>
//! ```
//!
//! For each period `T_j`: `sys = Sdof::from_period(T_j, zeta)?`,
//! `sd = crate::piecewise::piecewise_peak(&sys, dt, ag)?` (the peak of `|u|` does not change
//! with the sign of the load, so `ag` is passed as it is), `w = sys.omega`, and
//! `out[j] = [sd, w * sd, w * (w * sd)]` (SD, PSV, PSA in the units of `ag`).
//!
//! Inputs, in this order: `ag` not empty, each value finite (`InvalidInput` `"ag"`); `dt`
//! finite and > 0 (`"dt"`); `zeta` finite and >= 0 (`"zeta"`); `periods` not empty, each value
//! finite and > 0 (`"periods"`); `out.len() >= periods.len()` (`"out"`). No allocation.
//!
//! Fixture rows: `args` = `dt,zeta,n,period` (one period per row), `record` = the ground
//! acceleration, `index` 0 to 2; the case `short_out` passes an empty `out`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
