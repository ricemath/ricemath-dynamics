# Methods of `piecewise`

What each public function of `src/piecewise.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## energy_history

Energy balance per unit mass at each sample from rest for the ground record: `E_K = v^2/2`, `E_S = omega^2 u^2/2`, with the damping and input energies, from the piecewise exact response to `-ag`. Details in the rustdoc; the source is a book that nobody read here; it stays in the gap list.

## input_energy_spectrum

For each period, the peak input energy `max_i E_I` of `energy_history` and the equivalent velocity `sqrt(2 max E_I)`. Source as for `energy_history` (not read); it stays in the gap list.

## piecewise_exact

Exact samples `[u, v, a]` for a load that is linear between samples: on each interval the particular solution `up0 = p_i/w2 - 2 s dp/(dt w2^2)` plus the free vibration of the rest, using `transition(sys, dt)` once (`E C`, `E S`). The source is Nigam and Jennings (1969) per the spec, not read here; it stays in the gap list.

## piecewise_peak

The same steps as `piecewise_exact` from rest without an output slice; returns `max |u_i|` over all samples. Source as for `piecewise_exact` (not read); it stays in the gap list.
