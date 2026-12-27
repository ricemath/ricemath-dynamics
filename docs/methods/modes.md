# Methods of `modes`

What each public function of `src/modes.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## modes

Solves `K phi = omega2 M phi` with `phi_j^T M phi_j = 1` for symmetric `n` by `n` matrices. Steps of the code: (1) Cholesky `M = L L^T` (error `NotPositiveDefinite` for a pivot <= 0); (2) `A = L^-1 K L^-T`, symmetrised; (3) cyclic Jacobi rotations on `A` with `V = I`, stop when the off-diagonal sum of squares is <= `EPSILON^2` times the total, at most 30 sweeps (error `NotConverged`); (4) `omega2 = diag(A)`, `phi_j = L^-T v_j`; (5) sort by rising `omega2` and make the first large component of each mode positive. Work memory `modes_work_len(n)`.

Derivation: write `K phi = l M phi` with `M = L L^T`, and put `y = L^T phi`, so `phi = L^-T y`. Then `K L^-T y = l L y`; multiply by `L^-1`: `L^-1 K L^-T y = l y`, i.e. `A y = l y` with `A = L^-1 K L^-T`. `A` is symmetric (`A^T = L^-1 K^T L^-T = A`). By the spectral theorem `A` has real eigenvalues `l_j` and an orthonormal set of eigenvectors `y_j`. Then `phi_j = L^-T y_j` has `phi_i^T M phi_j = y_i^T L^-1 L L^T L^-T y_j = y_i^T y_j = delta_ij` and `phi_i^T K phi_j = y_i^T A y_j = l_j delta_ij`. Jacobi rotation: for a symmetric `A` and a plane `(p, q)` with `a_pq != 0`, the rotation `R` with angle `t` changes only rows and columns `p`, `q`. The new off-diagonal entry is `a'_pq = (a_pp - a_qq) sin(t) cos(t) + a_pq (cos^2 t - sin^2 t) = ((a_pp - a_qq)/2) sin(2t) + a_pq cos(2t)`. It is zero when `cot(2t) = (a_qq - a_pp)/(2 a_pq)`. The rotation is orthogonal, so the sum of squares of all entries stays the same, and the diagonal sum of squares grows by `2 a_pq^2`; thus the off-diagonal sum of squares decreases by `2 a_pq^2` (and the other entries of rows `p`, `q` keep their sum of squares). The sweeps zero each pair in turn; the off-diagonal sum of squares never increases and the cyclic method converges, which the code tests with its stop rule. The eigenvectors are the product of the rotations (`V`). After the stop `omega2 = diag(A)`, and the modes are sorted by rising `omega2`, with the sign fixed.

## modes_work_len

Definition: the work slice of `modes` needs `3 * n * n` values (the matrices `L`, `A` and `V`). No error.
