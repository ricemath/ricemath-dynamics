# ricemath-dynamics

Structural dynamics in Rust for `f32` and `f64`: the free vibration of a damped single-degree-of-freedom
(SDOF) system for every damping ratio, the harmonic steady state and resonance peak, the responses to a
step, a rectangular pulse and a ramp, three time-step methods for a sampled load (Newmark-beta, central
difference, piecewise exact), the elastic response spectrum of a ground acceleration record, Rayleigh
damping and damping estimates, natural frequencies and mass-normalized modes of small multi-degree-of-
freedom systems (`K phi = omega^2 M phi`), participation factors, and the SRSS and CQC combinations. The
caller gives the output and work memory as slices: no allocation, `no_std`, no unsafe code, results
bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (`Float`, `Error`, the system `Sdof`), the closed-form free
vibration `free_response`, the oracle fixtures of every planned item and the gate. The SkyBuild factory
writes the other items row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits with a second, independent mpmath route
(for example the matrix exponential of the state matrix, the Duhamel integral, a direct solve of the
Newmark equations), with bounds of a few units of rounding measured with a float mirror of the stated
method, and against scipy and numpy values as a coarse check.

```rust
use ricemath_dynamics::{Sdof, free_response};

// m = 2, k = 800, c = 4 in one consistent unit system: omega = 20 rad/s, zeta = 0.05.
let sys = Sdof::from_mass_stiffness(2.0_f64, 800.0, 4.0).unwrap();
let [u, v, a] = free_response(&sys, 0.01, 0.0, 0.25).unwrap();
// u, v and a are the displacement, velocity and acceleration at t = 0.25.
```

The crate is unit-neutral: the caller gives every value in one consistent unit system; angles are in
radians and `omega` in radians per unit time. The load of a time-step method is the force per unit mass
(or `-ag` for a ground acceleration `ag`).

This crate is a calculation library, not a design tool. It does no design code check and holds no seismic
hazard data; check every result that a design depends on.

## Functions

The release row fills this table (item, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
