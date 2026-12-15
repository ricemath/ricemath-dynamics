Plan: add src/simd/aarch64.rs (NEON, same formulas as AVX2), widen the cfgs in batch.rs and batch/kernel.rs, add gate steps for aarch64 clippy and qemu tests.
Wrote aarch64.rs and simd/mod.rs. Next: edit kernel.rs cfgs, tests/batch.rs name check, gate.sh.
