# Methods of `modes`

What each public function of `src/modes.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## modes

Solves `K phi = omega2 M phi` with `phi_j^T M phi_j = 1` for symmetric `n` by `n` matrices. Steps of the code: (1) Cholesky `M = L L^T` (error `NotPositiveDefinite` for a pivot <= 0); (2) `A = L^-1 K L^-T`, symmetrised; (3) cyclic Jacobi rotations on `A` with `V = I`, stop when the off-diagonal sum of squares is <= `EPSILON^2` times the total, at most 30 sweeps (error `NotConverged`); (4) `omega2 = diag(A)`, `phi_j = L^-T v_j`; (5) sort by rising `omega2` and make the first large component of each mode positive. Work memory `modes_work_len(n)`. The method is from Golub and Van Loan per the spec (not read), so it stays in the gap list.

## modes_work_len

Definition: the work slice of `modes` needs `3 * n * n` values (the matrices `L`, `A` and `V`). No error.
