# Methods of `spectrum`

What each public function of `src/spectrum.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## constant_ductility_spectrum

Constant-ductility spectrum `[fy, fy/omega^2, f0/fy]` for each period, with `ag.len()` scratch rows.

Derivation: for each period `T` the system is `Sdof::from_period(T, zeta)`; `fy = yield_strength_for_ductility(mu)` (see there, with `ductility_demand` as the ductility); the row is `[fy, fy/omega^2, R]` where `fy/omega^2 = uy` is the yield displacement and `R = f0/fy` is the strength reduction factor of the elastic strength `f0 = omega^2 max|u_elastic|`; `R = 1` for `mu = 1`.

## ductility_demand

Peak displacement divided by the yield displacement `yield_force / omega^2`, for a bilinear spring (hardening in [0, 1]) from rest; `ag.len()` scratch rows.

Derivation: definitions. The yield displacement is `uy = fy/omega^2` (the yield force per unit mass `fy` on the elastic line of stiffness `omega^2`). The code runs `newmark_bilinear` (see there) under the load `ag` from rest, takes `umax = max |u_i|` over the samples, and returns the ductility `mu = umax/uy = umax omega^2/fy`. The load given to the spring is the record `ag` as it is; the sign of the record does not change `|u|` by the symmetry of the spring. Range: `yield_force` finite and > 0, `hardening` in [0, 1].

## response_spectrum

Definition: for each period `T_j` the system is `Sdof::from_period(T_j, zeta)`, `sd = piecewise_peak(sys, dt, ag)` (the peak of `|u|` from rest; the sign of the load does not change it), `PSV = omega sd`, `PSA = omega^2 sd`. The row is `[sd, PSV, PSA]`. The pseudo-velocity and pseudo-acceleration are defined by those products. Range: `ag` not empty and finite, `dt > 0`, `zeta >= 0`, `periods` finite and > 0. The peak itself comes from `piecewise_peak` (a gap).

## response_spectrum_total

Relative velocity and total acceleration spectrum `[SV, SA]`: for each period the exact sample history from rest under `-ag`; `SV = max |v|`, `SA = max |a + ag|`.

Derivation: the samples `[u, v, a]` come from `piecewise_exact` under the load `-ag` (derivation there). The total acceleration is the relative acceleration plus the ground acceleration, and by the equation of motion `a + ag = -(2 s v + w2 u)` (`s = zeta omega`, `w2 = omega^2`), the force of the damper and the spring. The code computes `a + ag` at each sample from the sample values, and returns `SV = max_i |v_i|` and `SA = max_i |a_i + ag_i|` for each period.

## yield_strength_for_ductility

Yield force per unit mass for a target ductility `mu >= 1`: `f0 = omega^2 elastic_peak` for `mu = 1`; otherwise scan `f0 (1 - j/200)`, `j = 1..199`, and bisect the first crossing for 60 halvings.

Derivation: let `D(fy)` be `ductility_demand` for the yield force `fy` (see there). For `fy >= f0` the spring stays elastic, with `f0 = omega^2 max |u_elastic|` (the code gets it as `D` at `fy = 1` with `hardening = 1`, an elastic spring, which is `omega^2 max|u|`), and `D(f0) = 1`. For `mu = 1` the answer is `f0`. For `mu > 1` the code needs `fy` with `D(fy) = mu`. It sets `high = f0` and takes `low = f0 (1 - j/200)` for `j = 1, 2, ...`; at the first `j` with `D(low) >= mu` the pair `(low, high)` brackets the solution (`D(high) < mu`, because earlier values were below `mu`; `D` is continuous in `fy`). The bisection halves the bracket up to 60 times (width `2^-60` of the first bracket) or until it is as narrow as `4 EPSILON f0`; `D(mid) >= mu` moves `low`, else `high`. The result is the middle of the last bracket. `D(fy)` is not always monotone, so a solution is not unique; scanning down from `f0` finds the largest `fy` that gives the ductility `mu`, and so the code returns the largest solution (up to the grid of 1/200). If no `j` brackets it, the error is `NotConverged`.

