//! Damping helpers: Rayleigh damping coefficients and ratios, and the damping ratio from a free
//! decay record or from the half-power frequencies.
//!
//! Status: planned. Row `DAMPING-ESTIMATES` writes this module and its test file `tests/damping.rs`,
//! and sets `status: implemented` in `spec/damping.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn rayleigh_coefficients<T: Float>(omega_i: T, omega_j: T, zeta_i: T, zeta_j: T) -> Result<[T; 2], Error<T>>
//! pub fn rayleigh_ratio<T: Float>(a0: T, a1: T, omega: T) -> Result<T, Error<T>>
//! pub fn zeta_from_decay<T: Float>(u_first: T, u_last: T, cycles: u32) -> Result<T, Error<T>>
//! pub fn zeta_from_half_power<T: Float>(f1: T, f2: T) -> Result<T, Error<T>>
//! ```
//!
//! Rayleigh damping `c = a0 m + a1 k` gives `zeta(omega) = a0 / (2 omega) + a1 omega / 2`.
//! `rayleigh_coefficients` gives `[a0, a1]` so that the two modes get `zeta_i`, `zeta_j`:
//!
//! ```text
//! d = (omega_j - omega_i) * (omega_j + omega_i)
//! a0 = 2 * omega_i * omega_j * (zeta_i * omega_j - zeta_j * omega_i) / d
//! a1 = 2 * (zeta_j * omega_j - zeta_i * omega_i) / d
//! ```
//!
//! Inputs: `omega_i` finite and > 0 (`"omega_i"`); `omega_j` finite, > 0 and not equal to
//! `omega_i` (`"omega_j"`); `zeta_i`, `zeta_j` finite and >= 0 (`"zeta_i"`, `"zeta_j"`).
//!
//! `rayleigh_ratio`: `a0 / (2 * omega) + a1 * omega / 2`; inputs `a0`, `a1` finite (`"a0"`,
//! `"a1"`), `omega` finite and > 0 (`"omega"`).
//!
//! `zeta_from_decay`: the logarithmic decrement `delta = ln(u_first / u_last) / cycles` of two
//! peaks `cycles` periods apart, and `zeta = delta / hypot(2 pi, delta)` (exact for viscous
//! damping). Inputs: `u_first` finite and > 0 (`"u_first"`); `u_last` finite, > 0 and
//! <= `u_first` (`"u_last"`); `cycles >= 1` (`"cycles"`).
//!
//! `zeta_from_half_power`: the two frequencies where the displacement amplitude is the peak
//! amplitude over `sqrt(2)`; the exact relation is `sin(2 theta) = 2 zeta sqrt(1 - zeta^2)`,
//! `zeta = sin(theta)`, so
//! `zeta = sin(atan2((f2 - f1) * (f2 + f1), f1 * f1 + f2 * f2) / 2)` (any frequency unit).
//! Inputs: `f1` finite and > 0 (`"f1"`); `f2` finite and > `f1` (`"f2"`).
//!
//! Fixture rows: `args` = `omega_i,omega_j,zeta_i,zeta_j` / `a0,a1,omega` /
//! `u_first,u_last,cycles` / `f1,f2`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
