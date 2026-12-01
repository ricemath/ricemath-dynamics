# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences, plan).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, and the system `Sdof` with the
  constructors `new`, `from_period` and `from_mass_stiffness`.
- `free_response`: the free vibration of a damped SDOF system for every damping ratio (stable forms
  near critical damping and for large damping), with unit tests and the replay of every fixture row
  (f64 and f32).
- Stub modules and specs for the harmonic response, the pulse responses, the Newmark-beta, central
  difference and piecewise exact methods, the response spectrum, the damping helpers, the generalized
  eigen modes and the modal combination; fixtures for all of them from an mpmath oracle, an
  independent mpmath route and scipy values; fixture, spec and lint checks in the gate.
