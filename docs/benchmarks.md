# Batch benchmarks

Measured on 2026-12-14 with an Intel Xeon E5-2699 v4 processor.
The processor family is Intel Xeon E5 v4, x86-64, with AVX2.
The CPU reports family 6 and model 79.
The selected kernel was `avx2`. No ARM64 timing was measured.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
The build used the release profile and the default target CPU.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture
```

This command uses the standard Rust test harness as a benchmark driver.
It needs no benchmark dependency. It requires AVX2 on x86-64 or NEON on ARM64.
The driver checks the selected kernel before it measures.

Each cell is nanoseconds per element, for one full pass over the input.
Lower is faster. Each cell is the median of five windows of at least 20 ms.
Each case has one warm-up pass. Allocation and input creation are outside the timed region.
Inputs repeat 17 finite values. All inputs are valid.
Both batch modes include validation, dispatch, and output writes.
The scalar loop calls the scalar function for each element and writes each result.
`black_box` keeps the input and output work in the measurement.
The scalar batch uses `FORCE_SCALAR_KERNEL`; the SIMD batch clears that switch.
The driver checks both batch outputs against the scalar results, bit for bit.
Times vary with processor load, clock rate, and compiler version.

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |
|---|---|---:|---:|---:|---:|
| `rayleigh_ratio_batch` | f32 | 64 | 11.255 | 15.486 | 16.718 |
| `cqc_correlation_batch` | f32 | 64 | 14.879 | 20.041 | 14.004 |
| `rayleigh_ratio_batch` | f32 | 1000 | 10.214 | 14.004 | 13.325 |
| `cqc_correlation_batch` | f32 | 1000 | 11.964 | 17.350 | 10.424 |
| `rayleigh_ratio_batch` | f32 | 100000 | 8.937 | 13.782 | 13.350 |
| `cqc_correlation_batch` | f32 | 100000 | 15.754 | 16.511 | 10.860 |
| `rayleigh_ratio_batch` | f64 | 64 | 10.404 | 15.914 | 15.004 |
| `cqc_correlation_batch` | f64 | 64 | 16.966 | 20.771 | 14.721 |
| `rayleigh_ratio_batch` | f64 | 1000 | 9.947 | 15.053 | 13.563 |
| `cqc_correlation_batch` | f64 | 1000 | 16.432 | 19.618 | 18.590 |
| `rayleigh_ratio_batch` | f64 | 100000 | 14.036 | 15.232 | 15.122 |
| `cqc_correlation_batch` | f64 | 100000 | 22.813 | 21.935 | 13.786 |

The gain is modest and varies by case. SIMD is not always faster than the scalar loop.
For Rayleigh damping, the SIMD batch is slower than the scalar loop in every case here.
For CQC, the SIMD batch is faster than the scalar loop except for f64 at 1,000 elements.
The SIMD batch is faster than the scalar batch except for f32 Rayleigh at 64 elements.
These results do not show a gain equal to the SIMD lane count.
The batch API still checks each lane and moves data through fixed-size kernel buffers.

The gate runs the two fast document tests in `benches/batch.rs`.
`document_has_all_measurements_and_repeat_command` checks every table row and its three times.
`readme_explains_feature_and_bit_identity` checks the feature setting and the result guarantee.
Timing runs are opt-in. The gate has no speed threshold.
