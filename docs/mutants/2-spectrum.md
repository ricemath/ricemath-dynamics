Current supplied result: 177 mutations, 166 caught, 11 unviable, zero missed and zero timed out.

The structured record is `docs/sources/sverif-spectrum/mutants.out/outcomes.json`
(cargo-mutants 27.1.0). Its baseline is Success and all 177 mutation paths name
`src/spectrum.rs`. This supersedes the historical aggregate of 25 survivors;
there is no remaining survivor to classify as equivalent. The original 25 identities
were not retained, so no per-identity mapping to the new run is claimed.

No mutation run or logfile read was performed for this documentation repair.
The seven tests of `tests/mutants_2_spectrum.rs` pass on the current source.
The structured result is historical execution evidence, not a new run after rustdoc edits.

| Given | When | Then / proving test in `tests/mutants_2_spectrum.rs` |
| --- | --- | --- |
| A nonzero sampled record and several periods | Total spectra are computed | Peaks and scratch history agree with the independent exact-history API: `total_spectrum_matches_exact_history`. |
| Exact, oversized and undersized buffers | Total spectra are requested | Valid sizes succeed and short sizes name the correct argument: `total_spectrum_buffer_limits`. |
| An undamped unit-frequency oscillator, step 2 and loads `[0,2]` | Strength for ductility 3 is requested | Force balance gives the exact crossing 1/2; the return and retained trial show termination at the width limit: `strength_stops_at_width_limit` (f32 and f64). |
| Hardening at both limits and outside them | A spectrum is requested, including with invalid periods/buffers | Both limits succeed and invalid hardening is reported first: `hardening_limits_in_spectrum`. |
| Invalid hardening and successively invalid later arguments | Demand and strength are requested | Errors follow argument order without modifying scratch: `check_ductility_rules_and_order`. |

The strength test uses single-step force balance, not a second implementation of
the search algorithm. `elastic_fixture_routes` also replays the existing f32/f64
oracle routes through the required common helper.

| Location | Mutation | Reason it is equal |
| --- | --- | --- |
