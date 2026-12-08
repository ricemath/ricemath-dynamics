Mutants not caught before this row: 10; killed by this row: 0; listed as equivalent: 6 (4 more are not killed because the real code is wrong where they show, see below).

## Extra boundary test

Not one of the 10; it guards the yield comparison next to the listed newmark mutant.

| Location | Mutation | Test |
| --- | --- | --- |
| src/newmark.rs:235 `newmark_bilinear` (`trial.abs() > yield_force`) | `>` to `>=` | `tests/mutants_6_modal_harmonic.rs` `newmark_bilinear_force_exactly_at_yield_stays_elastic`: with the yield force set to exactly the elastic spring force of step 1, row 1 must have the same bits as a run that never yields; the yield branch solves the step again and changes the last bit of `u`, `v` or `a` for the three inputs of the test. |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| src/free.rs:64 `transition` (`if b2 > T::ZERO`) | `>` to `>=` | `b2 == 0` gives `\|b2\| t t = 0 < 1/16` for every finite `t`, so the series branch has already returned before this comparison. |
| src/harmonic.rs:92 `harmonic_response` (`rd < T::MIN_POSITIVE`) | `<` to `<=` | `rd == MIN_POSITIVE` needs `h = d.hypot(q)` to be exactly `2^1022` (`2^126` in f32), and then `rd * x` and `x / h` are the same exact power-of-two scaling of `x = 1.hypot(q)`. |
| src/harmonic.rs:143 `resonance_peak` (`if x > T::ZERO`) | `>` to `>=` | `x == 0` needs `zeta * zeta` to round to exactly `0.5`, and the squares of the floats next to `sqrt(0.5)` round to `0.5 +- 1 ulp` in both f64 and f32 (checked with exact rational squares). |
| src/newmark.rs:236 `newmark_bilinear` (`if trial > T::ZERO`) | `>` to `>=` | This line runs only when `trial.abs() > yield_force` and `yield_force > 0` (checked at entry), so `trial` is never 0 here. |
| src/system.rs:219 `Sdof::damped_omega` (`if self.zeta < T::ONE`) | `<` to `<=` | At `zeta == 1` the formula gives `omega * sqrt(0 * 2) = +0`, the same bits as the else branch. |
| src/modal.rs:232 `cqc_correlation` (`w = T::ONE - beta`) | `-` to `+` | The change moves the first term of `den` by `4 (1 + beta)` (exact algebra), which is below half an ulp of `den` for every input that reaches the overflow branch (that branch needs `8 zeta^2 (1 + beta) beta^1.5` above the largest float). |

## Not killed: the real code is wrong where these mutants show

The overflow branch of `cqc_correlation` (src/modal.rs:231-235) divides the formula by `(1 + beta)^2 beta`,
but it writes the first term of `den` as `(1 - beta)^2 (1 + beta) / beta`; the exact quotient is
`(1 - beta)^2 / beta`. The term is below an ulp of `4 zeta^2` except for `beta` above about `1e64`, and
there the result is wrong. A test of the four mutants below would have to assert the wrong value, so this row
writes none; the code is not changed in this row (tests only).

| Location | Mutation | Reason |
| --- | --- | --- |
| src/modal.rs:232 (`w = T::ONE - beta`) | `-` to `/` | Changes only the `(1 - beta)^2` term of `den`, which is visible only for `beta > ~1e64`, where that term is wrong. |
| src/modal.rs:234 col 18 (`w * w`) | `*` to `+` | Same term of `den`; visible only for `beta > ~1e64`. |
| src/modal.rs:234 col 23 (`(w * w) * (one_b / beta)`) | `*` to `+` | Same term of `den`; visible only for `beta > ~1e64`. |
| src/modal.rs:234 col 23 (`(w * w) * (one_b / beta)`) | `*` to `/` | Same term of `den`; for `beta > 2^53` `one_b / beta` is exactly 1, so the mutant changes only the wrong factor. |
