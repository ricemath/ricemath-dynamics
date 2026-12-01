//! Modal combination helpers: participation factors and effective modal masses, and the SRSS
//! and CQC combination of peak modal responses.
//!
//! Status: planned. Row `MODAL-COMBINATION` writes this module and its test file `tests/modal.rs`,
//! and sets `status: implemented` in `spec/modal.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn participation<T: Float>(m: &[T], n: usize, phi: &[T], iota: &[T]) -> Result<[T; 2], Error<T>>
//! pub fn srss<T: Float>(r: &[T]) -> Result<T, Error<T>>
//! pub fn cqc_correlation<T: Float>(beta: T, zeta: T) -> Result<T, Error<T>>
//! pub fn cqc<T: Float>(r: &[T], omega: &[T], zeta: T) -> Result<T, Error<T>>
//! ```
//!
//! `participation` gives `[gamma, m_eff]` of one mode `phi` (n values) for the influence vector
//! `iota` (n values) and the mass matrix `m` (n by n, row by row):
//!
//! ```text
//! ln = 0; mn = 0
//! for i: mi = sum_j m[i n + j] iota[j]; mf = sum_j m[i n + j] phi[j]   (j rising, from 0)
//!        ln = ln + phi[i] mi;  mn = mn + phi[i] mf
//! gamma = ln / mn;  m_eff = gamma * ln
//! ```
//!
//! Inputs: `n >= 1` (`"n"`); `m` at least `n n` finite values (`"m"`); `phi` at least `n`
//! finite values (`"phi"`); `iota` the same (`"iota"`); `mn <= 0` gives `"phi"`.
//!
//! `srss`: `big = max |r_i|`; `big == 0`: 0; else `sqrt(sum (r_i / big)^2) * big` (no overflow
//! or underflow of the squares). Input: `r` not empty, each value finite (`"r"`).
//!
//! `cqc_correlation`: the correlation coefficient of two modes with frequency ratio
//! `beta = omega_j / omega_i` and the same damping ratio (white-noise input):
//!
//! ```text
//! d = (1 - beta) * (1 + beta)
//! num = 8 * zeta * zeta * (1 + beta) * (beta * sqrt(beta))
//! rho = num / (d * d + 4 * zeta * zeta * beta * ((1 + beta) * (1 + beta)))
//! ```
//!
//! Inputs: `beta` finite and > 0 (`"beta"`); `zeta` finite and > 0 (`"zeta"`).
//!
//! `cqc`: `big = max |r_i|` (`big == 0`: 0), `q_i = r_i / big`,
//! `acc = sum_i sum_j rho(omega_j / omega_i, zeta) q_i q_j` (i outer, j inner, as
//! `acc + rho * q_i * q_j`), result `sqrt(max(acc, 0)) * big`. Inputs: `r` not empty, finite
//! (`"r"`); `omega` the same length as `r`, each finite and > 0 (`"omega"`); `zeta` finite and
//! > 0 (`"zeta"`).
//!
//! Fixture rows: `args` = `n, m row by row, phi, iota` / the list `r` / `beta,zeta` /
//! `zeta, n, r (n values), omega (n values)`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
