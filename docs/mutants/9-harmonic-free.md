Mutants not caught before this row: 6; killed by this row: 1; listed as equivalent: 5.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/free.rs `transition` (`if b2 > T::ZERO`) | `>` to `>=` | `b2 == 0` gives `\|b2\| t t = 0 < 1/16`, so the series branch has already returned; only an overflowing `t t` reaches the test, and both forms then give NaN. |
| src/harmonic.rs `harmonic_response` (`rd < T::MIN_POSITIVE`) | `<` to `<=` | `rd == MIN_POSITIVE` means `hypot(d, q) = 2^1022`, whose inverse is exact, so `rd * hypot(1, q)` and `hypot(1, q) / hypot(d, q)` have the same bits. |
| src/harmonic.rs `resonance_peak` (`if x > T::ZERO`) | `>` to `>=` | `x == 0` needs `2 zeta zeta == 1` exactly; no f32 or f64 value near `1/sqrt(2)` gives it (scanned 40 values on each side in f32 and f64). |
| src/modal.rs `cqc_correlation` (`(w * w) * (one_b / beta)`) | `*` to `/` | The fallback runs only when `beta` is above about 1e15 (f32) or 1e123 (f64), where `one_b / beta` is exactly 1 and `w * w * 1` equals `w * w / 1`. |
| src/system.rs `damped_omega` (`if self.zeta < T::ONE`) | `<` to `<=` | At `zeta == 1` the formula gives `omega * sqrt(0 * 2) = +0`, the same bits as the else branch. |

Killed: src/newmark.rs `newmark_bilinear` (`trial.abs() > yield_force`, `>` to `>=`) by
`bilinear_trial_force_exactly_at_yield_is_elastic` in `tests/mutants_9_harmonic_free.rs`; the plastic
branch gives bits 4609434218613702655 for the displacement and the elastic branch gives 1.5.

Possible code fault (not fixed here): in the `cqc_correlation` fallback, dividing `d * d` by
`(1 + beta)^2 * beta` gives `w * w / beta`, but the code uses `(w * w) * (one_b / beta)`. For beta near 1e124
the result is then about 1e124 times too small. The `cqc_correlation` fallback needs a check by the owner.
