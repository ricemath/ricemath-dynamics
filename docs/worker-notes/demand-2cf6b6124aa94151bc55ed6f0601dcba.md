I will inspect the merged spectrum mutation tests and repository constraints.
I will verify the remaining mutants with cargo-mutants or temporary hand mutations.
I will keep production code unchanged and document equivalent mutants with code-based reasons.
I will run focused tests and the declared project gate before handing back the work.
The merged tests contain an unverified 25/25 claim and duplicate the bisection formula; cargo-mutants is installed, so I am checking the claim and replacing that duplicate with observable convergence checks.
The initial five focused tests passed; mutation baseline failed because /tmp filled, and subsequent sandbox commands cannot start. I am attempting scratch relocation within target/.
Scratch relocation succeeded. Replaced the copied inverse algorithm with an exact single-step crossing test for f32/f64, added required fixture replay, and all six focused tests pass in 0.08 seconds; full spectrum mutation run is building.
Focused clippy passes with warnings denied; production source has no diff. Started the complete project gate while the relocated full mutation run proceeds.
- 2026-12-04T04:25:58Z launcher: no commit for 60 s; 260 s elapsed. Files changed so far: capi/include/ricemath_dynamics.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/commit-msg.txt, docs/wasm.md, docs/worker-notes/demand-2cf6b6124aa94151bc55ed6f0601dcba.md, tests/mutants_2_spectrum.rs, tools/gen_capi.py, wasm/js/dynamics.d.ts, wasm/js/dynamics.js, wasm/js/package.json.
The unrestricted mutation run rebuilds all integration tests per mutant (about 30 seconds build plus tests); I am switching to all 177 mutations with the focused test target, while the full gate supplies regression coverage.
Stopped the unrestricted mutation run cleanly and started the same 177 mutations with only tests/mutants_2_spectrum.rs; no production source was modified. The full gate is compiling and testing the workspace.
- 2026-12-04T04:28:36Z launcher: no commit for 60 s; 418 s elapsed. Files changed so far: capi/include/ricemath_dynamics.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/commit-msg.txt, docs/wasm.md, docs/worker-notes/demand-2cf6b6124aa94151bc55ed6f0601dcba.md, tests/mutants_2_spectrum.rs, tools/gen_capi.py, wasm/js/dynamics.d.ts, wasm/js/dynamics.js, wasm/js/package.json.
The mutation rerun and workspace gate are still compiling without a reported test failure. Temporary builds are inside target/ because /tmp remains nearly full.
Workspace tests and doctests passed. Trailing mutation arguments constrained execution but not compilation; corrected the run to use -C --test=mutants_2_spectrum for both phases.
The corrected focused mutation baseline passed (29 seconds build, 1 second test). Full workspace tests passed earlier; no_std compilation and all 177 focused mutations are in progress.
