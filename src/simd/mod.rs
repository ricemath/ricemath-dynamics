//! SIMD kernels of the batch functions. Compiled only with the feature `simd`.

#[cfg(target_arch = "x86_64")]
pub(crate) mod x86_64;
