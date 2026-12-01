# Compute natural modes and combine modal peaks

`modes` computes natural frequencies and mode shapes of a small multi-degree-of-freedom (MDOF) system from the generalized eigenvalue problem `K phi = omega² M phi` (Cholesky reduction and cyclic Jacobi). `participation` gives the modal participation factor and effective modal mass. `srss` (square root of the sum of squares) and `cqc` (complete quadratic combination, Der Kiureghian) combine peak modal responses.

## Compute frequencies, mode shapes and participation of a two-storey model

Matrices are row-major: stiffness in N/m, mass in kg.

```rust
use ricemath_dynamics::{Error, modes, modes_work_len, participation};
let k = [200.0_f64, -100.0, -100.0, 100.0]; // N/m
let m = [1.0, 0.0, 0.0, 1.0]; // kg
let mut omega2 = [0.0; 2]; // (rad/s)², rising
let mut phi = [0.0; 4]; // phi[j * n + i]: component i of mode j
let mut work = [0.0; modes_work_len(2)];
modes(&k, &m, 2, &mut omega2, &mut phi, &mut work)?;
let mut total = 0.0;
for (w2, shape) in omega2.iter().zip(phi.chunks_exact(2)) {
    let [gamma, mass] = participation(&m, 2, shape, &[1.0, 1.0])?;
    println!("omega = {} rad/s, gamma = {gamma}, mass = {mass} kg", w2.sqrt());
    total += mass;
}
assert!((omega2[0] - 50.0 * (3.0 - 5.0_f64.sqrt())).abs() < 1e-9);
assert!((total - 2.0).abs() < 1e-12);
Ok::<(), Error<f64>>(())
```

## Combine modal peaks with SRSS and CQC

```rust
use ricemath_dynamics::{Error, cqc, cqc_correlation, srss};
let peaks = [3.0_f64, 4.0]; // one response quantity in one unit
let omega = [10.0, 10.5]; // rad/s, close frequencies
let by_srss = srss(&peaks)?;
let by_cqc = cqc(&peaks, &omega, 0.05)?; // zeta
let rho = cqc_correlation(omega[1] / omega[0], 0.05)?;
println!("SRSS = {by_srss}, CQC = {by_cqc}, rho = {rho}");
assert!((by_srss - 5.0).abs() < 1e-12);
assert!(by_cqc > by_srss && rho > 0.0 && rho < 1.0);
Ok::<(), Error<f64>>(())
```

## Choose a combination

- `srss`: modes with well separated frequencies.
- `cqc`: close frequencies. Keep the signs of the peaks, because they change the cross terms.

## Inputs

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `n` | count | >= 1 | `InvalidInput` `"n"` |
| `k` | N/m | symmetric, finite, at least `n*n` values | `InvalidInput` `"k"` (short or not finite) |
| `m` | kg | symmetric, positive definite (`modes`), at least `n*n` values | `InvalidInput` `"m"`, `NotPositiveDefinite` |
| `omega2`, `phi`, `work` (`modes`) | slices | at least `n`, `n*n`, `modes_work_len(n)` | `InvalidInput` with that name |
| `phi`, `iota` (`participation`) | mode shape, none | `n` finite values; `phi^T M phi > 0` | `InvalidInput` `"phi"`, `"iota"` |
| `r` | one response unit | not empty, finite | `InvalidInput` `"r"` |
| `omega` (`cqc`) | rad/s | same length as `r`, finite, > 0 | `InvalidInput` `"omega"` |
| `beta` (`cqc_correlation`) | none | finite, > 0 | `InvalidInput` `"beta"` |
| `zeta` | none | finite, > 0 | `InvalidInput` `"zeta"` |

## Handle errors

Match `InvalidInput { name, reason }` for bad arguments. `NotPositiveDefinite { column }` means that the Cholesky factorization of the mass matrix failed at that column (counted from zero). `NotConverged { sweeps }` means that cyclic Jacobi did not converge within 30 sweeps. `Error` is non-exhaustive, so include a fallback arm.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest error against mpmath at 60 digits, in units of `eps * scale`; it is not a relative error. These are fixture measurements, not a guarantee for every input.

| Function | Rows per type | `worst` `f64` | `worst` `f32` |
|---|---|---|---|
| `modes` | 66 | 2.44 | 2.46 |
| `participation` | 24 | 0.272 | 0.408 |
| `srss` | 8 | 0 | 0.211 |
| `cqc_correlation` | 20 | 2.26 | 1.35 |
| `cqc` | 7 | 0.246 | 0.0831 |

## Pitfalls

- `modes` gives `omega²`. Take the square root before you pass frequencies to `cqc`.
- Give masses in `m`, not weights.
- `participation` takes one mode at a time.
- Combine each response quantity itself; do not derive forces from combined displacements.

## Related

- [Elastic earthquake response spectrum](elastic-earthquake-response-spectrum.md), [Damping estimates and Rayleigh coefficients](damping-estimates-and-rayleigh-coefficients.md), [Guide index](index.md)
- Source: [modes](../../src/modes.rs), [modal combination](../../src/modal.rs); specs: [modes](../../spec/modes.yaml), [modal](../../spec/modal.yaml)
