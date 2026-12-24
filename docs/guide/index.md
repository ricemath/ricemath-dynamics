# Guide to structural dynamics calculations in Rust

These pages show how to compute SDOF vibration, time histories, earthquake response spectra, damping and modal combinations with `ricemath-dynamics`. The groups are those of the [README](../../README.md).

## Compute free vibration of a damped SDOF system

- [Compute free vibration of a damped SDOF system](free-vibration-of-damped-sdof.md): displacement, velocity and acceleration of an unloaded oscillator for every damping ratio.

## Compute harmonic response and resonance

- [Compute harmonic response and resonance](harmonic-response-and-resonance.md): steady-state amplification, phase lag, transmissibility and the resonance peak.

## Compute step, pulse, and ramp response

- [Compute step, pulse and ramp response](step-pulse-and-ramp-response.md): closed-form responses from rest to a step, a rectangular pulse and a ramp.

## Compute time histories from sampled loads

- [Compute time histories from sampled loads](time-history-from-sampled-loads.md): Newmark-beta, central difference and piecewise exact integration.

## Compute an elastic earthquake response spectrum

- [Compute an elastic earthquake response spectrum](elastic-earthquake-response-spectrum.md): SD, PSV and PSA from a ground acceleration record.

## Estimate damping and fit Rayleigh coefficients

- [Estimate damping and fit Rayleigh coefficients](damping-estimates-and-rayleigh-coefficients.md): damping ratio from decay or half-power data, and Rayleigh `a0`, `a1`.

## Compute natural modes and combine modal peaks

- [Compute natural modes and combine modal peaks](natural-modes-and-modal-combination.md): natural frequencies, mode shapes, participation factors, SRSS and CQC.

## Use numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): give a measured value with its standard deviation and get the result with its own standard deviation. Plain calls do not change.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Free decay, initial displacement, underdamped or critically damped motion | `free_response` | [Free vibration](free-vibration-of-damped-sdof.md) |
| Dynamic amplification factor, magnification, phase lag, transmissibility, vibration isolation | `harmonic_response` | [Harmonic response](harmonic-response-and-resonance.md) |
| Resonance peak, peak frequency ratio | `resonance_peak` | [Harmonic response](harmonic-response-and-resonance.md) |
| Step load, rectangular pulse, ramp load, Duhamel integral | `step_response`, `rectangular_pulse_response`, `ramp_step_response` | [Step, pulse and ramp](step-pulse-and-ramp-response.md) |
| Newmark-beta, average or linear acceleration, direct time integration | `newmark` | [Time histories](time-history-from-sampled-loads.md) |
| Central difference, explicit integration | `central_difference` | [Time histories](time-history-from-sampled-loads.md) |
| Nigam-Jennings, piecewise linear load, peak displacement | `piecewise_exact`, `piecewise_peak` | [Time histories](time-history-from-sampled-loads.md) |
| Response spectrum, seismic spectrum, SD, PSV, PSA | `response_spectrum` | [Response spectrum](elastic-earthquake-response-spectrum.md) |
| Logarithmic decrement, damping from free decay | `zeta_from_decay` | [Damping](damping-estimates-and-rayleigh-coefficients.md) |
| Half-power bandwidth, damping from a resonance curve | `zeta_from_half_power` | [Damping](damping-estimates-and-rayleigh-coefficients.md) |
| Rayleigh damping, proportional damping, `a0` and `a1` coefficients | `rayleigh_coefficients`, `rayleigh_ratio` | [Damping](damping-estimates-and-rayleigh-coefficients.md) |
| Natural frequencies, mode shapes, eigenvalues, `K phi = omega² M phi` | `modes`, `modes_work_len` | [Modes](natural-modes-and-modal-combination.md) |
| Modal participation factor, effective modal mass | `participation` | [Modes](natural-modes-and-modal-combination.md) |
| SRSS, CQC, combine modal peaks, closely spaced modes | `srss`, `cqc`, `cqc_correlation` | [Modes](natural-modes-and-modal-combination.md) |
