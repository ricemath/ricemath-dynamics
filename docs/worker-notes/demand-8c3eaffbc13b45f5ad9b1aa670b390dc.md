Plan: add src/simd/aarch64.rs (NEON, same formulas as AVX2), widen the cfgs in batch.rs and batch/kernel.rs, add gate steps for aarch64 clippy and qemu tests.
Wrote aarch64.rs and simd/mod.rs. Next: edit kernel.rs cfgs, tests/batch.rs name check, gate.sh.
- 2026-12-15T02:10:01Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-8c3eaffbc13b45f5ad9b1aa670b390dc.md, src/batch.rs, src/batch/kernel.rs, src/simd/aarch64.rs, src/simd/mod.rs, tests/batch.rs, tools/gate.sh, tools/lint/baseline.txt.
