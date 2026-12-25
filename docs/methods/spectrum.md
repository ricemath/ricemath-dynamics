# Methods of `spectrum`

What each public function of `src/spectrum.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## constant_ductility_spectrum

Constant-ductility spectrum `[fy, fy/omega^2, f0/fy]` for each period, with `ag.len()` scratch rows. Source a book that nobody read; it stays in the gap list.

## ductility_demand

Peak displacement divided by the yield displacement `yield_force / omega^2`, for a bilinear spring (hardening in [0, 1]) from rest; `ag.len()` scratch rows. Source a book that nobody read; it stays in the gap list.

## response_spectrum

Definition: for each period `T_j` the system is `Sdof::from_period(T_j, zeta)`, `sd = piecewise_peak(sys, dt, ag)` (the peak of `|u|` from rest; the sign of the load does not change it), `PSV = omega sd`, `PSA = omega^2 sd`. The row is `[sd, PSV, PSA]`. The pseudo-velocity and pseudo-acceleration are defined by those products. Range: `ag` not empty and finite, `dt > 0`, `zeta >= 0`, `periods` finite and > 0. The peak itself comes from `piecewise_peak` (a gap).

## response_spectrum_total

Relative velocity and total acceleration spectrum `[SV, SA]`: for each period the exact sample history from rest under `-ag`; `SV = max |v|`, `SA = max |a + ag|`. Source a book that nobody read; it stays in the gap list.

## yield_strength_for_ductility

Yield force per unit mass for a target ductility `mu >= 1`: `f0 = omega^2 elastic_peak` for `mu = 1`; otherwise scan `f0 (1 - j/200)`, `j = 1..199`, and bisect the first crossing for 60 halvings. Source a book that nobody read; it stays in the gap list.
