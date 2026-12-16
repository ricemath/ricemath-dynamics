# X48: general numerical Duhamel quadrature and non-classical damping

Scope check of the crate at this head, made for task DYN-X48-GENERAL-NUMERICAL-DUHAMEL-QU-RS.

## Functions named by the task

| Function | Status | Evidence | Reason |
|---|---|---|---|
| General numerical Duhamel quadrature (arbitrary load, quadrature of the Duhamel integral) | Left out | `PLAN.md:44-46` and `docs/release-checklist-0.1.md:120-121` say it is outside 0.1. `src/piecewise.rs` (`piecewise_exact`, `piecewise_peak`) already gives the exact Duhamel integral for a load linear between samples. `docs/sverif/expansion.md:23` (row 8) records the overlap with `piecewise_exact` as an open owner decision. | Not built. The owner decision on the overlap is open. Its tests also need reference values from `tools/oracle` (mpmath), and `tools/` is outside the file set of a function row. |
| Non-classical damping (complex modes, complex eigensolver) | Left out | `PLAN.md:49` and `PLAN.md:130-132` put it in later work. `docs/sverif/expansion.md:26` (row 11) needs a complex type and a new route X source row in `PROVENANCE.md`. | Not built. It needs a complex eigensolver, which the crate does not have, and a new source row in `PROVENANCE.md`, which is outside the scope of this task. |

Search of `src/` for `duhamel`, `non-classical`, `nonclassical`, `complex modal` found no
general quadrature function and no complex-mode function. The closed-form Duhamel responses
(`step_response`, `rectangular_pulse_response`, `ramp_step_response`) and `piecewise_exact` /
`piecewise_peak` already exist.

## Public functions added

None. No new public functions were written in this task.

## What is needed to continue

1. Owner decision: does general numerical Duhamel quadrature go in the crate next to
   `piecewise_exact`, given the overlap in `docs/sverif/expansion.md` row 8? If yes, it needs its
   own module file, spec, tests and oracle rows through `tools/oracle`.
2. Owner decision: is non-classical damping a later task that adds `PROVENANCE.md` rows for a complex
   eigensolver source, and a complex type?
