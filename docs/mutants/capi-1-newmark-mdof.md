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
