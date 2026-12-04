Previously uncaught: 2; killed by this row: 2; equivalent: 0.

The new tests in `capi/tests/mutants_1_newmark_mdof.rs` call the exported C
function directly and compare its exact scalar count with the core API, without
copying the sizing formula or allocating the requested storage.

| Location | Mutation | Observable difference |
|---|---|---|
| `capi/src/lib.rs:668`, `rm_dynamics_newmark_mdof_work_len` (reported line 669) | Replace return value with `0` | For nonzero ordinary orders the core count exceeds one, so `nonzero_orders_match_the_core_work_length` rejects zero. |
| `capi/src/lib.rs:668`, `rm_dynamics_newmark_mdof_work_len` (reported line 669) | Replace return value with `1` | For nonzero ordinary orders the core count exceeds one, so `nonzero_orders_match_the_core_work_length` rejects one, and `zero_order_matches_the_core_work_length` also rejects it at zero. |

There are no equivalent mutants among the two listed survivors. The additional
`saturation_boundary_matches_the_core_work_length` test finds the first saturated
core result by binary search and checks adjacent orders and `usize::MAX`; its
search interval strictly shrinks and requires at most `usize::BITS` iterations.
The export returns a scalar count and has no pointers, return error code, error
detail, or floating-point output to inspect.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:116`, `copy_text` | `end -= 1` to `end /= 1` | The original loop decreases `end` until a UTF-8 boundary (zero is always a boundary), but the mutation leaves a non-boundary offset unchanged and has no iteration limit, so it can loop forever. |

The existing `detail_text_boundaries` coverage supplies a multibyte character
straddling a text-buffer boundary. The timeout mutation must remain isolated by
the mutation runner's test timeout. Production code is unchanged.

Validation used cargo-mutants 27.1.0 and the full requested command:
`CARGO_NET_OFFLINE=true cargo mutants -p ricemath-dynamics-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-1`.
The initial snapshot reported **83 tested: 2 missed, 55 caught, 25 unviable,
1 timeout**. With the new tests, the full rerun reported **83 tested: 0 missed,
57 caught, 25 unviable, 1 timeout**. Thus both listed constant-return mutations
are caught; the sole timeout is the listed `copy_text` mutation. Both sweeps
exit with status 3 because of that timeout. Mutation artifacts stay in ignored
`target/` and are not part of this change.

All three new tests pass together in 0.01 seconds in the workspace test run.
The project gate exited zero with final line `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh` so the Go lint
cache stays writable. No production source, fixture, dependency, or gate
configuration was changed.
