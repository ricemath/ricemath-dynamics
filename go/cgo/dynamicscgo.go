//go:build cgo

package dynamicscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm
#include "ricemath_dynamics.h"
*/
import "C"

import (
	"fmt"
	"strings"
	"unsafe"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func failure[T dynamics.Float](code C.int32_t, d *C.rm_dynamics_error_detail, names string) error {
	if code == 0 {
		return nil
	}
	switch C.rm_dynamics_error_kind(code) {
	case C.RM_DYNAMICS_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		position := int(code)/256 - 1
		// The detail field preserves omega/zeta and u0/v0 before C aliases them to sys/init.
		if name == "" && position >= 0 {
			fields := strings.Fields(names)
			if position < len(fields) {
				name = fields[position]
			}
		}
		return &dynamics.InvalidInputError{Name: name, Reason: C.GoString(&d.reason[0])}
	case C.RM_DYNAMICS_UNSTABLE:
		return &dynamics.UnstableError[T]{Limit: T(d.expected_value)}
	case C.RM_DYNAMICS_NOT_POSITIVE_DEFINITE:
		return &dynamics.NotPositiveDefiniteError{Column: int(d.index)}
	case C.RM_DYNAMICS_NOT_CONVERGED:
		return &dynamics.NotConvergedError{Sweeps: uint32(d.found)}
	default:
		return fmt.Errorf("dynamics cgo status %s (%d)", C.GoString(C.rm_dynamics_error_kind_name(code)), int32(code))
	}
}

// pointer supplies a non-null, pointer-free element even for empty slices, as C requires.
// C uses each pointer only during the call; it never retains Go memory.
func pointer[T any, U any](s []T) *U {
	if len(s) == 0 {
		s = make([]T, 1)
	}
	return (*U)(unsafe.Pointer(unsafe.SliceData(s)))
}
func matrixFits(n int) bool { return n > 0 && n <= int(^uint(0)>>1)/n/3 }

// ModesWorkLen returns the scalar workspace length, following dynamics.ModesWorkLen.
func ModesWorkLen(n int) int { return int(C.rm_dynamics_modes_work_len(C.size_t(n))) }

func system(s *dynamics.Sdof[float64]) *C.rm_dynamics_sdof {
	if s == nil {
		return nil
	}
	return &C.rm_dynamics_sdof{omega: C.double(s.Omega), zeta: C.double(s.Zeta)}
}

// NewSdof calls the Rust sdof_new function through C.
func NewSdof(omega float64, zeta float64) (*dynamics.Sdof[float64], error) {
	out, detail := C.rm_dynamics_sdof{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_new(C.double(omega), C.double(zeta), &out, &detail)
	return &dynamics.Sdof[float64]{Omega: float64(out.omega), Zeta: float64(out.zeta)}, failure[float64](code, &detail, "omega zeta out")
}

// SdofFromPeriod calls the Rust sdof_from_period function through C.
func SdofFromPeriod(period float64, zeta float64) (*dynamics.Sdof[float64], error) {
	out, detail := C.rm_dynamics_sdof{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_from_period(C.double(period), C.double(zeta), &out, &detail)
	return &dynamics.Sdof[float64]{Omega: float64(out.omega), Zeta: float64(out.zeta)}, failure[float64](code, &detail, "period zeta out")
}

// SdofFromMassStiffness calls the Rust sdof_from_mass_stiffness function through C.
func SdofFromMassStiffness(m float64, k float64, c float64) (*dynamics.Sdof[float64], error) {
	out, detail := C.rm_dynamics_sdof{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_from_mass_stiffness(C.double(m), C.double(k), C.double(c), &out, &detail)
	return &dynamics.Sdof[float64]{Omega: float64(out.omega), Zeta: float64(out.zeta)}, failure[float64](code, &detail, "m k c out")
}

// HarmonicResponse calls the Rust harmonic_response function through C.
func HarmonicResponse(zeta float64, r float64) ([5]float64, error) {
	out, detail := [5]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_harmonic_response(C.double(zeta), C.double(r), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "zeta r out")
}

// ResonancePeak calls the Rust resonance_peak function through C.
func ResonancePeak(zeta float64) ([2]float64, error) {
	out, detail := [2]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_resonance_peak(C.double(zeta), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "zeta out")
}

// RayleighCoefficients calls the Rust rayleigh_coefficients function through C.
func RayleighCoefficients(omega_i float64, omega_j float64, zeta_i float64, zeta_j float64) ([2]float64, error) {
	out, detail := [2]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_rayleigh_coefficients(C.double(omega_i), C.double(omega_j), C.double(zeta_i), C.double(zeta_j), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "omega_i omega_j zeta_i zeta_j out")
}

// RayleighRatio calls the Rust rayleigh_ratio function through C.
func RayleighRatio(a0 float64, a1 float64, omega float64) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_rayleigh_ratio(C.double(a0), C.double(a1), C.double(omega), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "a0 a1 omega out")
}

// ZetaFromDecay calls the Rust zeta_from_decay function through C.
func ZetaFromDecay(u_first float64, u_last float64, cycles uint32) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_zeta_from_decay(C.double(u_first), C.double(u_last), C.uint32_t(cycles), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "u_first u_last cycles out")
}

// ZetaFromHalfPower calls the Rust zeta_from_half_power function through C.
func ZetaFromHalfPower(f1 float64, f2 float64) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_zeta_from_half_power(C.double(f1), C.double(f2), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "f1 f2 out")
}

// CqcCorrelation calls the Rust cqc_correlation function through C.
func CqcCorrelation(beta float64, zeta float64) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_cqc_correlation(C.double(beta), C.double(zeta), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "beta zeta out")
}

// FreeResponse calls the Rust free_response function through C.
func FreeResponse(sys *dynamics.Sdof[float64], u0 float64, v0 float64, t float64) ([3]float64, error) {
	out, detail := [3]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_free_response(system(sys), C.double(u0), C.double(v0), C.double(t), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "sys u0 v0 t out")
}

// StepResponse calls the Rust step_response function through C.
func StepResponse(sys *dynamics.Sdof[float64], t float64) ([2]float64, error) {
	out, detail := [2]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_step_response(system(sys), C.double(t), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "sys t out")
}

// RectangularPulseResponse calls the Rust rectangular_pulse_response function through C.
func RectangularPulseResponse(sys *dynamics.Sdof[float64], td float64, t float64) ([2]float64, error) {
	out, detail := [2]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_rectangular_pulse_response(system(sys), C.double(td), C.double(t), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "sys td t out")
}

// RampStepResponse calls the Rust ramp_step_response function through C.
func RampStepResponse(sys *dynamics.Sdof[float64], tr float64, t float64) ([2]float64, error) {
	out, detail := [2]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_ramp_step_response(system(sys), C.double(tr), C.double(t), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "sys tr t out")
}

// SdofPeriod calls the Rust sdof_period function through C.
func SdofPeriod(sys *dynamics.Sdof[float64]) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_period(system(sys), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "sys out")
}

// SdofDampedOmega calls the Rust sdof_damped_omega function through C.
func SdofDampedOmega(sys *dynamics.Sdof[float64]) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_damped_omega(system(sys), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "sys out")
}

// Newmark calls the Rust newmark function through C.
func Newmark(sys *dynamics.Sdof[float64], gamma float64, beta float64, dt float64, p []float64, init [2]float64, out [][3]float64) error {
	if len(out) < len(p) {
		return dynamics.Newmark(sys, gamma, beta, dt, p, init, out)
	}
	ss := system(sys)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_newmark(ss, C.double(gamma), C.double(beta), C.double(dt), pointer[float64, C.double](p), C.size_t(len(p)), pointer[float64, C.double](init[:]), pointer[[3]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "sys gamma beta dt p n init out")
}

// CentralDifference calls the Rust central_difference function through C.
func CentralDifference(sys *dynamics.Sdof[float64], dt float64, p []float64, init [2]float64, out [][3]float64) error {
	if len(out) < len(p) {
		return dynamics.CentralDifference(sys, dt, p, init, out)
	}
	ss := system(sys)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_central_difference(ss, C.double(dt), pointer[float64, C.double](p), C.size_t(len(p)), pointer[float64, C.double](init[:]), pointer[[3]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "sys dt p n init out")
}

// PiecewiseExact calls the Rust piecewise_exact function through C.
func PiecewiseExact(sys *dynamics.Sdof[float64], dt float64, p []float64, init [2]float64, out [][3]float64) error {
	if len(out) < len(p) {
		return dynamics.PiecewiseExact(sys, dt, p, init, out)
	}
	ss := system(sys)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_piecewise_exact(ss, C.double(dt), pointer[float64, C.double](p), C.size_t(len(p)), pointer[float64, C.double](init[:]), pointer[[3]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "sys dt p n init out")
}

// PiecewisePeak calls the Rust piecewise_peak function through C.
func PiecewisePeak(sys *dynamics.Sdof[float64], dt float64, p []float64) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_piecewise_peak(system(sys), C.double(dt), pointer[float64, C.double](p), C.size_t(len(p)), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "sys dt p n out")
}

// ResponseSpectrum calls the Rust response_spectrum function through C.
func ResponseSpectrum(ag []float64, dt, zeta float64, periods []float64, out [][3]float64) error {
	if len(out) < len(periods) {
		return dynamics.ResponseSpectrum(ag, dt, zeta, periods, out)
	}
	n := C.size_t(len(periods))
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_response_spectrum(pointer[float64, C.double](ag), C.size_t(len(ag)), C.double(dt), C.double(zeta), pointer[float64, C.double](periods), n, pointer[[3]float64, C.double](out), &detail)
	return failure[float64](code, &detail, "ag ag_len dt zeta periods periods_len out")
}

// Srss calls the Rust srss function through C.
func Srss(r []float64) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_srss(pointer[float64, C.double](r), C.size_t(len(r)), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "r n out")
}

// Cqc calls the Rust cqc function through C.
func Cqc(r, omega []float64, zeta float64) (float64, error) {
	out, detail := [1]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_cqc(pointer[float64, C.double](r), C.size_t(len(r)), pointer[float64, C.double](omega), C.size_t(len(omega)), C.double(zeta), pointer[float64, C.double](out[:]), &detail)
	return out[0], failure[float64](code, &detail, "r r_len omega omega_len zeta out")
}

// Modes calls the Rust modes function through C.
func Modes(k, m []float64, n int, omega2, phi, work []float64) error {
	if !matrixFits(n) || len(k) < n*n || len(m) < n*n || len(omega2) < n || len(phi) < n*n || len(work) < 3*n*n {
		return dynamics.Modes(k, m, n, omega2, phi, work)
	}
	order := C.size_t(n)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modes(pointer[float64, C.double](k), pointer[float64, C.double](m), order, pointer[float64, C.double](omega2), pointer[float64, C.double](phi), pointer[float64, C.double](work), &detail)
	return failure[float64](code, &detail, "k m n omega2 phi work")
}

// Participation calls the Rust participation function through C.
func Participation(m []float64, n int, phi, influence []float64) ([2]float64, error) {
	if !matrixFits(n) || len(m) < n*n || len(phi) < n || len(influence) < n {
		return dynamics.Participation(m, n, phi, influence)
	}
	out, detail := [2]float64{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_participation(pointer[float64, C.double](m), C.size_t(n), pointer[float64, C.double](phi), pointer[float64, C.double](influence), pointer[float64, C.double](out[:]), &detail)
	return out, failure[float64](code, &detail, "m n phi iota out")
}

func systemF32(s *dynamics.Sdof[float32]) *C.rm_dynamics_sdof_f32 {
	if s == nil {
		return nil
	}
	return &C.rm_dynamics_sdof_f32{omega: C.float(s.Omega), zeta: C.float(s.Zeta)}
}

// NewSdofF32 calls the Rust sdof_new function through C.
func NewSdofF32(omega float32, zeta float32) (*dynamics.Sdof[float32], error) {
	out, detail := C.rm_dynamics_sdof_f32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_new_f32(C.float(omega), C.float(zeta), &out, &detail)
	return &dynamics.Sdof[float32]{Omega: float32(out.omega), Zeta: float32(out.zeta)}, failure[float32](code, &detail, "omega zeta out")
}

// SdofFromPeriodF32 calls the Rust sdof_from_period function through C.
func SdofFromPeriodF32(period float32, zeta float32) (*dynamics.Sdof[float32], error) {
	out, detail := C.rm_dynamics_sdof_f32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_from_period_f32(C.float(period), C.float(zeta), &out, &detail)
	return &dynamics.Sdof[float32]{Omega: float32(out.omega), Zeta: float32(out.zeta)}, failure[float32](code, &detail, "period zeta out")
}

// SdofFromMassStiffnessF32 calls the Rust sdof_from_mass_stiffness function through C.
func SdofFromMassStiffnessF32(m float32, k float32, c float32) (*dynamics.Sdof[float32], error) {
	out, detail := C.rm_dynamics_sdof_f32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_from_mass_stiffness_f32(C.float(m), C.float(k), C.float(c), &out, &detail)
	return &dynamics.Sdof[float32]{Omega: float32(out.omega), Zeta: float32(out.zeta)}, failure[float32](code, &detail, "m k c out")
}

// HarmonicResponseF32 calls the Rust harmonic_response function through C.
func HarmonicResponseF32(zeta float32, r float32) ([5]float32, error) {
	out, detail := [5]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_harmonic_response_f32(C.float(zeta), C.float(r), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "zeta r out")
}

// ResonancePeakF32 calls the Rust resonance_peak function through C.
func ResonancePeakF32(zeta float32) ([2]float32, error) {
	out, detail := [2]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_resonance_peak_f32(C.float(zeta), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "zeta out")
}

// RayleighCoefficientsF32 calls the Rust rayleigh_coefficients function through C.
func RayleighCoefficientsF32(omega_i float32, omega_j float32, zeta_i float32, zeta_j float32) ([2]float32, error) {
	out, detail := [2]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_rayleigh_coefficients_f32(C.float(omega_i), C.float(omega_j), C.float(zeta_i), C.float(zeta_j), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "omega_i omega_j zeta_i zeta_j out")
}

// RayleighRatioF32 calls the Rust rayleigh_ratio function through C.
func RayleighRatioF32(a0 float32, a1 float32, omega float32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_rayleigh_ratio_f32(C.float(a0), C.float(a1), C.float(omega), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "a0 a1 omega out")
}

// ZetaFromDecayF32 calls the Rust zeta_from_decay function through C.
func ZetaFromDecayF32(u_first float32, u_last float32, cycles uint32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_zeta_from_decay_f32(C.float(u_first), C.float(u_last), C.uint32_t(cycles), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "u_first u_last cycles out")
}

// ZetaFromHalfPowerF32 calls the Rust zeta_from_half_power function through C.
func ZetaFromHalfPowerF32(f1 float32, f2 float32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_zeta_from_half_power_f32(C.float(f1), C.float(f2), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "f1 f2 out")
}

// CqcCorrelationF32 calls the Rust cqc_correlation function through C.
func CqcCorrelationF32(beta float32, zeta float32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_cqc_correlation_f32(C.float(beta), C.float(zeta), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "beta zeta out")
}

// FreeResponseF32 calls the Rust free_response function through C.
func FreeResponseF32(sys *dynamics.Sdof[float32], u0 float32, v0 float32, t float32) ([3]float32, error) {
	out, detail := [3]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_free_response_f32(systemF32(sys), C.float(u0), C.float(v0), C.float(t), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "sys u0 v0 t out")
}

// StepResponseF32 calls the Rust step_response function through C.
func StepResponseF32(sys *dynamics.Sdof[float32], t float32) ([2]float32, error) {
	out, detail := [2]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_step_response_f32(systemF32(sys), C.float(t), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "sys t out")
}

// RectangularPulseResponseF32 calls the Rust rectangular_pulse_response function through C.
func RectangularPulseResponseF32(sys *dynamics.Sdof[float32], td float32, t float32) ([2]float32, error) {
	out, detail := [2]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_rectangular_pulse_response_f32(systemF32(sys), C.float(td), C.float(t), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "sys td t out")
}

// RampStepResponseF32 calls the Rust ramp_step_response function through C.
func RampStepResponseF32(sys *dynamics.Sdof[float32], tr float32, t float32) ([2]float32, error) {
	out, detail := [2]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_ramp_step_response_f32(systemF32(sys), C.float(tr), C.float(t), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "sys tr t out")
}

// SdofPeriodF32 calls the Rust sdof_period function through C.
func SdofPeriodF32(sys *dynamics.Sdof[float32]) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_period_f32(systemF32(sys), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "sys out")
}

// SdofDampedOmegaF32 calls the Rust sdof_damped_omega function through C.
func SdofDampedOmegaF32(sys *dynamics.Sdof[float32]) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_sdof_damped_omega_f32(systemF32(sys), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "sys out")
}

// NewmarkF32 calls the Rust newmark function through C.
func NewmarkF32(sys *dynamics.Sdof[float32], gamma float32, beta float32, dt float32, p []float32, init [2]float32, out [][3]float32) error {
	if len(out) < len(p) {
		return dynamics.Newmark(sys, gamma, beta, dt, p, init, out)
	}
	ss := systemF32(sys)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_newmark_f32(ss, C.float(gamma), C.float(beta), C.float(dt), pointer[float32, C.float](p), C.size_t(len(p)), pointer[float32, C.float](init[:]), pointer[[3]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "sys gamma beta dt p n init out")
}

// CentralDifferenceF32 calls the Rust central_difference function through C.
func CentralDifferenceF32(sys *dynamics.Sdof[float32], dt float32, p []float32, init [2]float32, out [][3]float32) error {
	if len(out) < len(p) {
		return dynamics.CentralDifference(sys, dt, p, init, out)
	}
	ss := systemF32(sys)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_central_difference_f32(ss, C.float(dt), pointer[float32, C.float](p), C.size_t(len(p)), pointer[float32, C.float](init[:]), pointer[[3]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "sys dt p n init out")
}

// PiecewiseExactF32 calls the Rust piecewise_exact function through C.
func PiecewiseExactF32(sys *dynamics.Sdof[float32], dt float32, p []float32, init [2]float32, out [][3]float32) error {
	if len(out) < len(p) {
		return dynamics.PiecewiseExact(sys, dt, p, init, out)
	}
	ss := systemF32(sys)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_piecewise_exact_f32(ss, C.float(dt), pointer[float32, C.float](p), C.size_t(len(p)), pointer[float32, C.float](init[:]), pointer[[3]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "sys dt p n init out")
}

// PiecewisePeakF32 calls the Rust piecewise_peak function through C.
func PiecewisePeakF32(sys *dynamics.Sdof[float32], dt float32, p []float32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_piecewise_peak_f32(systemF32(sys), C.float(dt), pointer[float32, C.float](p), C.size_t(len(p)), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "sys dt p n out")
}

// ResponseSpectrumF32 calls the Rust response_spectrum function through C.
func ResponseSpectrumF32(ag []float32, dt, zeta float32, periods []float32, out [][3]float32) error {
	if len(out) < len(periods) {
		return dynamics.ResponseSpectrum(ag, dt, zeta, periods, out)
	}
	n := C.size_t(len(periods))
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_response_spectrum_f32(pointer[float32, C.float](ag), C.size_t(len(ag)), C.float(dt), C.float(zeta), pointer[float32, C.float](periods), n, pointer[[3]float32, C.float](out), &detail)
	return failure[float32](code, &detail, "ag ag_len dt zeta periods periods_len out")
}

// SrssF32 calls the Rust srss function through C.
func SrssF32(r []float32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_srss_f32(pointer[float32, C.float](r), C.size_t(len(r)), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "r n out")
}

// CqcF32 calls the Rust cqc function through C.
func CqcF32(r, omega []float32, zeta float32) (float32, error) {
	out, detail := [1]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_cqc_f32(pointer[float32, C.float](r), C.size_t(len(r)), pointer[float32, C.float](omega), C.size_t(len(omega)), C.float(zeta), pointer[float32, C.float](out[:]), &detail)
	return out[0], failure[float32](code, &detail, "r r_len omega omega_len zeta out")
}

// ModesF32 calls the Rust modes function through C.
func ModesF32(k, m []float32, n int, omega2, phi, work []float32) error {
	if !matrixFits(n) || len(k) < n*n || len(m) < n*n || len(omega2) < n || len(phi) < n*n || len(work) < 3*n*n {
		return dynamics.Modes(k, m, n, omega2, phi, work)
	}
	order := C.size_t(n)
	var detail C.rm_dynamics_error_detail
	code := C.rm_dynamics_modes_f32(pointer[float32, C.float](k), pointer[float32, C.float](m), order, pointer[float32, C.float](omega2), pointer[float32, C.float](phi), pointer[float32, C.float](work), &detail)
	return failure[float32](code, &detail, "k m n omega2 phi work")
}

// ParticipationF32 calls the Rust participation function through C.
func ParticipationF32(m []float32, n int, phi, influence []float32) ([2]float32, error) {
	if !matrixFits(n) || len(m) < n*n || len(phi) < n || len(influence) < n {
		return dynamics.Participation(m, n, phi, influence)
	}
	out, detail := [2]float32{}, C.rm_dynamics_error_detail{}
	code := C.rm_dynamics_participation_f32(pointer[float32, C.float](m), C.size_t(n), pointer[float32, C.float](phi), pointer[float32, C.float](influence), pointer[float32, C.float](out[:]), &detail)
	return out, failure[float32](code, &detail, "m n phi iota out")
}
