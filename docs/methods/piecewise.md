# Methods of `piecewise`

What each public function of `src/piecewise.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## energy_history

Energy balance per unit mass at each sample from rest for the ground record: `E_K = v^2/2`, `E_S = omega^2 u^2/2`, with the damping and input energies, from the piecewise exact response to `-ag`. Each output row is `[E_K, E_D, E_S, E_I]`.

Derivation: the relative motion obeys `u'' + 2 s u' + w2 u = -ag` (`s = zeta omega`, `w2 = omega^2`). Multiply by `u' = v` and integrate from 0 to `t`: `v^2/2 + integral 2 s v^2 dt + w2 u^2/2 = integral (-ag) v dt`, since `u'' u' = (v^2/2)'` and `w2 u u' = (w2 u^2/2)'` and the start values are 0. So kinetic energy `E_K` + damping energy `E_D = integral 2 s v^2 dt` + strain energy `E_S` = input energy `E_I = integral (-ag) v dt`. The code computes `E_K` and `E_S` from the sample state. `E_D` and `E_I` are trapezoid sums over the samples, `E_D(i) = E_D(i-1) + dt (d_(i-1) + d_i)/2` with `d = 2 s v^2`, and the same for `E_I` with the integrand `-ag v`. Neither is a remainder; the balance `E_I - (E_K + E_D + E_S)` is the trapezoid error, of order `dt^2`, and is not forced to zero. Range as in the rustdoc.

## input_energy_spectrum

For each period, the peak input energy `max_i E_I` of `energy_history` and the equivalent velocity `sqrt(2 max E_I)`.

Derivation: for each period the system is `Sdof::from_period(T, zeta)` and `E_I(i)` is the input energy of `energy_history` (see there for the balance `E_K + E_D + E_S = E_I` obtained by multiplying the equation of motion by `u'`). The peak is `max_i E_I(i)` over the samples. The equivalent velocity is the speed `V` for which a unit mass has that kinetic energy: `V^2/2 = max E_I`, so `V = sqrt(2 max E_I)`. The code returns the pair `[max E_I, V]` for each period.

## piecewise_exact

Exact samples `[u, v, a]` for a load that is linear between samples: on each interval the particular solution `up0 = p_i/w2 - 2 s dp/(dt w2^2)` plus the free vibration of the rest, using `transition(sys, dt)` once (`E C`, `E S`).

Derivation: on one interval of length `dt` the load is linear, `p = p_i + g t` with `g = (p_(i+1) - p_i)/dt`. Write `w2 = omega^2` and `s = zeta omega`. Try `u_p = p_i/w2 - 2 s g/w2^2 + g t/w2`. Then `u_p' = g/w2` and `u_p'' = 0`, so `u_p'' + 2 s u_p' + w2 u_p = 2 s g/w2 + p_i - 2 s g/w2 + g t = p_i + g t`: it solves the equation. At `t = 0` it has `up0 = p_i/w2 - 2 s g/w2^2` and velocity `g/w2`. The difference `u - u_p` solves the homogeneous equation, so it is the free vibration (see `free_response`) from `(u_i - up0, v_i - g/w2)`. After one step the sum is `u_(i+1) = u_p(dt) + u_free(dt)` and `v_(i+1) = g/w2 + v_free(dt)`; the acceleration comes from the equation of motion. The two numbers `E C` and `E S` at `dt` are the same for all intervals, so `transition(sys, dt)` is done once. There is no time-step error at the samples, only the error of treating the load as linear between samples.

## piecewise_peak

The same steps as `piecewise_exact` from rest without an output slice; returns `max |u_i|` over all samples.

Derivation: on one interval of length `dt` the load is linear, `p = p_i + g t` with `g = (p_(i+1) - p_i)/dt`. Write `w2 = omega^2` and `s = zeta omega`. Try `u_p = p_i/w2 - 2 s g/w2^2 + g t/w2`. Then `u_p' = g/w2` and `u_p'' = 0`, so `u_p'' + 2 s u_p' + w2 u_p = 2 s g/w2 + p_i - 2 s g/w2 + g t = p_i + g t`: it solves the equation. At `t = 0` it has `up0 = p_i/w2 - 2 s g/w2^2` and velocity `g/w2`. The difference `u - u_p` solves the homogeneous equation, so it is the free vibration (see `free_response`) from `(u_i - up0, v_i - g/w2)`. After one step the sum is `u_(i+1) = u_p(dt) + u_free(dt)` and `v_(i+1) = g/w2 + v_free(dt)`; the acceleration comes from the equation of motion. The two numbers `E C` and `E S` at `dt` are the same for all intervals, so `transition(sys, dt)` is done once. There is no time-step error at the samples, only the error of treating the load as linear between samples. The peak is the largest `|u_i|` of the samples `i = 0..n-1` (the start value 0 is included); the code keeps the running maximum and stores no history. The value between samples is not searched.

