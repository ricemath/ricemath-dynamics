//go:build cgo

package dynamicscgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

func must[V any](v V, e error) V {
	if e != nil {
		panic(e)
	}
	return v
}
func number(s string) float64 { v, _, e := fixture.Float(s); return must(v, e) }
func functions[T dynamics.Float](single bool) map[string][2]any {
	return map[string][2]any{
		"half_sine_pulse_response": {dynamics.HalfSinePulseResponse[T], choose(single, HalfSinePulseResponse, HalfSinePulseResponseF32)},
		"triangular_pulse_response": {dynamics.TriangularPulseResponse[T], choose(single, TriangularPulseResponse, TriangularPulseResponseF32)},
		"rayleigh_damping_matrix": {dynamics.RayleighDampingMatrix[T], choose(single, RayleighDampingMatrix, RayleighDampingMatrixF32)},
		"modal_damping_matrix": {dynamics.ModalDampingMatrix[T], choose(single, ModalDampingMatrix, ModalDampingMatrixF32)},
		"modal_damping_ratios": {dynamics.ModalDampingRatios[T], choose(single, ModalDampingRatios, ModalDampingRatiosF32)},
		"newmark_bilinear": {dynamics.NewmarkBilinear[T], choose(single, NewmarkBilinear, NewmarkBilinearF32)},
		"newmark_mdof": {dynamics.NewmarkMdof[T], choose(single, NewmarkMdof, NewmarkMdofF32)},
		"energy_history": {dynamics.EnergyHistory[T], choose(single, EnergyHistory, EnergyHistoryF32)},
		"input_energy_spectrum": {dynamics.InputEnergySpectrum[T], choose(single, InputEnergySpectrum, InputEnergySpectrumF32)},
		"modal_time_history": {dynamics.ModalTimeHistory[T], choose(single, ModalTimeHistory, ModalTimeHistoryF32)},
		"modal_force_frf": {dynamics.ModalForceFrf[T], choose(single, ModalForceFrf, ModalForceFrfF32)},
		"modal_ground_frf": {dynamics.ModalGroundFrf[T], choose(single, ModalGroundFrf, ModalGroundFrfF32)},
		"response_spectrum_total": {dynamics.ResponseSpectrumTotal[T], choose(single, ResponseSpectrumTotal, ResponseSpectrumTotalF32)},
		"ductility_demand": {dynamics.DuctilityDemand[T], choose(single, DuctilityDemand, DuctilityDemandF32)},
		"yield_strength_for_ductility": {dynamics.YieldStrengthForDuctility[T], choose(single, YieldStrengthForDuctility, YieldStrengthForDuctilityF32)},
		"constant_ductility_spectrum": {dynamics.ConstantDuctilitySpectrum[T], choose(single, ConstantDuctilitySpectrum, ConstantDuctilitySpectrumF32)},

		"sdof_from_period":           {dynamics.SdofFromPeriod[T], choose(single, SdofFromPeriod, SdofFromPeriodF32)},
		"sdof_from_mass_stiffness":   {dynamics.SdofFromMassStiffness[T], choose(single, SdofFromMassStiffness, SdofFromMassStiffnessF32)},
		"free_response":              {dynamics.FreeResponse[T], choose(single, FreeResponse, FreeResponseF32)},
		"harmonic_response":          {dynamics.HarmonicResponse[T], choose(single, HarmonicResponse, HarmonicResponseF32)},
		"resonance_peak":             {dynamics.ResonancePeak[T], choose(single, ResonancePeak, ResonancePeakF32)},
		"step_response":              {dynamics.StepResponse[T], choose(single, StepResponse, StepResponseF32)},
		"rectangular_pulse_response": {dynamics.RectangularPulseResponse[T], choose(single, RectangularPulseResponse, RectangularPulseResponseF32)},
		"ramp_step_response":         {dynamics.RampStepResponse[T], choose(single, RampStepResponse, RampStepResponseF32)},
		"newmark":                    {dynamics.Newmark[T], choose(single, Newmark, NewmarkF32)},
		"central_difference":         {dynamics.CentralDifference[T], choose(single, CentralDifference, CentralDifferenceF32)},
		"piecewise_exact":            {dynamics.PiecewiseExact[T], choose(single, PiecewiseExact, PiecewiseExactF32)},
		"piecewise_peak":             {dynamics.PiecewisePeak[T], choose(single, PiecewisePeak, PiecewisePeakF32)},
		"response_spectrum":          {dynamics.ResponseSpectrum[T], choose(single, ResponseSpectrum, ResponseSpectrumF32)},
		"rayleigh_coefficients":      {dynamics.RayleighCoefficients[T], choose(single, RayleighCoefficients, RayleighCoefficientsF32)},
		"rayleigh_ratio":             {dynamics.RayleighRatio[T], choose(single, RayleighRatio, RayleighRatioF32)},
		"zeta_from_decay":            {dynamics.ZetaFromDecay[T], choose(single, ZetaFromDecay, ZetaFromDecayF32)},
		"zeta_from_half_power":       {dynamics.ZetaFromHalfPower[T], choose(single, ZetaFromHalfPower, ZetaFromHalfPowerF32)},
		"modes":                      {dynamics.Modes[T], choose(single, Modes, ModesF32)},
		"participation":              {dynamics.Participation[T], choose(single, Participation, ParticipationF32)},
		"srss":                       {dynamics.Srss[T], choose(single, Srss, SrssF32)},
		"cqc_correlation":            {dynamics.CqcCorrelation[T], choose(single, CqcCorrelation, CqcCorrelationF32)},
		"cqc":                        {dynamics.Cqc[T], choose(single, Cqc, CqcF32)},
	}
}

func choose(single bool, a, b any) any { return map[bool]any{false: a, true: b}[single] }

func records() map[string][]float64 {
	r := map[string][]float64{}
	for _, row := range must(fixture.Read("../../tests/fixtures/records.tsv")).Rows {
		r[row[0]] = must(fixture.Floats(row[1], ","))
	}
	return r
}

func rows(single bool) [][]string {
	name := choose(single, "cases.tsv", "cases_f32.tsv").(string)
	return must(fixture.Read("../../tests/fixtures/" + name)).Rows
}

func flat[T dynamics.Float](out [][3]T) []T {
	a := make([]T, 0, 3*len(out))
	for _, r := range out {
		a = append(a, r[:]...)
	}
	return a
}

// invoke adapts fixture argument shapes without sharing numerical code with either implementation.
func invoke[T dynamics.Float](r []string, rec map[string][]float64, f any) ([]T, error) {
	argsText := r[3]
	if argsText == "" {
		argsText = "-"
	}
	raw := must(fixture.Floats(argsText, ","))
	a := make([]T, len(raw))
	for i, v := range raw {
		a[i] = T(v)
	}
	arg := func(i int) T {
		if i >= len(a) {
			return T(math.NaN())
		}
		return a[i]
	}
	record := func(n int) []T {
		v := make([]T, min(n, len(rec[r[4]])))
		for i := range v {
			v[i] = T(rec[r[4]][i])
		}
		return v
	}
	short := 0
	if r[2] == "short_out" || r[2] == "short_work" {
		short = 1
	}
	return invokeShape(f, a, arg, record, short)
}

func invokeShape[T dynamics.Float](f any, a []T, arg func(int) T, record func(int) []T, short int) ([]T, error) {
	s, e := dynamics.NewSdof(arg(0), arg(1))
	if reflect.TypeOf(f).In(0) == reflect.TypeOf(s) && e != nil {
		return nil, e
	}
	switch fn := f.(type) {
	case func(*dynamics.Sdof[T], T, T, T) ([3]T, error):
		v, e := fn(s, arg(2), arg(3), arg(4))
		return v[:], e
	case func(*dynamics.Sdof[T], T) ([2]T, error):
		v, e := fn(s, arg(2))
		return v[:], e
	case func(*dynamics.Sdof[T], T, T) ([2]T, error):
		v, e := fn(s, arg(2), arg(3))
		return v[:], e
	case func(*dynamics.Sdof[T], T, []T, [2]T, [][3]T) error:
		n := int(arg(5))
		out := make([][3]T, max(0, n-short))
		e := fn(s, arg(2), record(n), [2]T{arg(3), arg(4)}, out)
		return flat(out), e
	case func(*dynamics.Sdof[T], T, T, T, []T, [2]T, [][3]T) error:
		n := int(arg(7))
		out := make([][3]T, max(0, n-short))
		e := fn(s, arg(2), arg(3), arg(4), record(n), [2]T{arg(5), arg(6)}, out)
		return flat(out), e
	case func(*dynamics.Sdof[T], T, []T) (T, error):
		v, e := fn(s, arg(2), record(int(arg(3))))
		return []T{v}, e
	case func([]T, T, T, []T, [][3]T) error:
		out := make([][3]T, 1-short)
		e := fn(record(int(arg(2))), arg(0), arg(1), []T{arg(3)}, out)
		return flat(out), e
	}
	return invokeMatrix(f, a, arg, short)
}

func invokeMatrix[T dynamics.Float](f any, a []T, arg func(int) T, short int) ([]T, error) {
	switch fn := f.(type) {
	case func([]T, []T, int, []T, []T, []T) error:
		n := int(arg(0))
		size := n * n
		w, p := make([]T, n, n+size), make([]T, size)
		work := make([]T, 3*size-short)
		e := fn(a[1:1+size], a[1+size:], n, w, p, work)
		return append(w, p...), e
	case func([]T, int, []T, []T) ([2]T, error):
		n := int(arg(0))
		v, e := fn(a[1:1+n*n], n, a[1+n*n:1+n*n+n], a[1+n*n+n:])
		return v[:], e
	case func([]T) (T, error):
		v, e := fn(a)
		return []T{v}, e
	case func([]T, []T, T) (T, error):
		n := int(arg(1))
		v, e := fn(a[2:2+n], a[2+n:], arg(0))
		return []T{v}, e
	}
	return invokeScalar(f, arg)
}

func invokeScalar[T dynamics.Float](f any, arg func(int) T) ([]T, error) {
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	for i := range args {
		v := reflect.ValueOf(arg(i))
		if fn.Type().In(i).Kind() == reflect.Uint32 {
			v = reflect.ValueOf(uint32(max(0, float64(arg(i)))))
		}
		args[i] = v
	}
	result := fn.Call(args)
	if !result[1].IsNil() {
		return nil, result[1].Interface().(error)
	}
	if s, ok := result[0].Interface().(*dynamics.Sdof[T]); ok {
		return []T{s.Omega, s.Zeta, s.Period(), s.DampedOmega()}, nil
	}
	if v, ok := result[0].Interface().(T); ok {
		return []T{v}, nil
	}
	v := result[0]
	out := make([]T, v.Len())
	for i := range out {
		out[i] = v.Index(i).Interface().(T)
	}
	return out, nil
}

func errorKind(e error) string {
	if e == nil {
		return "-"
	}
	var v *dynamics.InvalidInputError
	if errors.As(e, &v) {
		return "InvalidInput:" + v.Name
	}
	for name, sentinel := range map[string]error{"Unstable": dynamics.ErrUnstable, "NotPositiveDefinite": dynamics.ErrNotPositiveDefinite, "NotConverged": dynamics.ErrNotConverged} {
		if errors.Is(e, sentinel) {
			return name
		}
	}
	return e.Error()
}

func agreement[T dynamics.Float](t *testing.T, single bool) {
	t.Helper()
	if ModesWorkLen(3) != dynamics.ModesWorkLen(3) {
		t.Fatal("workspace length")
	}
	fs := functions[T](single)
	rec := records()
	equal, total := 0, 0
	eps := 0x1p-52
	if single {
		eps = 0x1p-23
	}
	for _, r := range rows(single) {
		name := r[0]
		if r[0] == "sdof" {
			name = "sdof_from_period"
			if r[1] == "mks" {
				name = "sdof_from_mass_stiffness"
			}
		}
		pair, ok := fs[name]
		if !ok {
			t.Fatalf("unhandled fixture function %s", r[0])
		}
		x, e := invoke[T](r, rec, pair[0])
		y, ce := invoke[T](r, rec, pair[1])
		at := strings.Join(r[:3], " ") + " index=" + r[5]
		if errorKind(e) != r[6] || errorKind(ce) != r[6] {
			t.Errorf("%s: Go=%v C=%v want=%s", at, e, ce, r[6])
			continue
		}
		if e != nil {
			if !reflect.DeepEqual(e, ce) {
				t.Errorf("%s: error fields differ: %v / %v", at, e, ce)
			}
			continue
		}
		i := int(number(r[5]))
		o, bound := number(r[7]), number(r[9])*eps*number(r[8])
		gx, cy := float64(x[i]), float64(y[i])
		if !(math.Abs(gx-o) <= bound && math.Abs(cy-o) <= bound && math.Abs(gx-cy) <= 2*bound) {
			t.Errorf("%s: Go=%g C=%g oracle=%g bound=%g", at, gx, cy, o, bound)
		}
		total++
		if math.Float64bits(gx) == math.Float64bits(cy) {
			equal++
		}
	}
	t.Logf("single=%t: equal bits %d/%d value rows", single, equal, total)
}

func TestFixtureAgreement(t *testing.T) { agreement[float64](t, false); agreement[float32](t, true) }

func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			s := &dynamics.Sdof[float64]{Omega: float64(i + 1), Zeta: 0.05}
			actual := must(NewSdof(s.Omega, s.Zeta))
			if *actual != *s || math.Abs(must(SdofPeriod(s))-s.Period()) > 1e-14 || math.Abs(must(SdofDampedOmega(s))-s.DampedOmega()) > 1e-14 {
				t.Error("system queries")
			}
			small := must(NewSdofF32(float32(s.Omega), float32(s.Zeta)))
			if math.Abs(float64(must(SdofPeriodF32(small))-small.Period())) > 1e-6 || math.Abs(float64(must(SdofDampedOmegaF32(small))-small.DampedOmega())) > 1e-6 {
				t.Error("f32 system queries")
			}
			for j := range 50 {
				tt := float64(j) / 10
				want, we := dynamics.FreeResponse(s, 1, 0, tt)
				got, e := FreeResponse(s, 1, 0, tt)
				if e != nil || we != nil || math.Abs(got[0]-want[0]) > 1e-12 {
					t.Errorf("call %d: %v %v", i, got, e)
				}
				_, e = FreeResponse(s, 1, 0, -tt-1)
				var detail *dynamics.InvalidInputError
				if !errors.As(e, &detail) || detail.Name != "t" {
					t.Errorf("call %d: %v", i, e)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, key string, cgo bool) {
	pair := functions[float64](false)[key]
	f := pair[0]
	if cgo {
		f = pair[1]
	}
	for _, r := range rows(false) {
		if r[0] == key && r[6] == "-" {
			a := must(fixture.Floats(r[3], ","))
			s := &dynamics.Sdof[float64]{Omega: a[0], Zeta: a[1]}
			var run func() error
			switch fn := f.(type) {
			case func(*dynamics.Sdof[float64], float64) ([2]float64, error):
				run = func() error { _, e := fn(s, a[2]); return e }
			case func(*dynamics.Sdof[float64], float64, float64, float64) ([3]float64, error):
				run = func() error { _, e := fn(s, a[2], a[3], a[4]); return e }
			}
			b.ResetTimer()
			for range b.N {
				if e := run(); e != nil {
					b.Fatal(e)
				}
			}
			return
		}
	}
	b.Fatal("missing benchmark fixture ", key)
}
func BenchmarkStepResponseGo(b *testing.B)  { benchmark(b, "step_response", false) }
func BenchmarkStepResponseCgo(b *testing.B) { benchmark(b, "step_response", true) }
func BenchmarkFreeResponseGo(b *testing.B)  { benchmark(b, "free_response", false) }
func BenchmarkFreeResponseCgo(b *testing.B) { benchmark(b, "free_response", true) }

func TestExtensionWorkspaceParity(t *testing.T) {
 for _, n := range []int{-1, 0, 1, 3, int(^uint(0)>>1)} {
  if got, want := NewmarkMdofWorkLen(n), dynamics.NewmarkMdofWorkLen(n); got != want { t.Errorf("n=%d: %d != %d", n, got, want) }
 }
}
