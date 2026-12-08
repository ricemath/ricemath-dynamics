Mutants not caught before this row: 10; killed by this row: 4; listed as equivalent: 6.

## Killed by `tests/mutants_7_modal_harmonic.rs`

| Location | Mutation | Test |
| --- | --- | --- |
| src/modal.rs:232 `cqc_correlation` col 20 | `-` to `+` | `cqc_correlation_equal_frequencies_with_vanishing_damping_gives_no_other_value` (the mutant returns 0 at `beta = 1`) |
| src/modal.rs:232 `cqc_correlation` col 20 | `-` to `/` | both tests |
| src/modal.rs:234 `cqc_correlation` col 18 | `*` to `+` | `cqc_correlation_overflow_branch_stays_inside_exact_bounds` (the mutant returns a negative coefficient) |
| src/modal.rs:234 `cqc_correlation` col 23 | `*` to `+` | `cqc_correlation_equal_frequencies_with_vanishing_damping_gives_no_other_value` |

## Equivalent

| Location | Mutation | Reason |
| --- | --- | --- |
| src/free.rs:64 `transition` col 11 | `>` to `>=` | For finite `t`, `b2 == 0` makes `b2.abs() * t * t` equal 0, so the series branch has returned before this comparison. |
| src/harmonic.rs:92 `harmonic_response` col 11 | `<` to `<=` | `rd == MIN_POSITIVE` needs `d.hypot(q)` to be its exact reciprocal, a power of two, so `rd * x` and `x / d.hypot(q)` are the same bits. |
| src/harmonic.rs:143 `resonance_peak` col 10 | `>` to `>=` | `x == 0` needs `zeta * zeta` to round to 0.5, and no f64 or f32 value has such a square. |
| src/modal.rs:234 `cqc_correlation` col 23 | `*` to `/` | The second factor is exactly 1 for `beta > 2^53`, `w` is 0 at `beta = 1`, and every other input that reaches this line has a first term too small to change `4 z2`. |
| src/newmark.rs:236 `newmark_bilinear` col 34 | `>` to `>=` | The line runs only when `trial.abs() > yield_force` with `yield_force > 0`, so `trial` is never 0. |
| src/system.rs:219 `Sdof::damped_omega` col 22 | `<` to `<=` | At `zeta == 1` the formula gives `omega * sqrt(0 * 2)`, which is +0, the same bits as the other branch. |

## Faults of the real code (not changed by this row)

- src/modal.rs:234 `cqc_correlation`: the first term of `den` is `(1 - beta)^2 (1 + beta) / beta`; the exact
  quotient is `(1 - beta)^2 / beta`. At `beta = 1e100`, `zeta = 1e30` the result is about `8e-190`, and the
  exact value is about `8e-90`.
- src/modal.rs `cqc_correlation` at `beta = 1`, `zeta = 1e-200`: the call returns an error, and the exact
  coefficient is 1.
- src/modal.rs `correlation`: at `beta = 1e90`, `zeta = 1e30` the denominator overflows and the finite
  result 0 is returned; the exact value is about `8e-75`.

The counts differ from `docs/mutants/6-modal-harmonic.md`: the tests of this row assert only bounds and
statuses that the exact mathematics also satisfies, so they stay valid when the faults are corrected.
