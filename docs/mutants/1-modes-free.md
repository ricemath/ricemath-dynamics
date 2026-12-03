Previously uncaught: 21; killed by this row: 17; equivalent: 4.

The locations below use the current source; the reported older locations for
`participation` and `newmark_bilinear` were matched by their expressions.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `src/free.rs:64`, `transition` | `b2 > 0` to `b2 >= 0` | When `b2` is zero, the preceding series condition evaluates to zero less than 1/16 for finite time, so neither changed branch is reached. |
| `src/harmonic.rs:123`, `resonance_peak` | `x > 0` to `x >= 0` | For f32 and f64 no representable damping ratio has its rounded square equal to 1/2, so `x = 1 - 2*(zeta*zeta)` cannot equal zero. |
| `src/newmark.rs:222`, `newmark_bilinear` (reported line 209) | `trial > 0` to `trial >= 0` | The enclosing branch requires `abs(trial) > yield_force` with a strictly positive yield force, which excludes zero trial. |
| `src/system.rs:190`, `Sdof::damped_omega` | `zeta < 1` to `zeta <= 1` | At equality the added arithmetic branch computes positive omega times sqrt of positive zero, returning the same positive zero as the original branch. |

The regression coverage is:

| Original mutation locations | Test |
|---|---|
| `free.rs:51`, `<` to `<=` | `overdamped_fast_eigenmotion_at_the_series_boundary` checks the exact fast characteristic solution at the branch boundary. |
| Both `free.rs:117` conjunctions | `overflow_is_an_error_even_when_displacement_and_velocity_are_finite` checks the error when only part of the computed state is finite. |
| `modal.rs:107` (now `110`), `*` to `/` | `participation_fixtures_and_nonunit_influence` checks exact effective mass with a nonunit influence and unnormalized shape. |
| `modes.rs:117` (two), `119`, `212` | `dense_mass_preserves_eigen_equations_and_mass_orthogonality` checks independent eigen and mass identities with a full mass matrix in both float types. |
| `modes.rs:145` | `scalar_stiffness_near_the_type_limit_stays_finite` checks that symmetrization does not visit and overflow a diagonal entry. |
| `modes.rs:167` (two), `176` | `jacobi_stops_at_relative_squared_norm_boundary` checks unchanged coordinates below tolerance and rotation above tolerance. |
| `modes.rs:220` | `repeated_eigenvalues_preserve_coordinate_order` checks every component for a repeated eigenvalue. |
| Both `modes.rs:232` multiplications | `sign_rule_skips_components_smaller_than_half_the_maximum` checks a small negative component before a large positive component. |
| `modes.rs:233` | `zero_shape_components_keep_their_sign_bits` checks positive zero through the private finishing helper without a spurious sign reversal. |
| `newmark.rs:208` (now `221`) | `equality_at_positive_and_negative_yield_keeps_the_elastic_state` checks the exact first state on both yield boundaries. |

All integration tests above are in `tests/mutants_1_modes_free.rs`; private
helper tests are in the `#[cfg(test)]` module of `src/modes.rs`.
The zero-column test exercises the finishing helper directly; a normalized
public mode is nonzero, so this particular sign-bit distinction is internal.

Validation with cargo-mutants 27.1.0 selected the 21 original mutations by
current location and replacement, and ran `--lib --test mutants_1_modes_free`:
**17 caught, 4 missed (the equivalent comparisons above), 0 timeouts**.
All ten new tests pass; the integration target finishes in 0.04 seconds and
the private tests finish below the timer resolution. The final all-target
Clippy check passes. The project gate exits zero with final line `GATE GREEN`;
`XDG_CACHE_HOME` was set under `target/cache` to keep Go tool caches writable.

The broader six-file command discovers 961 mutants in the current checkout.
Its initial run was interrupted after 36 results (26 caught, 9 unviable,
1 equivalent survivor), so this row does **not** establish a completed full
six-file mutation sweep. That verification remains outstanding; only the
original 21 mutations have been completely checked. Mutation output and caches
remain under ignored `target/` and are not part of the change.
