# Methods of `modal`

What each public function of `src/modal.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## cqc

Combines modal peaks: `big = max |r_i|`, `q_i = r_i / big`, `acc = sum_i sum_j rho(omega_j / omega_i, zeta) q_i q_j` (i outer, j inner), result `sqrt(max(acc, 0)) big`, 0 when `big = 0`. `rho` is `cqc_correlation`. Range: `r` not empty and finite; `omega` the same length, finite and > 0; `zeta` finite and > 0.

Derivation: the response `r = sum_i r_i(t)` is a sum of modal responses, and the variance of the sum is `sum_i sum_j rho_ij sigma_i sigma_j`, with `sigma_i` the standard deviation of mode `i` and `rho_ij` the correlation coefficient of the modal responses (`cqc_correlation` for equal damping, white-noise input). With one peak factor for all modes the peak of mode `i` is `r_i = p sigma_i`, and the peak of the sum is `p sigma` with `sigma^2 = sum_i sum_j rho_ij sigma_i sigma_j`, so the peaks combine in the same way: `r^2 = sum_i sum_j rho_ij r_i r_j`. The code divides by `big = max |r_i|` before the double sum, so the squares cannot overflow, and multiplies the root back. A rounding error can make the sum slightly negative, so it takes `max(acc, 0)`.

## cqc_correlation

Calculates the correlation coefficient of two modes with frequency ratio `beta = omega_j / omega_i` and one damping ratio `zeta` (white-noise input): `rho = 8 zeta^2 (1 + beta) beta^1.5 / ((1 - beta^2)^2 + 4 zeta^2 beta (1 + beta)^2)`, evaluated as `num / (d d + 4 zeta zeta beta (1 + beta)^2)` with `d = (1 - beta)(1 + beta)`. Range: `beta` and `zeta` finite and > 0.

Derivation: two modes `q'' + 2 zeta w q' + w^2 q = n(t)` driven by the same white noise of two-sided density `S` have the impulse response `h(t) = exp(-zeta w t) sin(wd t)/wd`, `wd = w sqrt(1 - zeta^2)`. The covariance is `R12 = 2 pi S integral_0^inf h1 h2 dt`. Use `2 sin a sin b = cos(a - b) - cos(a + b)` and `integral_0^inf exp(-c t) cos(d t) dt = c/(c^2 + d^2)`, with `c = zeta (w1 + w2)`. For equal `zeta`, the factor `1/(wd1 wd2)` stays in front, and `wd1 wd2 = w1 w2 (1 - zeta^2)`; the two cosine integrals with `d = wd1 - wd2` and `d = wd1 + wd2` combine over the common denominator into `R12 = 2 pi S 2 zeta (w1 + w2)/K` with `K = (w1^2 - w2^2)^2 + 4 zeta^2 w1 w2 (w1 + w2)^2`. For `w1 = w2 = w`: `K = 16 zeta^2 w^4`, so `R11 = 2 pi S/(4 zeta w^3)`. Then `rho = R12/sqrt(R11 R22) = 8 zeta^2 (w1 + w2) (w1 w2)^(3/2)/K`. Put `beta = w2/w1` and divide numerator and denominator by `w1^4`: `rho = 8 zeta^2 (1 + beta) beta^(3/2)/((1 - beta^2)^2 + 4 zeta^2 beta (1 + beta)^2)`. The code evaluates this with `(1 - beta^2)` written as `d = (1 - beta)(1 + beta)`.

## modal_force_frf

Writes complex displacement amplitudes for a force proportional to `exp(i w t)` as a sum over mass-normalized modes in increasing mode order.

Derivation: the equation `M u'' + C u' + K u = F exp(i w t)` with `C` modal (see `modal_damping_matrix`). Put `u = sum_j phi_j q_j(t)`, with `Phi^T M Phi = I`, `Phi^T K Phi = diag(omega_j^2)` and `Phi^T C Phi = diag(2 zeta_j omega_j)`. Multiply by `phi_j^T`: `q_j'' + 2 zeta_j omega_j q_j' + omega_j^2 q_j = phi_j^T F exp(i w t)`. For `q_j = Q_j exp(i w t)` we get `Q_j (omega_j^2 - w^2 + 2 i zeta_j omega_j w) = phi_j^T F`, so `Q_j = phi_j^T F/(omega_j^2 - w^2 + 2 i zeta_j omega_j w)`. The amplitude vector is `U = sum_j phi_j Q_j`, accumulated by the code for `j = 0, 1, ...`.

## modal_ground_frf

Writes the displacement relative to the ground per unit harmonic ground acceleration: `-sum_j phi_j gamma_j H_j` from a mass-normalized `ModalBasis`.

Derivation: for a ground acceleration `ag(t) = exp(i w t)` the relative displacement `u` obeys `M u'' + C u' + K u = -M r ag`, with the influence vector `r`. This is the load `F = -M r` of `modal_force_frf`. So `Q_j = -phi_j^T M r / (omega_j^2 - w^2 + 2 i zeta_j omega_j w) = -gamma_j H_j`, with `gamma_j = phi_j^T M r` (participation factor for mass-normalized modes) and `H_j = 1/(omega_j^2 - w^2 + 2 i zeta_j omega_j w)`. Then `U = -sum_j phi_j gamma_j H_j`.

## modal_time_history

Writes the displacement history of one degree of freedom of a classically damped system under a ground record, from rest, by superposition of modes: mode `j` is the oscillator `omega_j = sqrt(omega2[j])` with damping ratio `zeta`, driven by the ground record scaled by its participation factor.

Derivation: with `u = sum_j phi_j q_j` and the equations of `modal_ground_frf` in the time domain, `M u'' + C u' + K u = -M r ag(t)` gives, after multiplication by `phi_j^T`, `q_j'' + 2 zeta_j omega_j q_j' + omega_j^2 q_j = -gamma_j ag(t)` with `gamma_j = phi_j^T M r`. Each `q_j` is one oscillator from rest under the load `-gamma_j ag(t)`. By linearity `q_j = gamma_j` times the response of the unit oscillator to `-ag`, which the code obtains with the piecewise exact method (`piecewise_exact`: derivation there). The displacement of the chosen degree of freedom `i` is `u_i = sum_j phi_ji q_j`; the code adds the modes in rising order.

## participation

Definition: for a mode `phi` and an influence vector `iota` with the row-major mass matrix `m`, `gamma = phi^T M iota / phi^T M phi` and `m_eff = gamma * phi^T M iota`. The code sums `M iota` and `M phi` row by row (j rising), forms `ln = phi^T M iota` and `mn = phi^T M phi`, and returns `[ln / mn, gamma ln]`. Range: `n >= 1`, finite inputs, `mn > 0` (else `InvalidInput` of `phi`).

## srss

Definition: the square root of the sum of squares of the modal peak responses, `sqrt(sum r_i^2)`. The code divides by `big = max |r_i|` before squaring and multiplies the root back (no overflow or underflow of the squares); `big = 0` gives 0. Range: `r` not empty, each value finite.
