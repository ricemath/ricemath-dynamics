Repair the reported damping generator static-analysis findings within the existing task scope.
Read the project plan, provenance and repository rules before making changes.
Preserve generated values and numerical methods; verify the focused Rust tests and project gate.
Changed only generator imports and precision setup; focused damping tests pass and all 26 regenerated rows match existing data without writing fixtures. Static checks and full gate are running.
Complete: pyright reports zero errors/warnings, vulture reports no findings, Ruff passes, focused damping tests pass, generated rows are unchanged, and tools/gate.sh ends GATE GREEN (including no_std and microcontroller build).
