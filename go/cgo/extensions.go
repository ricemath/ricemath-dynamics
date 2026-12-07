//go:build cgo

package dynamicscgo

/*
#include "ricemath_dynamics.h"
*/
import "C"

import dynamics "github.com/ricemath/ricemath-dynamics-rust/go"

// NewmarkMdofWorkLen returns the C workspace length, saturated to a Go int.
func NewmarkMdofWorkLen(n int) int {
	if n < 0 {
		return dynamics.NewmarkMdofWorkLen(n)
	}
	size := C.rm_dynamics_newmark_mdof_work_len(C.size_t(n))
	maxInt := int(^uint(0) >> 1)
	if uint64(size) > uint64(maxInt) {
		return maxInt
	}
	return int(size)
}

// HalfSinePulseResponse calls the Rust half_sine_pulse_response function through C.
func HalfSinePulseResponse(sys *dynamics.Sdof[float64], td, t float64) ([2]float64, error) {
	out := [2]float64{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_half_sine_pulse_response(system(sys), C.double(td), C.double(t), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "sys td t out")
}

// TriangularPulseResponse calls the Rust triangular_pulse_response function through C.
func TriangularPulseResponse(sys *dynamics.Sdof[float64], td, t float64) ([2]float64, error) {
	out := [2]float64{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_triangular_pulse_response(system(sys), C.double(td), C.double(t), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "sys td t out")
}

// RayleighDampingMatrix calls the Rust rayleigh_damping_matrix function through C.
func RayleighDampingMatrix(a0, a1 float64, m, k []float64, n int, c []float64) error {
	if !matrixFits(n) || len(m) < n*n || len(k) < n*n || len(c) < n*n {
		return dynamics.RayleighDampingMatrix(a0, a1, m, k, n, c)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_rayleigh_damping_matrix(C.double(a0), C.double(a1), pointer[float64, C.double](m), pointer[float64, C.double](k), C.size_t(n), pointer[float64, C.double](c), &detail)
	return failure[float64](code, &detail, "a0 a1 m k n c")
}

// ModalDampingMatrix calls the Rust modal_damping_matrix function through C.
func ModalDampingMatrix(m, phi, omega2, zeta []float64, n int, work, c []float64) error {
	if !matrixFits(n) || len(m) < n*n || len(phi) < n*n || len(omega2) < n || len(zeta) < n || len(work) < n*n || len(c) < n*n {
		return dynamics.ModalDampingMatrix(m, phi, omega2, zeta, n, work, c)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_damping_matrix(pointer[float64, C.double](m), pointer[float64, C.double](phi), pointer[float64, C.double](omega2), pointer[float64, C.double](zeta), C.size_t(n), pointer[float64, C.double](work), pointer[float64, C.double](c), &detail)
	return failure[float64](code, &detail, "m phi omega2 zeta n work c")
}

// ModalDampingRatios calls the Rust modal_damping_ratios function through C.
func ModalDampingRatios(c, phi, omega2 []float64, n int, zeta []float64) error {
	if !matrixFits(n) || len(c) < n*n || len(phi) < n*n || len(omega2) < n || len(zeta) < n {
		return dynamics.ModalDampingRatios(c, phi, omega2, n, zeta)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_damping_ratios(pointer[float64, C.double](c), pointer[float64, C.double](phi), pointer[float64, C.double](omega2), C.size_t(n), pointer[float64, C.double](zeta), &detail)
	return failure[float64](code, &detail, "c phi omega2 n zeta")
}

// NewmarkBilinear calls the Rust newmark_bilinear function through C.
func NewmarkBilinear(sys *dynamics.Sdof[float64], yieldForce, hardening, dt float64, p []float64, out [][4]float64) error {
	if len(out) < len(p) {
		return dynamics.NewmarkBilinear(sys, yieldForce, hardening, dt, p, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_newmark_bilinear(system(sys), C.double(yieldForce), C.double(hardening), C.double(dt), pointer[float64, C.double](p), C.size_t(len(p)), pointer[[4]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "sys yield_force hardening dt p samples out")
}

// NewmarkMdof calls the Rust newmark_mdof function through C.
func NewmarkMdof(matrices dynamics.MdofMatrices[float64], n int, dt float64, p []float64, init [2][]float64, work, out []float64) error {
	if !matrixFits(n) || len(matrices.M) != n*n || len(matrices.C) != n*n || len(matrices.K) != n*n || len(init[0]) != n || len(init[1]) != n || len(work) < NewmarkMdofWorkLen(n) || len(p) > len(out)/3 {
		return dynamics.NewmarkMdof(matrices, n, dt, p, init, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_newmark_mdof(pointer[float64, C.double](matrices.M), pointer[float64, C.double](matrices.C), pointer[float64, C.double](matrices.K), C.size_t(n), C.double(dt), pointer[float64, C.double](p), C.size_t(len(p)), pointer[float64, C.double](init[0]), pointer[float64, C.double](init[1]), pointer[float64, C.double](work), pointer[float64, C.double](out), &detail)
	return failure[float64](code, &detail, "m c k n dt p p_len u0 v0 work out")
}

// EnergyHistory calls the Rust energy_history function through C.
func EnergyHistory(sys *dynamics.Sdof[float64], dt float64, ag []float64, out [][4]float64) error {
	if len(out) < len(ag) {
		return dynamics.EnergyHistory(sys, dt, ag, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_energy_history(system(sys), C.double(dt), pointer[float64, C.double](ag), C.size_t(len(ag)), pointer[[4]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "sys dt ag samples out")
}

// InputEnergySpectrum calls the Rust input_energy_spectrum function through C.
func InputEnergySpectrum(ag []float64, dt, zeta float64, periods []float64, out [][2]float64) error {
	if len(out) < len(periods) {
		return dynamics.InputEnergySpectrum(ag, dt, zeta, periods, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_input_energy_spectrum(pointer[float64, C.double](ag), C.size_t(len(ag)), C.double(dt), C.double(zeta), pointer[float64, C.double](periods), C.size_t(len(periods)), pointer[[2]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "ag samples dt zeta periods periods_len out")
}

// ModalTimeHistory calls the Rust modal_time_history function through C.
func ModalTimeHistory(basis dynamics.ModalBasis[float64], zeta float64, ag []float64, dt float64, dof int, work [][3]float64, out []float64) error {
	if !matrixFits(basis.N) || len(basis.Omega2) < basis.N || len(basis.Phi) < basis.N*basis.N || len(basis.Gamma) < basis.N || len(work) < len(ag) || len(out) < len(ag) || dof < 0 {
		return dynamics.ModalTimeHistory(basis, zeta, ag, dt, dof, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_time_history(pointer[float64, C.double](basis.Omega2), pointer[float64, C.double](basis.Phi), C.size_t(basis.N), pointer[float64, C.double](basis.Gamma), C.double(zeta), pointer[float64, C.double](ag), C.size_t(len(ag)), C.double(dt), C.size_t(dof), pointer[[3]float64, C.double](work), pointer[float64, C.double](out), &detail)
	return failure[float64](code, &detail, "omega2 phi n gamma zeta ag samples dt dof work out")
}

// ModalForceFrf calls the Rust modal_force_frf function through C.
func ModalForceFrf(omega2, phi []float64, n int, zeta float64, force []float64, w float64, out [][2]float64) error {
	if !matrixFits(n) || len(omega2) < n || len(phi) < n*n || len(force) < n || len(out) < n {
		return dynamics.ModalForceFrf(omega2, phi, n, zeta, force, w, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_force_frf(pointer[float64, C.double](omega2), pointer[float64, C.double](phi), C.size_t(n), C.double(zeta), pointer[float64, C.double](force), C.double(w), pointer[[2]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "omega2 phi n zeta force w out")
}

// ModalGroundFrf calls the Rust modal_ground_frf function through C.
func ModalGroundFrf(basis dynamics.ModalBasis[float64], zeta, w float64, out [][2]float64) error {
	if !matrixFits(basis.N) || len(basis.Omega2) < basis.N || len(basis.Phi) < basis.N*basis.N || len(basis.Gamma) < basis.N || len(out) < basis.N {
		return dynamics.ModalGroundFrf(basis, zeta, w, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_ground_frf(pointer[float64, C.double](basis.Omega2), pointer[float64, C.double](basis.Phi), C.size_t(basis.N), pointer[float64, C.double](basis.Gamma), C.double(zeta), C.double(w), pointer[[2]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "omega2 phi n gamma zeta w out")
}

// ResponseSpectrumTotal calls the Rust response_spectrum_total function through C.
func ResponseSpectrumTotal(ag []float64, dt, zeta float64, periods []float64, work [][3]float64, out [][2]float64) error {
	if len(work) < len(ag) || len(out) < len(periods) {
		return dynamics.ResponseSpectrumTotal(ag, dt, zeta, periods, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_response_spectrum_total(pointer[float64, C.double](ag), C.size_t(len(ag)), C.double(dt), C.double(zeta), pointer[float64, C.double](periods), C.size_t(len(periods)), pointer[[3]float64, C.double](work), pointer[[2]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "ag samples dt zeta periods periods_len work out")
}

// DuctilityDemand calls the Rust ductility_demand function through C.
func DuctilityDemand(sys *dynamics.Sdof[float64], yieldForce, hardening, dt float64, ag []float64, work [][4]float64) (float64, error) {
	if len(work) < len(ag) {
		return dynamics.DuctilityDemand(sys, yieldForce, hardening, dt, ag, work)
	}
	out := [1]float64{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_ductility_demand(system(sys), C.double(yieldForce), C.double(hardening), C.double(dt), pointer[float64, C.double](ag), C.size_t(len(ag)), pointer[[4]float64, C.double](work), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "sys yield_force hardening dt ag samples work out")
}

// YieldStrengthForDuctility calls the Rust yield_strength_for_ductility function through C.
func YieldStrengthForDuctility(sys *dynamics.Sdof[float64], mu, hardening, dt float64, ag []float64, work [][4]float64) (float64, error) {
	if len(work) < len(ag) {
		return dynamics.YieldStrengthForDuctility(sys, mu, hardening, dt, ag, work)
	}
	out := [1]float64{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_yield_strength_for_ductility(system(sys), C.double(mu), C.double(hardening), C.double(dt), pointer[float64, C.double](ag), C.size_t(len(ag)), pointer[[4]float64, C.double](work), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "sys mu hardening dt ag samples work out")
}

// ConstantDuctilitySpectrum calls the Rust constant_ductility_spectrum function through C.
func ConstantDuctilitySpectrum(ag []float64, dt, zeta, mu, hardening float64, periods []float64, work [][4]float64, out [][3]float64) error {
	if len(work) < len(ag) || len(out) < len(periods) {
		return dynamics.ConstantDuctilitySpectrum(ag, dt, zeta, mu, hardening, periods, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_constant_ductility_spectrum(pointer[float64, C.double](ag), C.size_t(len(ag)), C.double(dt), C.double(zeta), C.double(mu), C.double(hardening), pointer[float64, C.double](periods), C.size_t(len(periods)), pointer[[4]float64, C.double](work), pointer[[3]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "ag samples dt zeta mu hardening periods periods_len work out")
}

// HalfSinePulseResponseF32 calls the Rust half_sine_pulse_response function through C.
func HalfSinePulseResponseF32(sys *dynamics.Sdof[float32], td, t float32) ([2]float32, error) {
	out := [2]float32{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_half_sine_pulse_response_f32(systemF32(sys), C.float(td), C.float(t), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "sys td t out")
}

// TriangularPulseResponseF32 calls the Rust triangular_pulse_response function through C.
func TriangularPulseResponseF32(sys *dynamics.Sdof[float32], td, t float32) ([2]float32, error) {
	out := [2]float32{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_triangular_pulse_response_f32(systemF32(sys), C.float(td), C.float(t), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "sys td t out")
}

// RayleighDampingMatrixF32 calls the Rust rayleigh_damping_matrix function through C.
func RayleighDampingMatrixF32(a0, a1 float32, m, k []float32, n int, c []float32) error {
	if !matrixFits(n) || len(m) < n*n || len(k) < n*n || len(c) < n*n {
		return dynamics.RayleighDampingMatrix(a0, a1, m, k, n, c)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_rayleigh_damping_matrix_f32(C.float(a0), C.float(a1), pointer[float32, C.float](m), pointer[float32, C.float](k), C.size_t(n), pointer[float32, C.float](c), &detail)
	return failure[float32](code, &detail, "a0 a1 m k n c")
}

// ModalDampingMatrixF32 calls the Rust modal_damping_matrix function through C.
func ModalDampingMatrixF32(m, phi, omega2, zeta []float32, n int, work, c []float32) error {
	if !matrixFits(n) || len(m) < n*n || len(phi) < n*n || len(omega2) < n || len(zeta) < n || len(work) < n*n || len(c) < n*n {
		return dynamics.ModalDampingMatrix(m, phi, omega2, zeta, n, work, c)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_damping_matrix_f32(pointer[float32, C.float](m), pointer[float32, C.float](phi), pointer[float32, C.float](omega2), pointer[float32, C.float](zeta), C.size_t(n), pointer[float32, C.float](work), pointer[float32, C.float](c), &detail)
	return failure[float32](code, &detail, "m phi omega2 zeta n work c")
}

// ModalDampingRatiosF32 calls the Rust modal_damping_ratios function through C.
func ModalDampingRatiosF32(c, phi, omega2 []float32, n int, zeta []float32) error {
	if !matrixFits(n) || len(c) < n*n || len(phi) < n*n || len(omega2) < n || len(zeta) < n {
		return dynamics.ModalDampingRatios(c, phi, omega2, n, zeta)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_damping_ratios_f32(pointer[float32, C.float](c), pointer[float32, C.float](phi), pointer[float32, C.float](omega2), C.size_t(n), pointer[float32, C.float](zeta), &detail)
	return failure[float32](code, &detail, "c phi omega2 n zeta")
}

// NewmarkBilinearF32 calls the Rust newmark_bilinear function through C.
func NewmarkBilinearF32(sys *dynamics.Sdof[float32], yieldForce, hardening, dt float32, p []float32, out [][4]float32) error {
	if len(out) < len(p) {
		return dynamics.NewmarkBilinear(sys, yieldForce, hardening, dt, p, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_newmark_bilinear_f32(systemF32(sys), C.float(yieldForce), C.float(hardening), C.float(dt), pointer[float32, C.float](p), C.size_t(len(p)), pointer[[4]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "sys yield_force hardening dt p samples out")
}

// NewmarkMdofF32 calls the Rust newmark_mdof function through C.
func NewmarkMdofF32(matrices dynamics.MdofMatrices[float32], n int, dt float32, p []float32, init [2][]float32, work, out []float32) error {
	if !matrixFits(n) || len(matrices.M) != n*n || len(matrices.C) != n*n || len(matrices.K) != n*n || len(init[0]) != n || len(init[1]) != n || len(work) < NewmarkMdofWorkLen(n) || len(p) > len(out)/3 {
		return dynamics.NewmarkMdof(matrices, n, dt, p, init, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_newmark_mdof_f32(pointer[float32, C.float](matrices.M), pointer[float32, C.float](matrices.C), pointer[float32, C.float](matrices.K), C.size_t(n), C.float(dt), pointer[float32, C.float](p), C.size_t(len(p)), pointer[float32, C.float](init[0]), pointer[float32, C.float](init[1]), pointer[float32, C.float](work), pointer[float32, C.float](out), &detail)
	return failure[float32](code, &detail, "m c k n dt p p_len u0 v0 work out")
}

// EnergyHistoryF32 calls the Rust energy_history function through C.
func EnergyHistoryF32(sys *dynamics.Sdof[float32], dt float32, ag []float32, out [][4]float32) error {
	if len(out) < len(ag) {
		return dynamics.EnergyHistory(sys, dt, ag, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_energy_history_f32(systemF32(sys), C.float(dt), pointer[float32, C.float](ag), C.size_t(len(ag)), pointer[[4]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "sys dt ag samples out")
}

// InputEnergySpectrumF32 calls the Rust input_energy_spectrum function through C.
func InputEnergySpectrumF32(ag []float32, dt, zeta float32, periods []float32, out [][2]float32) error {
	if len(out) < len(periods) {
		return dynamics.InputEnergySpectrum(ag, dt, zeta, periods, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_input_energy_spectrum_f32(pointer[float32, C.float](ag), C.size_t(len(ag)), C.float(dt), C.float(zeta), pointer[float32, C.float](periods), C.size_t(len(periods)), pointer[[2]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "ag samples dt zeta periods periods_len out")
}

// ModalTimeHistoryF32 calls the Rust modal_time_history function through C.
func ModalTimeHistoryF32(basis dynamics.ModalBasis[float32], zeta float32, ag []float32, dt float32, dof int, work [][3]float32, out []float32) error {
	if !matrixFits(basis.N) || len(basis.Omega2) < basis.N || len(basis.Phi) < basis.N*basis.N || len(basis.Gamma) < basis.N || len(work) < len(ag) || len(out) < len(ag) || dof < 0 {
		return dynamics.ModalTimeHistory(basis, zeta, ag, dt, dof, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_time_history_f32(pointer[float32, C.float](basis.Omega2), pointer[float32, C.float](basis.Phi), C.size_t(basis.N), pointer[float32, C.float](basis.Gamma), C.float(zeta), pointer[float32, C.float](ag), C.size_t(len(ag)), C.float(dt), C.size_t(dof), pointer[[3]float32, C.float](work), pointer[float32, C.float](out), &detail)
	return failure[float32](code, &detail, "omega2 phi n gamma zeta ag samples dt dof work out")
}

// ModalForceFrfF32 calls the Rust modal_force_frf function through C.
func ModalForceFrfF32(omega2, phi []float32, n int, zeta float32, force []float32, w float32, out [][2]float32) error {
	if !matrixFits(n) || len(omega2) < n || len(phi) < n*n || len(force) < n || len(out) < n {
		return dynamics.ModalForceFrf(omega2, phi, n, zeta, force, w, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_force_frf_f32(pointer[float32, C.float](omega2), pointer[float32, C.float](phi), C.size_t(n), C.float(zeta), pointer[float32, C.float](force), C.float(w), pointer[[2]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "omega2 phi n zeta force w out")
}

// ModalGroundFrfF32 calls the Rust modal_ground_frf function through C.
func ModalGroundFrfF32(basis dynamics.ModalBasis[float32], zeta, w float32, out [][2]float32) error {
	if !matrixFits(basis.N) || len(basis.Omega2) < basis.N || len(basis.Phi) < basis.N*basis.N || len(basis.Gamma) < basis.N || len(out) < basis.N {
		return dynamics.ModalGroundFrf(basis, zeta, w, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modal_ground_frf_f32(pointer[float32, C.float](basis.Omega2), pointer[float32, C.float](basis.Phi), C.size_t(basis.N), pointer[float32, C.float](basis.Gamma), C.float(zeta), C.float(w), pointer[[2]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "omega2 phi n gamma zeta w out")
}

// ResponseSpectrumTotalF32 calls the Rust response_spectrum_total function through C.
func ResponseSpectrumTotalF32(ag []float32, dt, zeta float32, periods []float32, work [][3]float32, out [][2]float32) error {
	if len(work) < len(ag) || len(out) < len(periods) {
		return dynamics.ResponseSpectrumTotal(ag, dt, zeta, periods, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_response_spectrum_total_f32(pointer[float32, C.float](ag), C.size_t(len(ag)), C.float(dt), C.float(zeta), pointer[float32, C.float](periods), C.size_t(len(periods)), pointer[[3]float32, C.float](work), pointer[[2]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "ag samples dt zeta periods periods_len work out")
}

// DuctilityDemandF32 calls the Rust ductility_demand function through C.
func DuctilityDemandF32(sys *dynamics.Sdof[float32], yieldForce, hardening, dt float32, ag []float32, work [][4]float32) (float32, error) {
	if len(work) < len(ag) {
		return dynamics.DuctilityDemand(sys, yieldForce, hardening, dt, ag, work)
	}
	out := [1]float32{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_ductility_demand_f32(systemF32(sys), C.float(yieldForce), C.float(hardening), C.float(dt), pointer[float32, C.float](ag), C.size_t(len(ag)), pointer[[4]float32, C.float](work), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "sys yield_force hardening dt ag samples work out")
}

// YieldStrengthForDuctilityF32 calls the Rust yield_strength_for_ductility function through C.
func YieldStrengthForDuctilityF32(sys *dynamics.Sdof[float32], mu, hardening, dt float32, ag []float32, work [][4]float32) (float32, error) {
	if len(work) < len(ag) {
		return dynamics.YieldStrengthForDuctility(sys, mu, hardening, dt, ag, work)
	}
	out := [1]float32{}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_yield_strength_for_ductility_f32(systemF32(sys), C.float(mu), C.float(hardening), C.float(dt), pointer[float32, C.float](ag), C.size_t(len(ag)), pointer[[4]float32, C.float](work), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "sys mu hardening dt ag samples work out")
}

// ConstantDuctilitySpectrumF32 calls the Rust constant_ductility_spectrum function through C.
func ConstantDuctilitySpectrumF32(ag []float32, dt, zeta, mu, hardening float32, periods []float32, work [][4]float32, out [][3]float32) error {
	if len(work) < len(ag) || len(out) < len(periods) {
		return dynamics.ConstantDuctilitySpectrum(ag, dt, zeta, mu, hardening, periods, work, out)
	}
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_constant_ductility_spectrum_f32(pointer[float32, C.float](ag), C.size_t(len(ag)), C.float(dt), C.float(zeta), C.float(mu), C.float(hardening), pointer[float32, C.float](periods), C.size_t(len(periods)), pointer[[4]float32, C.float](work), pointer[[3]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "ag samples dt zeta mu hardening periods periods_len work out")
}
