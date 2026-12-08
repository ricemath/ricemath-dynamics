Mutants not caught before this row: 37; killed by this row: 27; listed as equivalent: 6 (4 more are not killed because the real code is wrong where they show, see below).

Killed by `tests/mutants_5_modal_harmonic.rs`: all 12 mutants of src/harmonic.rs `harmonic_response` lines
83, 85, 92 (`<` to `==`, `||` to `&&`), 94 and 96, and 15 mutants of src/modal.rs `cqc_correlation` lines
231, 233, 234 (col 18 `*` to `/`, col 32, col 40, col 59), 235 and 236. Checked with cargo-mutants 27.1.0
on the listed lines: 53 mutants, 38 caught, 5 unviable, 10 missed (the 10 rows below).

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| src/free.rs:64 `transition` (`if b2 > T::ZERO`) | `>` to `>=` | `b2 == 0` gives `\|b2\| t t = 0 < 1/16`, so the series branch has already returned; the comparison only sees `b2 == 0` when `t t` overflows, and both forms then give NaN. |
| src/harmonic.rs:143 `resonance_peak` (`if x > T::ZERO`) | `>` to `>=` | `x == 0` needs `zeta * zeta == 0.5` exactly, and no f64 or f32 value has that square. |
| src/system.rs:219 `damped_omega` (`if self.zeta < T::ONE`) | `<` to `<=` | At `zeta == 1` the formula gives `omega * sqrt(0 * 2) = +0`, the same bits as the else branch. |
| src/harmonic.rs:92 `harmonic_response` (`rd < T::MIN_POSITIVE`) | `<` to `<=` | `1 / h` rounds to exactly `MIN_POSITIVE` only when `h = d.hypot(q)` is exactly `2^1022`, and then `rd * x` and `x / h` are the same exact power-of-two scaling of `x = 1.hypot(q)`. |
| src/modal.rs:232 `cqc_correlation` (`w = 1 - beta`) | `-` to `+` | The change moves `den` by `4 (1 + beta)` (exact algebra), which is below half an ulp of `den >= 4 zeta^2` in every input that reaches this overflow branch (it needs `8 zeta^2 (1 + beta) beta^1.5` above the largest float). |
| src/newmark.rs:236 `newmark_bilinear` (`trial.abs() > yield_force`) | `>` to `>=` | At `k * un == yield_force` the plastic branch gives the same `un` and `fs = k un` and `plastic = 0` in exact algebra, and for the boundary input of `tests/mutants_4_free_harmonic.rs` both branches give the same bits (row 4 said otherwise; this run shows the mutant is not caught). |

## Not killed: the real code is wrong where these mutants show

The overflow branch of `cqc_correlation` (src/modal.rs:231-234) divides the formula by `(1 + beta)^2 beta`,
but it writes the first term of `den` as `(1 - beta)^2 (1 + beta) / beta`; the exact quotient is
`(1 - beta)^2 / beta`. The term is below an ulp of `4 zeta^2` except for `beta` above about `1e64`, and there
the result is wrong: `cqc_correlation(1e70, 5e69)` gives `1e-35`, exact mathematics gives `2e-35`. A test
of the four mutants below would have to assert the wrong value, so this row writes none; the code is not
changed in this row (tests only).

| Location | Mutation | Reason |
| --- | --- | --- |
| src/modal.rs:232 (`w = 1 - beta`) | `-` to `/` | Changes only the `(1 - beta)^2` term, which is visible only for `beta > ~1e64`, where that term is wrong. |
| src/modal.rs:234 col 18 (`w * w`) | `*` to `+` | Same term; at `beta = 1` both give 0, elsewhere visible only for `beta > ~1e64`. |
| src/modal.rs:234 col 23 (`(w * w) * (one_b / beta)`) | `*` to `+` | Same term; visible only for `beta > ~1e64`. |
| src/modal.rs:234 col 23 (`(w * w) * (one_b / beta)`) | `*` to `/` | Same term; for `beta > 2^53` `one_b / beta` is exactly 1 so the mutant only removes the wrong factor. |
