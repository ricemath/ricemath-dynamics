# Methods of `pulse`

What each public function of `src/pulse.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## half_sine_pulse_response

Response `[u, v]` at time `t >= 0` from rest to a half-sine pulse of duration `td`, with `u` in units of the static deflection, built from `free_response` (superposition of the free vibration after each change of the load). The source is a book that nobody read here; no derivation is written in this section, so the function stays in the gap list.

## ramp_step_response

Response `[u, v]` at time `t >= 0` from rest to a ramp over `tr` and then a constant load, with `u` in units of the static deflection, built from `free_response` (superposition of the free vibration after each change of the load). The source is a book that nobody read here; no derivation is written in this section, so the function stays in the gap list.

## rectangular_pulse_response

Response `[u, v]` at time `t >= 0` from rest to a rectangular pulse of duration `td`, with `u` in units of the static deflection, built from `free_response` (superposition of the free vibration after each change of the load). The source is a book that nobody read here; no derivation is written in this section, so the function stays in the gap list.

## step_response

Response `[u, v]` at time `t >= 0` from rest to a unit step load, with `u` in units of the static deflection, built from `free_response` (superposition of the free vibration after each change of the load). The source is a book that nobody read here; no derivation is written in this section, so the function stays in the gap list.

## triangular_pulse_response

Response `[u, v]` at time `t >= 0` from rest to a triangular pulse of duration `td`, with `u` in units of the static deflection, built from `free_response` (superposition of the free vibration after each change of the load). The source is a book that nobody read here; no derivation is written in this section, so the function stays in the gap list.
