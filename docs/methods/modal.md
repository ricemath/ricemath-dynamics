# Methods of `modal`

What each public function of `src/modal.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## cqc

Combines modal peaks: `big = max |r_i|`, `q_i = r_i / big`, `acc = sum_i sum_j rho(omega_j / omega_i, zeta) q_i q_j` (i outer, j inner), result `sqrt(max(acc, 0)) big`, 0 when `big = 0`. `rho` is `cqc_correlation`. Source as for `cqc_correlation` (not read), so it stays in the gap list. Range: `r` not empty and finite; `omega` the same length, finite and > 0; `zeta` finite and > 0.

## cqc_correlation

Calculates the correlation coefficient of two modes with frequency ratio `beta = omega_j / omega_i` and one damping ratio `zeta` (white-noise input): `rho = 8 zeta^2 (1 + beta) beta^1.5 / ((1 - beta^2)^2 + 4 zeta^2 beta (1 + beta)^2)`, evaluated as `num / (d d + 4 zeta zeta beta (1 + beta)^2)` with `d = (1 - beta)(1 + beta)`. The formula is published in Der Kiureghian (1981) per the spec; that paper was not read here (`read: none`), so the function stays in the gap list. Range: `beta` and `zeta` finite and > 0.

## modal_force_frf

Writes complex displacement amplitudes for a force proportional to `exp(i w t)` as a sum over mass-normalized modes in increasing mode order. The formula is from a book that nobody read here; it stays in the gap list.

## modal_ground_frf

Writes the displacement relative to the ground per unit harmonic ground acceleration: `-sum_j phi_j gamma_j H_j` from a mass-normalized `ModalBasis`. The formula is from a book that nobody read here; it stays in the gap list.

## modal_time_history

Writes the displacement history of one degree of freedom of a classically damped system under a ground record, from rest, by superposition of modes: mode `j` is the oscillator `omega_j = sqrt(omega2[j])` with damping ratio `zeta`, driven by the ground record scaled by its participation factor. The method is from a book that nobody read here; the details are in the rustdoc and spec. It stays in the gap list.

## participation

Definition: for a mode `phi` and an influence vector `iota` with the row-major mass matrix `m`, `gamma = phi^T M iota / phi^T M phi` and `m_eff = gamma * phi^T M iota`. The code sums `M iota` and `M phi` row by row (j rising), forms `ln = phi^T M iota` and `mn = phi^T M phi`, and returns `[ln / mn, gamma ln]`. Range: `n >= 1`, finite inputs, `mn > 0` (else `InvalidInput` of `phi`).

## srss

Definition: the square root of the sum of squares of the modal peak responses, `sqrt(sum r_i^2)`. The code divides by `big = max |r_i|` before squaring and multiplies the root back (no overflow or underflow of the squares); `big = 0` gives 0. Range: `r` not empty, each value finite.
