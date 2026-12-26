# Methods of `damping`

What each public function of `src/damping.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## modal_damping_matrix

Forms the modal damping matrix `C = (M Phi) diag(2 zeta_j sqrt(omega2_j)) (M Phi)^T` for mass-normalized modes `phi[j*n+i]` (row-major matrices); the work slice holds the `n*n` entries of `M Phi`.

Derivation: let `Phi` hold the mass-normalized modes in its columns, `Phi^T M Phi = I`, and `D = diag(2 zeta_j omega_j)` with `omega_j = sqrt(omega2_j)`. We want `Phi^T C Phi = D`, so that each mode has the damping ratio `zeta_j` (the modal damping `c_j = 2 zeta_j omega_j` for modal mass 1). From `Phi^T M Phi = I` the inverse is `Phi^-1 = Phi^T M`, and `Phi^-T = M Phi` (transpose, `M` symmetric). Multiply `Phi^T C Phi = D` by `Phi^-T` on the left and `Phi^-1` on the right: `C = Phi^-T D Phi^-1 = (M Phi) D (M Phi)^T`. The code forms `M Phi` in the work slice and sums the products `(M Phi)_ik D_k (M Phi)_jk`. The matrix is symmetric by construction.

## modal_damping_ratios

Definition: for mass-normalized modes the modal damping ratio is `zeta_j = phi_j^T C phi_j / (2 sqrt(omega2_j))` (modal mass 1, so `c_j / (2 m_j omega_j)` has this form). The code evaluates it for each mode with the row-major `c`; `n` positive squared frequencies are needed.

## rayleigh_coefficients

Calculates the Rayleigh coefficients `[a0, a1]` (units 1/s and s) for which `c = a0 m + a1 k` gives the damping ratios `zeta_i`, `zeta_j` at the circular frequencies `omega_i`, `omega_j`.

Derivation: for a mode with `k = m omega^2` the modal damping ratio is `zeta = c / (2 m omega) = (a0 m + a1 m omega^2) / (2 m omega) = a0 / (2 omega) + a1 omega / 2`. Multiplying by `2 omega` gives `a0 + a1 omega^2 = 2 omega zeta`. For the two modes: `a0 + a1 omega_i^2 = 2 omega_i zeta_i` and `a0 + a1 omega_j^2 = 2 omega_j zeta_j`. Subtracting: `a1 d = 2 (zeta_j omega_j - zeta_i omega_i)` with `d = (omega_j - omega_i)(omega_j + omega_i)`. Then `a0 = 2 omega_i zeta_i - a1 omega_i^2 = 2 omega_i omega_j (zeta_i omega_j - zeta_j omega_i) / d`. The code computes these two expressions.

Range: `omega_i`, `omega_j` finite, > 0 and different; `zeta_i`, `zeta_j` finite and >= 0 (`InvalidInput` with the argument name).

## rayleigh_damping_matrix

Definition: the Rayleigh matrix is `C = a0 M + a1 K`, formed entry by entry for row-major `n` by `n` matrices into the output slice. Inputs: `n*n` finite entries for each matrix and at least `n*n` output slots (`InvalidInput` otherwise).

## rayleigh_ratio

Calculates the damping ratio `a0 / (2 omega) + a1 omega / 2` that Rayleigh damping gives at the circular frequency `omega`.

Derivation: with `c = a0 m + a1 k` and `k = m omega^2` for the mode, `zeta = c / (2 m omega) = a0 / (2 omega) + a1 omega / 2`. The code evaluates that expression. Range: `a0`, `a1` finite; `omega` finite and > 0.

## zeta_from_decay

Calculates the damping ratio from two peaks `cycles` periods apart.

Derivation: the free vibration of an underdamped system is `u = A exp(-zeta omega t) cos(omega_d t - phi)`, `omega_d = omega sqrt(1 - zeta^2)`. The condition `u' = 0` is `tan(omega_d t - phi) = -zeta omega / omega_d`, which repeats every `Td = 2 pi / omega_d`, so successive peaks are `Td` apart and their ratio is `exp(zeta omega Td)`. After `N = cycles` periods `ln(u_first / u_last) = N zeta omega Td`. The logarithmic decrement `delta = ln(u_first / u_last) / N` is therefore `zeta omega 2 pi / (omega sqrt(1 - zeta^2)) = 2 pi zeta / sqrt(1 - zeta^2)`. Solving, `zeta = delta / sqrt(4 pi^2 + delta^2)`, which the code writes as `delta / hypot(2 pi, delta)`.

Range: `u_first` finite and > 0; `u_last` finite, > 0 and <= `u_first`; `cycles >= 1`.

## zeta_from_half_power

Calculates the damping ratio from the two frequencies `f1 < f2` at which the displacement amplitude is the peak amplitude divided by `sqrt(2)`.

Derivation: the displacement amplification is `Rd = 1 / sqrt((1 - r^2)^2 + 4 zeta^2 r^2)` (see `harmonic_response`); its peak is `1 / (2 zeta sqrt(1 - zeta^2))` (see `resonance_peak`). The half-power condition `Rd^2 = peak^2 / 2` is `(1 - x)^2 + 4 zeta^2 x = 8 zeta^2 (1 - zeta^2)` with `x = r^2`, that is `x^2 - 2 (1 - 2 zeta^2) x + 1 - 8 zeta^2 + 8 zeta^4 = 0`. Its roots are `x = 1 - 2 zeta^2 -+ 2 zeta sqrt(1 - zeta^2)`. With `zeta = sin(theta)` this is `x = cos(2 theta) -+ sin(2 theta)`. Then `(x2 - x1) / (x1 + x2) = sin(2 theta) / cos(2 theta)`, and `x = (f / fn)^2`, so `tan(2 theta) = (f2^2 - f1^2) / (f1^2 + f2^2)`. The code computes `zeta = sin(atan2(f2^2 - f1^2, f1^2 + f2^2) / 2)` with `(f2 - f1)(f2 + f1)` for the numerator.

Range: `0 < f1 < f2`, finite; any frequency unit.
