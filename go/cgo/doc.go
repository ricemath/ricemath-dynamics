// Package dynamicscgo wraps Rust's C library; pure Go dynamics is the default.
// It needs cgo, a C compiler and target/release/libricemath_dynamics_capi.a.
// Wrappers share dynamics.Sdof and error types, with float64 and F32 variants.
// Pure Go only: HalfSinePulseResponse, TriangularPulseResponse, NewmarkBilinear,
// NewmarkMdofWorkLen, NewmarkMdof, EnergyHistory, InputEnergySpectrum,
// ResponseSpectrumTotal, DuctilityDemand, YieldStrengthForDuctility,
// ConstantDuctilitySpectrum, RayleighDampingMatrix, ModalDampingMatrix,
// ModalDampingRatios, ModalTimeHistory, ModalForceFrf and ModalGroundFrf.
// Buffers must not overlap, as required by the C interface.
package dynamicscgo
