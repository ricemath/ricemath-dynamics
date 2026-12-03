// Package dynamicscgo calls the Rust dynamics library through its C interface.
// It requires cgo, a C compiler, and target/release/libricemath_dynamics_capi.a;
// build that library with cargo build --release -p ricemath-dynamics-capi first.
// Pure Go dynamics is the default and needs no C toolchain. Wrappers share its
// Sdof and error types, using float64 by default and float32 with the F32 suffix. SdofPeriod and SdofDampedOmega expose C's system
// queries as functions because the shared Sdof type belongs to dynamics.
// The following functions are available only in pure Go: HalfSinePulseResponse,
// TriangularPulseResponse, NewmarkBilinear, NewmarkMdofWorkLen, NewmarkMdof,
// EnergyHistory, InputEnergySpectrum, ResponseSpectrumTotal, DuctilityDemand,
// YieldStrengthForDuctility, ConstantDuctilitySpectrum, RayleighDampingMatrix,
// ModalDampingMatrix, ModalDampingRatios, ModalTimeHistory, ModalForceFrf,
// and ModalGroundFrf. Slices must not overlap, as required by the C interface.
package dynamicscgo
