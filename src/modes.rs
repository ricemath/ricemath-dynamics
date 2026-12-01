//! Natural frequencies and mass-normalized mode shapes of a small linear MDOF system: the
//! generalized symmetric eigenproblem `K phi = omega^2 M phi`.
//!
//! Status: planned. Row `GENERALIZED-EIGEN` writes this module and its test file `tests/modes.rs`,
//! and sets `status: implemented` in `spec/modes.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub const fn modes_work_len(n: usize) -> usize
//! pub fn modes<T: Float>(k: &[T], m: &[T], n: usize, omega2: &mut [T], phi: &mut [T], work: &mut [T]) -> Result<(), Error<T>>
//! ```
//!
//! `k` and `m` hold symmetric `n` by `n` matrices row by row (`k[i * n + j]`); `m` must be
//! positive definite. `modes_work_len(n) = 3 * n * n`. Results: `omega2[j]` rising, and
//! `phi[j * n + i]` = component `i` of mode `j`, with `phi_j^T M phi_j = 1`. Method (this
//! order; the fixtures were measured with it):
//!
//! ```text
//! 1. Cholesky M = L L^T, column by column: for j: d = m[j][j] - sum_(r<j) L[j][r]^2 (r rising);
//!    d > 0 else Err(NotPositiveDefinite { column: j }); L[j][j] = sqrt(d);
//!    for i > j: L[i][j] = (m[i][j] - sum_(r<j) L[i][r] L[j][r]) / L[j][j]
//! 2. X = L^-1 K (forward solve of each column), A = X L^-T (forward solve of each row of X),
//!    then A[i][j] = A[j][i] = (A[i][j] + A[j][i]) / 2 for i < j
//! 3. cyclic Jacobi on A with V = I: norm2 = sum of all A[i][j]^2 (once, before the sweeps);
//!    at the start of each sweep: off = sum_(p<q) A[p][q]^2; off <= (EPSILON^2) norm2: stop;
//!    else for p in 0 .. n, q in p+1 .. n (A[p][q] == 0: skip):
//!      th = (A[q][q] - A[p][p]) / (2 A[p][q]); t = 1 / (|th| + sqrt(th^2 + 1)), t = -t if th < 0
//!      c = 1 / sqrt(t^2 + 1); s = t c
//!      columns p, q of A: (c A[r][p] - s A[r][q], s A[r][p] + c A[r][q]); then rows p, q the
//!      same; A[p][q] = A[q][p] = 0; columns p, q of V as for A
//!    at most 30 sweeps, else Err(NotConverged { sweeps: 30 })
//! 4. omega2 = diag(A); phi_j = L^-T (column j of V) (back substitution)
//! 5. sort the modes by rising omega2 (equal values keep their order); in each mode the first
//!    component with 2 |x| >= max |x| is made positive (the sign rule)
//! ```
//!
//! Work layout: `work[0 .. n n]` holds `L`, `work[n n .. 2 n n]` holds `A`, the last `n n`
//! hold `V`. Inputs, in this order: `n >= 1` (`InvalidInput` `"n"`); `k` at least `n n`
//! values, each finite (`"k"`); `m` the same (`"m"`); `omega2` at least `n` (`"omega2"`);
//! `phi` at least `n n` (`"phi"`); `work` at least `modes_work_len(n)` (`"work"`).
//!
//! Fixture rows: `args` = `n, k row by row, m row by row`; `index` `j < n`: `omega2[j]`; `index`
//! `n + j * n + i`: component `i` of mode `j` (the case `close`, with two near-equal
//! frequencies, has value rows only); the case `short_work` passes `modes_work_len(n) - 1`.
//!
//! Write the loops without slice indexing (the lint `indexing_slicing` is an error in `src/`): use
//! iterators, `zip`, `windows`, `chunks_exact`, `split_at_mut`, `get` and `get_mut`. Use the
//! crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative}` for the input checks.
