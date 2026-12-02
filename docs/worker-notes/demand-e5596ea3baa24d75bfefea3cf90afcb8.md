Implement the C slice exports in capi/src/lib.rs within the packet scope.
Read the repository plan and existing boundary helpers before changing code.
Add failing boundary tests first, then implement shared checked-length and export helpers.
Run the focused C crate tests and tools/gate.sh; record findings here.
- 2026-12-02T10:23:53Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-e5596ea3baa24d75bfefea3cf90afcb8.md.
Confirmed the named core APIs and error-detail boundary; newer core APIs remain outside this row. Adding precision-paired tests before exports.
- 2026-12-02T10:25:24Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-e5596ea3baa24d75bfefea3cf90afcb8.md.
Tests first failed for missing exports, as intended. Implemented nine paired exports plus checked modes_work_len; all 21 focused C crate tests pass in 0.00 seconds. Running the full gate next.
The first gate reached clippy and found documentation formatting and closure-style lints. Correcting these without adding exceptions, then rerunning the gate.
Workspace clippy now passes without exceptions. Added edge coverage for ordered length validation and the documented partial-spectrum output on frequency overflow.
Both precisions pass with default features disabled; full gate passed static checks and is building workspace tests. Final review confirms null-before-length-before-read ordering and unchanged part-1 export lines.
Workspace default-feature tests passed. Consolidated edge checks into the existing test table to keep the complete change within the line budget; waiting for no_std and rustdoc gate checks.
The gate passed both workspace test modes, then rustdoc rejected bracketed buffer layouts as unresolved links. Marked those layouts as code and restarted the final gate.
Completed: tools/gate.sh exited 0 with GATE GREEN; default/no_std tests, clippy, rustdoc and the microcontroller build passed. Added nine f64/f32 export pairs and modes_work_len, with 25 generic export lines total and no lint exceptions.
