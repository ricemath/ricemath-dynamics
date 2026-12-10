//go:build cgo

package dynamicscgo

import (
	"errors"
	"fmt"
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
		"half_sine_pulse_response":     {dynamics.HalfSinePulseResponse[T], choose(single, HalfSinePulseResponse, HalfSinePulseResponseF32)},
		"triangular_pulse_response":    {dynamics.TriangularPulseResponse[T], choose(single, TriangularPulseResponse, TriangularPulseResponseF32)},
		"rayleigh_damping_matrix":      {dynamics.RayleighDampingMatrix[T], choose(single, RayleighDampingMatrix, RayleighDampingMatrixF32)},
		"modal_damping_matrix":         {dynamics.ModalDampingMatrix[T], choose(single, ModalDampingMatrix, ModalDampingMatrixF32)},
		"modal_damping_ratios":         {dynamics.ModalDampingRatios[T], choose(single, ModalDampingRatios, ModalDampingRatiosF32)},
		"newmark_bilinear":             {dynamics.NewmarkBilinear[T], choose(single, NewmarkBilinear, NewmarkBilinearF32)},
		"newmark_mdof":                 {dynamics.NewmarkMdof[T], choose(single, NewmarkMdof, NewmarkMdofF32)},
		"energy_history":               {dynamics.EnergyHistory[T], choose(single, EnergyHistory, EnergyHistoryF32)},
		"input_energy_spectrum":        {dynamics.InputEnergySpectrum[T], choose(single, InputEnergySpectrum, InputEnergySpectrumF32)},
		"modal_time_history":           {dynamics.ModalTimeHistory[T], choose(single, ModalTimeHistory, ModalTimeHistoryF32)},
		"modal_force_frf":              {dynamics.ModalForceFrf[T], choose(single, ModalForceFrf, ModalForceFrfF32)},
		"modal_ground_frf":             {dynamics.ModalGroundFrf[T], choose(single, ModalGroundFrf, ModalGroundFrfF32)},
		"response_spectrum_total":      {dynamics.ResponseSpectrumTotal[T], choose(single, ResponseSpectrumTotal, ResponseSpectrumTotalF32)},
		"ductility_demand":             {dynamics.DuctilityDemand[T], choose(single, DuctilityDemand, DuctilityDemandF32)},
		"yield_strength_for_ductility": {dynamics.YieldStrengthForDuctility[T], choose(single, YieldStrengthForDuctility, YieldStrengthForDuctilityF32)},
		"constant_ductility_spectrum":  {dynamics.ConstantDuctilitySpectrum[T], choose(single, ConstantDuctilitySpectrum, ConstantDuctilitySpectrumF32)},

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

// as asserts the dynamic type of x; a wrong type is a test bug, so it panics.
func as[V any](x any) V {
	v, ok := x.(V)
	if !ok {
		panic(fmt.Sprintf("unexpected dynamic type %T", x))
	}
	return v
}

// deepEqual compares two values, errors included, with reflect.DeepEqual.
func deepEqual(a, b any) bool { return reflect.DeepEqual(a, b) }

func choose(single bool, a, b any) any { return map[bool]any{false: a, true: b}[single] }

func records() map[string][]float64 {
	r := map[string][]float64{}
	for _, row := range must(fixture.Read("../../tests/fixtures/records.tsv")).Rows {
		r[row[0]] = must(fixture.Floats(row[1], ","))
	}
	return r
}

func rows(single bool) [][]string {
	name := as[string](choose(single, "cases.tsv", "cases_f32.tsv"))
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
		return nil, as[error](result[1].Interface())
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
		out[i] = as[T](v.Index(i).Interface())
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
			if !deepEqual(e, ce) {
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
		if r[0] != key || r[6] != "-" {
			continue
		}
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
	b.Fatal("missing benchmark fixture ", key)
}
func BenchmarkStepResponseGo(b *testing.B)  { benchmark(b, "step_response", false) }
func BenchmarkStepResponseCgo(b *testing.B) { benchmark(b, "step_response", true) }
func BenchmarkFreeResponseGo(b *testing.B)  { benchmark(b, "free_response", false) }
func BenchmarkFreeResponseCgo(b *testing.B) { benchmark(b, "free_response", true) }

func TestExtensionWorkspaceParity(t *testing.T) {
	for _, n := range []int{-1, 0, 1, 3, int(^uint(0) >> 1)} {
		if got, want := NewmarkMdofWorkLen(n), dynamics.NewmarkMdofWorkLen(n); got != want {
			t.Errorf("n=%d: %d != %d", n, got, want)
		}
	}
}

func mdofCompute[T dynamics.Float](a []T, fn any) ([]T, error) {
	NewmarkMdof := as[func(dynamics.MdofMatrices[T], int, T, []T, [2][]T, []T, []T) error](fn)
	n, w, o := int(a[0]), int(a[2]), int(a[3])
	inputs, tail := [6][]T{}, a[10:]
	for i := range inputs {
		size := int(a[i+4])
		inputs[i], tail = tail[:size], tail[size:]
	}
	m, c, k, u, v, p := inputs[0], inputs[1], inputs[2], inputs[3], inputs[4], inputs[5]
	work, out := make([]T, w), make([]T, o)
	for i := range work {
		work[i] = 1
	}
	for i := range out {
		out[i] = 1
	}
	err := NewmarkMdof(dynamics.MdofMatrices[T]{M: m, C: c, K: k}, n, a[1], p, [2][]T{u, v}, work, out)
	for _, x := range work[min(len(work), NewmarkMdofWorkLen(n)):] {
		demand(x == 1, "work tail")
	}
	for i, x := range out {
		demand((err == nil && i < 3*len(p)) || x == 1, "output preservation")
	}
	return out, err
}

func bilinearCompute[T dynamics.Float](a []T, short bool, fn any) ([]T, error) {
	NewmarkBilinear := as[func(*dynamics.Sdof[T], T, T, T, []T, [][4]T) error](fn)
	s, err := dynamics.NewSdof(a[0], a[1])
	if err != nil {
		return nil, err
	}
	n := len(a) - 5
	out := make([][4]T, n+1-selectValue(2, 0, short))
	for i := range out {
		out[i] = [4]T{123, 123, 123, 123}
	}
	err = NewmarkBilinear(s, a[2], a[3], a[4], a[5:], out)
	flat := make([]T, 0, 4*len(out))
	for i, row := range out {
		if err != nil || i >= n {
			demand(row == [4]T{123, 123, 123, 123}, "bilinear output preservation")
		}
		flat = append(flat, row[:]...)
	}
	return flat, err
}

func modalFrfRow[T dynamics.Float](f []string, fn any) ([]T, error) {
	ModalForceFrf := as[func([]T, []T, int, T, []T, T, [][2]T) error](fn)
	ModalGroundFrf := as[func(dynamics.ModalBasis[T], T, T, [][2]T) error](fn)
	a := convert[T](must(fixture.Floats(f[3], ",")))
	n := int(number(strings.Split(f[3], ",")[0]))
	m := max(n, 1)
	e, phi, g, force := a[3:3+m], a[3+m:3+m+m*m], a[3+m+m*m:3+2*m+m*m], a[3+2*m+m*m:]
	if f[2] == "short_e" {
		e = e[:0]
	}
	if f[2] == "short_phi" {
		phi = phi[:0]
	}
	if f[2] == "short_load" {
		force = force[:0]
	}
	out := make([][2]T, selectValue(0, n+1, f[2] == "short_out"))
	for i := range out {
		out[i] = [2]T{1, 1}
	}
	var err error
	if f[0] == "modal_force_frf" {
		err = ModalForceFrf(e, phi, n, a[1], force, a[2], out)
	} else {
		err = ModalGroundFrf(dynamics.ModalBasis[T]{Omega2: e, Phi: phi, N: n, Gamma: g}, a[1], a[2], out)
	}
	if err != nil {
		for _, v := range out {
			demand(v == [2]T{1, 1}, "error changed output")
		}
		return nil, err
	}
	demand(out[n] == [2]T{1, 1}, "FRF output tail")
	flat := make([]T, 2*n)
	for i := 0; i < n; i++ {
		copy(flat[2*i:], out[i][:])
	}
	return flat, nil
}

func modalHistoryRow[T dynamics.Float](f []string, fn any) ([]T, error) {
	ModalTimeHistory := as[func(dynamics.ModalBasis[T], T, []T, T, int, [][3]T, []T) error](fn)
	raw := must(fixture.Floats(f[3], ","))
	a := convert[T](raw)
	n, dof, samples := int(raw[0]), int(raw[1]), int(raw[4])
	m := 1
	for m*(m+2) != len(a)-5 {
		m++
	}
	cut := func(name string, n int) int { return n - selectValue(1, 0, f[2] == "short_"+name) }
	e, phi, g := a[5:5+m], a[5+m:5+m+m*m], a[5+m+m*m:]
	b := dynamics.ModalBasis[T]{Omega2: e[:cut("omega2", m)], Phi: phi[:cut("phi", m*m)], N: n, Gamma: g[:cut("gamma", m)]}
	var ag []T
	for _, r := range must(fixture.Read("../../tests/fixtures/records.tsv")).Rows {
		if r[0] == f[4] {
			ag = convert[T](must(fixture.Floats(r[1], ",")))
		}
	}
	ag = ag[:samples]
	if f[2] == "nan_ag" {
		ag[1] = T(math.NaN())
	}
	work := make([][3]T, cut("work", max(samples, 1)))
	out := make([]T, cut("out", max(samples, 1)))
	err := ModalTimeHistory(b, a[2], ag, a[3], dof, work, out)
	return out, err
}

func energyCase[T dynamics.Float](r []string, records map[string][]T, fn any) ([]T, error) {
	EnergyHistory := as[func(*dynamics.Sdof[T], T, []T, [][4]T) error](fn)
	InputEnergySpectrum := as[func([]T, T, T, []T, [][2]T) error](fn)
	a := convert[T](must(fixture.Floats(r[2], ",")))
	nIndex := selectValue(3, 2, r[0] == "energy_history")
	n := int(a[nIndex])
	ag := append([]T{}, records[r[3]][:n]...)
	if r[1] == "nan_ag" {
		ag[1] = T(math.NaN())
	}
	short := selectValue(1, 0, r[1] == "short_out")
	if r[0] == "energy_history" {
		s, e := dynamics.NewSdof(a[0], a[1])
		if e != nil {
			return nil, e
		}
		out := make([][4]T, max(0, n-short))
		e = EnergyHistory(s, a[2], ag, out)
		flat := make([]T, 0, 4*len(out))
		for _, row := range out {
			flat = append(flat, row[:]...)
		}
		return flat, e
	}
	out := make([][2]T, max(0, len(a)-3-short))
	e := InputEnergySpectrum(ag, a[1], a[0], a[3:], out)
	flat := make([]T, 0, 2*len(out))
	for _, row := range out {
		flat = append(flat, row[:]...)
	}
	return flat, e
}

func dampingMatrixCall[T dynamics.Float](name string, a [][]T, n int, w, c []T, fn any) error {
	switch name {
	case "rayleigh_damping_matrix", "rayleigh":
		return as[func(T, T, []T, []T, int, []T) error](fn)(a[0][0], a[0][1], a[1], a[2], n, c)
	case "modal_damping_matrix", "modal":
		return as[func([]T, []T, []T, []T, int, []T, []T) error](fn)(a[1], a[3], a[4], a[5], n, w, c)
	default:
		return as[func([]T, []T, []T, int, []T) error](fn)(a[6], a[3], a[4], n, c)
	}
}

func convert[T dynamics.Float](raw []float64) []T {
	out := make([]T, len(raw))
	for i, x := range raw {
		out[i] = T(x)
	}
	return out
}

func selectValue[T any](a, b T, yes bool) T {
	if yes {
		return a
	}
	return b
}

func demand(ok bool, why string) {
	if !ok {
		panic(why)
	}
}

func extensionInvoke[T dynamics.Float](r []string, rec map[string][]T, fn any) ([]T, error) {
	a := convert[T](must(fixture.Floats(strings.ReplaceAll(r[3], ";", ","), ",")))
	switch r[0] {
	case "newmark_mdof":
		return mdofCompute(a, fn)
	case "newmark_bilinear":
		return bilinearCompute(a, r[2] == "short_out", fn)
	case "modal_force_frf", "modal_ground_frf":
		return modalFrfRow[T](r, fn)
	case "modal_time_history":
		return modalHistoryRow[T](r, fn)
	case "energy_history", "input_energy_spectrum":
		return energyCase[T](append(r[:1:1], r[2:]...), rec, fn)
	case "rayleigh_damping_matrix", "modal_damping_matrix", "modal_damping_ratios":
		groups := strings.Split(r[3], ";")
		inputs := make([][]T, len(groups))
		for i, g := range groups {
			inputs[i] = convert[T](must(fixture.Floats(g, ",")))
		}
		n := int(number(r[2]))
		out, work := make([]T, max(1, n*n)), make([]T, max(1, n*n))
		return out, dampingMatrixCall(r[0], inputs, n, work, out, fn)
	case "response_spectrum_total":
		ag := rec[r[4]]
		out := make([][2]T, 1)
		e := as[func([]T, T, T, []T, [][3]T, [][2]T) error](fn)(ag, a[0], a[1], []T{a[2]}, make([][3]T, len(ag)), out)
		return out[0][:], e
	case "ductility_demand", "yield_strength_for_ductility", "constant_ductility_spectrum":
		ag := a[5 : len(a)-1]
		work := make([][4]T, len(ag))
		if r[0] == "constant_ductility_spectrum" {
			out := make([][3]T, 1)
			e := as[func([]T, T, T, T, T, []T, [][4]T, [][3]T) error](fn)(ag, a[4], a[1], a[2], a[3], []T{a[0]}, work, out)
			return out[0][:], e
		}
		sys := &dynamics.Sdof[T]{Omega: a[0], Zeta: a[1]}
		param := a[2]
		if r[0] == "ductility_demand" {
			param = a[len(a)-1]
		}
		v, e := as[func(*dynamics.Sdof[T], T, T, T, []T, [][4]T) (T, error)](fn)(sys, param, a[3], a[4], ag, work)
		return []T{v}, e
	}
	panic("unhandled extension " + r[0])
}

// Given a pulse fixture row, compare both implementations to the bound and to each other.
func pulseReplay[T dynamics.Float](t *testing.T, r []string, pair [2]any, eps float64) {
	t.Helper()
	a := convert[T](must(fixture.Floats(r[3], ",")))
	sys := &dynamics.Sdof[T]{Omega: a[0], Zeta: a[1]}
	var previous error
	for j, fn := range pair {
		got, e := as[func(*dynamics.Sdof[T], T, T) ([2]T, error)](fn)(sys, a[2], a[3])
		if errorKind(e) != r[4] {
			t.Fatalf("pulse_shapes %s: %v", r[2], e)
		}
		if j == 1 && !deepEqual(e, previous) {
			t.Fatalf("pulse error fields: %v / %v", e, previous)
		}
		previous = e
		if e == nil {
			for i, v := range got {
				if math.Abs(float64(v)-number(r[5+i])) > number(r[8])*eps*number(r[7]) {
					t.Fatalf("pulse bound: %s %v", r[2], got)
				}
			}
		}
	}
}

// Given extension fixtures, compare both implementations to O/X bounds and compare all typed error fields.
func extensionReplay[T dynamics.Float](t *testing.T, single bool) {
	t.Helper()
	fs := functions[T](single)
	rec := map[string][]T{}
	for name, r := range records() {
		rec[name] = convert[T](r)
	}
	eps := selectValue(0x1p-23, 0x1p-52, single)
	covered := map[string]bool{}
	rows, equal := 0, 0
	for _, stem := range []string{"damping_matrix", "elastoplastic", "newmark_mdof", "energy", "modal_frf", "modal_history", "spectrum_total", "ductility", "pulse_shapes"} {
		table := must(fixture.Read("../../tests/data/" + stem + selectValue("_f32.tsv", ".tsv", single)))
		for _, raw := range table.Rows {
			r := raw
			if stem == "energy" {
				r = append([]string{raw[0], "-"}, raw[1:]...)
			}
			pair := fs[r[0]]
			covered[r[0]] = true
			if stem == "pulse_shapes" {
				pulseReplay[T](t, r, pair, eps)
				continue
			}
			x, e := extensionInvoke(r, rec, pair[0])
			y, ce := extensionInvoke(r, rec, pair[1])
			want := r[6]
			if strings.HasPrefix(want, "NotPositiveDefinite:") {
				want = "NotPositiveDefinite"
			}
			if errorKind(e) != want || errorKind(ce) != want || !deepEqual(e, ce) {
				t.Fatalf("%s %s: Go=%v C=%v want=%s", stem, r[2], e, ce, r[6])
			}
			if e != nil {
				continue
			}
			rows++
			if extensionRow(t, stem, r, x, y, eps) {
				equal++
			}
		}
	}
	if len(covered) != 16 {
		t.Fatalf("covered %d extensions, want 16", len(covered))
	}
	t.Logf("single=%t: extension rows with equal Go and native bits %d/%d", single, equal, rows)
}

func TestExtensionFixtureAgreement(t *testing.T) {
	extensionReplay[float64](t, false)
	extensionReplay[float32](t, true)
}

// Given fresh one-mode points, compare static FRFs to the independent scalar equilibrium solution.
func extensionIndependentPoints[T dynamics.Float](t *testing.T, single bool) {
	t.Helper()
	fs := functions[T](single)
	eps := selectValue(0x1p-23, 0x1p-52, single)
	for _, omega2 := range []T{7, 19} {
		for _, w := range []T{0, 0.7, 2.3} {
			zeta := T(0.13)
			re := float64(omega2) - float64(w)*float64(w)
			imaginary := 2 * float64(zeta) * math.Sqrt(float64(omega2)) * float64(w)
			denom := re*re + imaginary*imaginary
			for _, name := range []string{"modal_force_frf", "modal_ground_frf"} {
				for _, fn := range fs[name] {
					out := make([][2]T, 2)
					out[1] = [2]T{123, 456}
					var e error
					if name == "modal_force_frf" {
						e = as[func([]T, []T, int, T, []T, T, [][2]T) error](fn)([]T{omega2}, []T{1}, 1, zeta, []T{1}, w, out)
					} else {
						e = as[func(dynamics.ModalBasis[T], T, T, [][2]T) error](fn)(dynamics.ModalBasis[T]{Omega2: []T{omega2}, Phi: []T{1}, N: 1, Gamma: []T{1}}, zeta, w, out)
					}
					want := [2]float64{re / denom, -imaginary / denom}
					if name == "modal_ground_frf" {
						want[0], want[1] = -want[0], -want[1]
					}
					if e != nil || out[1] != [2]T{123, 456} {
						t.Fatalf("%s: %v %v", name, out, e)
					}
					for i, v := range out[0] {
						if math.Abs(float64(v)-want[i]) > 64*eps*math.Hypot(want[0], want[1]) {
							t.Fatalf("%s: got %v want %v", name, out[0], want)
						}
					}
				}
			}
		}
	}
	totalSpectrumStep[T](t, fs, eps)
	notConvergedPoints[T](t, fs)
}

// Given a constant ground acceleration and zero damping, compare the elementary step response.
func totalSpectrumStep[T dynamics.Float](t *testing.T, fs map[string][2]any, eps float64) {
	t.Helper()
	for _, fn := range fs["response_spectrum_total"] {
		period, dt, ground := T(1.7), T(0.013), T(0.8)
		ag := []T{ground, ground, ground, ground}
		out := make([][2]T, 2)
		out[1] = [2]T{123, 456}
		work := make([][3]T, len(ag)+1)
		work[len(ag)] = [3]T{123, 456, 789}
		e := as[func([]T, T, T, []T, [][3]T, [][2]T) error](fn)(ag, dt, 0, []T{period}, work, out)
		omega := 2 * math.Pi / float64(period)
		time := 3 * float64(dt)
		want := [2]float64{float64(ground) * math.Sin(omega*time) / omega, float64(ground) * (1 - math.Cos(omega*time))}
		if e != nil || out[1] != [2]T{123, 456} || work[len(ag)] != [3]T{123, 456, 789} {
			t.Fatalf("total spectrum buffers: %v %v", out, e)
		}
		for i, v := range out[0] {
			if math.Abs(float64(v)-want[i]) > 128*eps*float64(ground) {
				t.Fatalf("total spectrum: got %v want %v", out[0], want)
			}
		}
	}
}

// Given hardening of 1, the solver must report its typed sweep count.
func notConvergedPoints[T dynamics.Float](t *testing.T, fs map[string][2]any) {
	t.Helper()
	// Hardening=1 cannot reach a ductility of 1000; the solver must report its typed sweep count.
	for _, c := range []struct{ ag, mu T }{{0, 1}, {1, 1000}} {
		var previous error
		for j, fn := range fs["yield_strength_for_ductility"] {
			_, e := as[func(*dynamics.Sdof[T], T, T, T, []T, [][4]T) (T, error)](fn)(&dynamics.Sdof[T]{Omega: 3, Zeta: 0.05}, c.mu, 1, 0.01, []T{c.ag, c.ag, c.ag}, make([][4]T, 3))
			var detail *dynamics.NotConvergedError
			if !errors.Is(e, dynamics.ErrNotConverged) || !errors.As(e, &detail) || (c.ag == 0 && detail.Sweeps != 0) {
				t.Fatalf("NotConverged detail: %v", e)
			}
			if j == 1 && !deepEqual(previous, e) {
				t.Fatalf("NotConverged fields: %v / %v", previous, e)
			}
			previous = e
		}
	}
}

func TestExtensionIndependentPointsAndNotConverged(t *testing.T) {
	extensionIndependentPoints[float64](t, false)
	extensionIndependentPoints[float32](t, true)
}

// sameBits reports whether two result vectors hold the same IEEE bit patterns.
func sameBits[T dynamics.Float](x, y []T) bool {
	if len(x) != len(y) {
		return false
	}
	for i := range x {
		if math.Float64bits(float64(x[i])) != math.Float64bits(float64(y[i])) {
			return false
		}
	}
	return true
}

// maxAbs gives the largest magnitude of a result vector.
func maxAbs[T dynamics.Float](x []T) float64 {
	m := 0.0
	for _, v := range x {
		m = math.Max(m, math.Abs(float64(v)))
	}
	return m
}

// nearNative reports whether each Go value is within bound of the native value.
func nearNative[T dynamics.Float](x, y []T, bound float64) bool {
	if len(x) != len(y) {
		return false
	}
	for i := range x {
		if !(math.Abs(float64(x[i])-float64(y[i])) <= bound) {
			return false
		}
	}
	return true
}

// extensionRow compares the Go and native values of one row with each other and with the O/X bounds;
// it reports whether the two vectors hold equal bits.
func extensionRow[T dynamics.Float](t *testing.T, stem string, r []string, x, y []T, eps float64) bool {
	t.Helper()
	i := int(number(r[5]))
	o, bound := number(r[7]), number(r[9])*eps*number(r[8])
	// The cgo call runs the native library: compare every Go value with the native value.
	if !nearNative(x, y, bound+64*eps*maxAbs(y)) {
		t.Fatalf("%s %s: Go %v != native %v", stem, r[2], x, y)
	}
	for _, v := range []T{x[i], y[i]} {
		if math.Abs(float64(v)-o) > bound {
			t.Fatalf("%s %s index=%d got=%g oracle=%g bound=%g", stem, r[2], i, v, o, bound)
		}
		// Ductility X values are demands at the solved strength, not strength values.
		if r[10] != "-" && stem != "ductility" && math.Abs(float64(v)-number(r[10])) > bound+math.Abs(number(r[10])-o) {
			t.Fatalf("%s X bound", stem)
		}
	}
	return sameBits(x, y)
}
