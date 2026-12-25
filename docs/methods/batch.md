# Methods of `batch`

What each public function of `src/batch.rs` calculates and how the code does it. Source and read state: `docs/bibliography/functions.toml`.

## batch_kernel

Definition: returns the name of the kernel the batch functions use: `"neon"` on ARM64, `"avx2"` on a processor with AVX2 when the feature `simd` is on, else `"scalar"`. It calculates nothing else and has no error.
