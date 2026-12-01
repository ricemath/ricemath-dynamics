//! Response of a damped SDOF system from rest to a unit step force, a rectangular pulse and a
//! ramp to a constant force (per unit static deflection).
//!
//! Status: planned. Row `PULSE-RESPONSES` writes this module and its test file `tests/pulse.rs`,
//! and sets `status: implemented` in `spec/pulse.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn step_response<T: Float>(sys: &Sdof<T>, t: T) -> Result<[T; 2], Error<T>>
//! pub fn rectangular_pulse_response<T: Float>(sys: &Sdof<T>, td: T, t: T) -> Result<[T; 2], Error<T>>
//! pub fn ramp_step_response<T: Float>(sys: &Sdof<T>, tr: T, t: T) -> Result<[T; 2], Error<T>>
//! ```
//!
//! Each function gives `[u, v]` at time `t` from rest, with `u` in units of the static
//! deflection `p0 / k` (the load per unit mass is `omega^2` times the shape). Write each one
//! with `crate::free::free_response` (seed; it covers every `zeta`):
//!
//! ```text
//! step_response:  f = free_response(sys, -1, 0, t);  [1 + f.u, f.v]
//! rectangular_pulse_response:  t <= td: step_response(sys, t)
//!     else: (u1, v1) = step_response(sys, td); f = free_response(sys, u1, v1, t - td); [f.u, f.v]
//! ramp_step_response:  t <= tr: f = free_response(sys, 2 * zeta / (omega * tr), -(1 / tr), t)
//!         [(t - 2 * zeta / omega) / tr + f.u, 1 / tr + f.v]
//!     else: (u1, v1) = ramp_step_response(sys, tr, tr); f = free_response(sys, u1 - 1, v1, t - tr)
//!         [1 + f.u, f.v]
//! ```
//!
//! Inputs, in this order: `td` or `tr` finite and > 0 (`InvalidInput` `"td"` / `"tr"`); `t`
//! finite and >= 0 (`"t"`).
//!
//! Fixture rows: `args` = `omega,zeta,t` (step), `omega,zeta,td,t`, `omega,zeta,tr,t`; `index`
//! 0 (u) and 1 (v).
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
