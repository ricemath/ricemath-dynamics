# X48: general numerical Duhamel quadrature and non-classical damping

Task: DYN-X48-GENERAL-NUMERICAL-DUHAMEL-QU-RS. Scope: Rust crate only. This file is the record that later
language tasks read.

## Search of src/ (evidence)

- `grep -rniE "duhamel|damping|convolution|superposition|eigen" src/`: no general Duhamel quadrature
  function exists. The Duhamel integral appears only in the closed-form pulse functions (`src/pulse.rs`)
  and in the doc of `piecewise_exact` (exact integral of a load linear between samples).
- Non-classical (complex-mode) damping: no function exists. `src/damping.rs` holds classical helpers only
  (Rayleigh coefficients and ratios, the damping ratio from decay and half-power, the Rayleigh damping
  matrix and the modal damping matrix `C = (M Phi) diag(2 zeta omega) (M Phi)^T`).
- `src/modal.rs` holds `modal_time_history`, the modal time-history superposition for classical damping.
  It is already present and is not part of this task.

## Status of each function named in the task

| Function | Status | Reason |
|---|---|---|
| General numerical Duhamel quadrature | Left out | Owner answer recorded in the task hints (2026-12-16): keep it left out until the overlap decision with `piecewise_exact` exists. `dynamics/PLAN.md` and `PLAN.md:44-49` record it as later work. `docs/sverif/expansion.md` row 8 names the same decision: overlap with `piecewise_exact`. |
| Non-classical damping (complex modes) | Left out | Owner answer recorded in the task hints: keep it left out until a complex-eigensolver plan exists. `docs/sverif/expansion.md` row 11 gives the same reason: it needs a complex eigensolver and a complex type. |
| Modal time-history superposition (classical) | Already present | `modal_time_history` in `src/modal.rs`. |
| Closed-form Duhamel responses | Already present | `step_response`, `rectangular_pulse_response`, `ramp_step_response`, `half_sine_pulse_response`, `triangular_pulse_response` in `src/pulse.rs`. |

## New public functions

None. No function is built by this task.

## Why nothing is built

Both candidates are recorded as left out by the owner. Building either one would change the public API and
the planned 0.1 scope, which this task does not allow. No source text was read for this decision, and no
reference values were computed, so no test is added. When the overlap decision and a complex-eigensolver plan
exist, a new task can build the quadrature and the complex-mode damping, with the test rules of `AGENTS.md`.

Go (`go/`): this file lists nothing built, so this part adds no function.

C ABI (`capi/`) and wasm/JavaScript/TypeScript (`wasm/`): nothing is built for this part, so no export is added.

Ada (`ada/`) and Perl (`perl/`) bindings: nothing is built for this part, so no Ada port or Perl binding is added.

Python part (python/): nothing is built for this part, so no ctypes or pyo3 binding is added.

MATLAB/Octave (`matlab/`), Office.js (`excel/`) and XLL (`excel-xll/`): nothing is built for this part, so no binding is added.
