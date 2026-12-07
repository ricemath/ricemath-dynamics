Mutants not caught before this row: 4; killed by this row: 1; listed as equivalent: 3.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/free.rs `transition` (`if b2 > T::ZERO`) | `>` to `>=` | `b2 == 0` gives `\|b2\| t t = 0 < 1/16`, so the series branch has already returned; the comparison only sees `b2 == 0` when `t t` overflows, and both forms then give NaN. |
| src/harmonic.rs `resonance_peak` (`if x > T::ZERO`) | `>` to `>=` | `x == 0` needs `zeta * zeta == 0.5` exactly, and no f64 or f32 value has that square (the two nearest f64 values square to 0.5 plus 1.1e-16 and to 0.5 minus 1.1e-16 or less). |
| src/system.rs `damped_omega` (`if self.zeta < T::ONE`) | `<` to `<=` | At `zeta == 1` the formula gives `omega * sqrt(0 * 2) = +0`, the same bits as the else branch. |

Killed: src/newmark.rs `newmark_bilinear` (`trial.abs() > yield_force`, `>` to `>=`) by
`bilinear_trial_force_exactly_at_yield_stays_elastic` in `tests/mutants_4_free_harmonic.rs`; the plastic
branch gives `fs = 1.4999999999999998` for that input and the elastic branch gives `1.5`.
The test values were found by a hand simulation of the step formulas in f64. The tests in this row
were not run on the machine that wrote them (no `cargo` there).
