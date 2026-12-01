//! Steady-state response of a damped SDOF system to a harmonic force: the dynamic
//! amplification factors, the phase angle, the transmissibility and the resonance peak.
//!
//! Status: planned. Row `HARMONIC-RESPONSE` writes this module and its test file `tests/harmonic.rs`,
//! and sets `status: implemented` in `spec/harmonic.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn harmonic_response<T: Float>(zeta: T, r: T) -> Result<[T; 5], Error<T>>
//! pub fn resonance_peak<T: Float>(zeta: T) -> Result<[T; 2], Error<T>>
//! ```
//!
//! `r` is the frequency ratio (forcing frequency / natural frequency). `harmonic_response`
//! gives `[rd, phase, rv, ra, tr]`, this operation order:
//!
//! ```text
//! d = (1 - r) * (1 + r);  q = 2 * zeta * r
//! rd = 1 / hypot(d, q);   phase = atan2(q, d)          (radians, in [0, pi])
//! rv = r * rd;  ra = r * (r * rd);  tr = rd * hypot(1, q)
//! ```
//!
//! Inputs: `zeta` finite and >= 0 (`InvalidInput` `"zeta"`); `r` finite and >= 0 (`"r"`);
//! `zeta == 0` and `r == 1` (resonance without damping) gives `InvalidInput` `"r"`.
//!
//! `resonance_peak` gives `[r_peak, rd_peak]`: `x = 1 - 2 * (zeta * zeta)`; when `x > 0`:
//! `r_peak = sqrt(x)`, `rd_peak = 1 / (2 * zeta * sqrt((1 - zeta) * (1 + zeta)))`; else (no
//! peak above `r = 0`) `[0, 1]`. Input: `zeta` finite and > 0 (`"zeta"`).
//!
//! Fixture rows: `harmonic_response` (`args` = `zeta,r`, `index` 0 to 4) and `resonance_peak`
//! (`args` = `zeta`, `index` 0 to 1).
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
