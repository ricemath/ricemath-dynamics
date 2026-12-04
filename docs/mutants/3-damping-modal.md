Previously uncaught: 8; killed by this row: 4; equivalent for valid inputs: 4.

All test names below are in `tests/mutants_3_damping_modal.rs`.
Reference assertions use exact unit-mass mathematics, powers of two, or existing fixtures.
No production code is changed.

| Location | Mutation | Test and observable difference |
|---|---|---|
| `src/damping.rs:262:50`, `modal_damping_matrix` | `+` to `-` | `modal_workspace_retains_mass_times_shapes`: the caller's scratch entry becomes -1 instead of +1, although the two negative factors cancel in C. |
| `src/damping.rs:275:20`, `modal_damping_matrix` | `+` to `*` | `diagonal_is_not_averaged_with_itself`: including diagonal entries in symmetrization overflows their unnecessary doubled sum in both float types. |
| `src/modal.rs:475:38`, `run_frf` | `*` to `/` | `underflow_in_resonance_guard_preserves_output`: division avoids a product underflow, so the mutant accepts an input that currently returns `InvalidInput` without writing output. |
| `src/modal.rs:475:50`, `run_frf` | `+` to `-` | `nearby_undamped_frequency_is_not_resonance`: squaring the small frequency difference underflows and wrongly rejects a distinct frequency in both public FRF APIs. |

Equivalent mutations (valid inputs means finite constructor-validated system parameters and
finite nonnegative time):

| Location | Mutation | Checkable reason |
|---|---|---|
| `src/free.rs:64:11`, `transition` | `>` to `>=` | The only additional case is `b2 == 0`, which already returns through the preceding series branch because `abs(b2) * t * t` is zero for finite time. |
| `src/harmonic.rs:123:10`, `resonance_peak` | `>` to `>=` | The only additional case is `x == 0`, but no positive f32 or f64 damping input has a rounded square of exactly 1/2, so the branch condition never differs. |
| `src/newmark.rs:222:34`, `newmark_bilinear` | `>` to `>=` | The enclosing `trial.abs() > yield_force` guard, with strictly positive yield force, excludes both signed zeros, the only values for which the inner sign comparisons differ. |
| `src/system.rs:190:22`, `Sdof::damped_omega` | `<` to `<=` | At zeta exactly 1, the added branch multiplies finite positive omega by sqrt(+0), yielding the same +0 bits as the original return. |

For the harmonic entry, monotonic rounding reduces the check to the adjacent floats
straddling sqrt(1/2): f64 bit patterns `0x3fe6a09e667f3bcc` and
`0x3fe6a09e667f3bcd` have rounded squares strictly below and above 1/2;
f32 patterns `0x3f3504f3` and `0x3f3504f4` do too.

Existing numerical limitations exposed by the modal tests:

- `run_frf` at line 475 rejects eigenvalue `f64::from_bits(1)` and forcing frequency
  `3 * 2^-539`, although the natural frequency is `2^-537`: the guard product
  underflows to zero. The characterization test deliberately records the current
  error and unchanged output; it is not an assertion of mathematical resonance.

Validation:

- cargo-mutants 27.1.0, filtered to exactly the eight reported locations and
  replacements: 8 tested, 4 caught, 4 missed, no timeouts or unviable mutants;
  every missed mutant is justified in the equivalent table above.
- The unfiltered requested command discovered 909 mutations; its initial sweep
  was interrupted because individual rebuilds took up to 80 seconds, and the
  final verification used the eight-mutation filter with two build tasks.
- All six regression tests pass (0.38 seconds for the complete test binary).
  `exact_yield_keeps_the_elastic_state` covers the outer yield boundary at line
  221; the reported equivalent mutation is the inner sign comparison at line 222.
- `tools/gate.sh` exited 0 and ended with `GATE GREEN`, including standard and
  no_std Rust tests, C checks, Go race tests and cross builds. The first attempt
  stopped at staticcheck's read-only default cache; the successful invocation was
  `XDG_CACHE_HOME="$PWD/target/gate-cache" GOLANGCI_LINT_CACHE="$PWD/target/gate-cache/golangci-lint" nice -n 10 tools/gate.sh`.
