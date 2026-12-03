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
	if single {
		return map[string][2]any{
			"NewSdof":                  {dynamics.NewSdof[float32], NewSdofF32},
			"SdofFromPeriod":           {dynamics.SdofFromPeriod[float32], SdofFromPeriodF32},
			"SdofFromMassStiffness":    {dynamics.SdofFromMassStiffness[float32], SdofFromMassStiffnessF32},
			"FreeResponse":             {dynamics.FreeResponse[float32], FreeResponseF32},
			"HarmonicResponse":         {dynamics.HarmonicResponse[float32], HarmonicResponseF32},
			"ResonancePeak":            {dynamics.ResonancePeak[float32], ResonancePeakF32},
			"StepResponse":             {dynamics.StepResponse[float32], StepResponseF32},
			"RectangularPulseResponse": {dynamics.RectangularPulseResponse[float32], RectangularPulseResponseF32},
			"RampStepResponse":         {dynamics.RampStepResponse[float32], RampStepResponseF32},
			"Newmark":                  {dynamics.Newmark[float32], NewmarkF32},
			"CentralDifference":        {dynamics.CentralDifference[float32], CentralDifferenceF32},
			"PiecewiseExact":           {dynamics.PiecewiseExact[float32], PiecewiseExactF32},
			"PiecewisePeak":            {dynamics.PiecewisePeak[float32], PiecewisePeakF32},
			"ResponseSpectrum":         {dynamics.ResponseSpectrum[float32], ResponseSpectrumF32},
			"RayleighCoefficients":     {dynamics.RayleighCoefficients[float32], RayleighCoefficientsF32},
			"RayleighRatio":            {dynamics.RayleighRatio[float32], RayleighRatioF32},
			"ZetaFromDecay":            {dynamics.ZetaFromDecay[float32], ZetaFromDecayF32},
			"ZetaFromHalfPower":        {dynamics.ZetaFromHalfPower[float32], ZetaFromHalfPowerF32},
			"Modes":                    {dynamics.Modes[float32], ModesF32},
			"Participation":            {dynamics.Participation[float32], ParticipationF32},
			"Srss":                     {dynamics.Srss[float32], SrssF32},
			"CqcCorrelation":           {dynamics.CqcCorrelation[float32], CqcCorrelationF32},
			"Cqc":                      {dynamics.Cqc[float32], CqcF32},
		}
	}
	return map[string][2]any{
		"NewSdof":                  {dynamics.NewSdof[float64], NewSdof},
		"SdofFromPeriod":           {dynamics.SdofFromPeriod[float64], SdofFromPeriod},
		"SdofFromMassStiffness":    {dynamics.SdofFromMassStiffness[float64], SdofFromMassStiffness},
		"FreeResponse":             {dynamics.FreeResponse[float64], FreeResponse},
		"HarmonicResponse":         {dynamics.HarmonicResponse[float64], HarmonicResponse},
		"ResonancePeak":            {dynamics.ResonancePeak[float64], ResonancePeak},
		"StepResponse":             {dynamics.StepResponse[float64], StepResponse},
		"RectangularPulseResponse": {dynamics.RectangularPulseResponse[float64], RectangularPulseResponse},
		"RampStepResponse":         {dynamics.RampStepResponse[float64], RampStepResponse},
		"Newmark":                  {dynamics.Newmark[float64], Newmark},
		"CentralDifference":        {dynamics.CentralDifference[float64], CentralDifference},
		"PiecewiseExact":           {dynamics.PiecewiseExact[float64], PiecewiseExact},
		"PiecewisePeak":            {dynamics.PiecewisePeak[float64], PiecewisePeak},
		"ResponseSpectrum":         {dynamics.ResponseSpectrum[float64], ResponseSpectrum},
		"RayleighCoefficients":     {dynamics.RayleighCoefficients[float64], RayleighCoefficients},
		"RayleighRatio":            {dynamics.RayleighRatio[float64], RayleighRatio},
		"ZetaFromDecay":            {dynamics.ZetaFromDecay[float64], ZetaFromDecay},
		"ZetaFromHalfPower":        {dynamics.ZetaFromHalfPower[float64], ZetaFromHalfPower},
		"Modes":                    {dynamics.Modes[float64], Modes},
		"Participation":            {dynamics.Participation[float64], Participation},
		"Srss":                     {dynamics.Srss[float64], Srss},
		"CqcCorrelation":           {dynamics.CqcCorrelation[float64], CqcCorrelation},
		"Cqc":                      {dynamics.Cqc[float64], Cqc},
	}
}

func records() map[string][]float64 {
	r := map[string][]float64{}
	for _, row := range must(fixture.Read("../../tests/fixtures/records.tsv")).Rows {
		r[row[0]] = must(fixture.Floats(row[1], ","))
	}
	return r
}

func rows(single bool) [][]string {
	name := "cases.tsv"
	if single {
		name = "cases_f32.tsv"
	}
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
	case func([]T, []T, int, []T, []T, []T) error:
		n := int(arg(0))
		size := n * n
		w, p := make([]T, n), make([]T, size)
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

func title(s string) string {
	p := strings.Split(s, "_")
	for i, v := range p {
		p[i] = strings.ToUpper(v[:1]) + v[1:]
	}
	return strings.Join(p, "")
}

func agreement[T dynamics.Float](t *testing.T, single bool) {
	t.Helper()
	fs := functions[T](single)
	rec := records()
	equal, total := 0, 0
	eps := 0x1p-52
	if single {
		eps = 0x1p-23
	}
	for _, r := range rows(single) {
		name := strings.ReplaceAll(title(r[0]), " ", "")
		if r[0] == "sdof" {
			name = "SdofFromPeriod"
			if r[1] == "mks" {
				name = "SdofFromMassStiffness"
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

func benchmark(b *testing.B, name string, cgo bool) {
	pair := functions[float64](false)[name]
	f := pair[0]
	if cgo {
		f = pair[1]
	}
	target := "step_response"
	if name == "FreeResponse" {
		target = "free_response"
	}
	for _, r := range rows(false) {
		if r[0] == target && r[6] == "-" {
			a := must(fixture.Floats(r[3], ","))
			s := &dynamics.Sdof[float64]{Omega: a[0], Zeta: a[1]}
			b.ResetTimer()
			for range b.N {
				var e error
				if name == "StepResponse" {
					_, e = f.(func(*dynamics.Sdof[float64], float64) ([2]float64, error))(s, a[2])
				} else {
					_, e = f.(func(*dynamics.Sdof[float64], float64, float64, float64) ([3]float64, error))(s, a[2], a[3], a[4])
				}
				if e != nil {
					b.Fatal(e)
				}
			}
			return
		}
	}
	b.Fatal(fmt.Sprint("missing benchmark fixture ", target))
}
func BenchmarkStepResponseGo(b *testing.B)  { benchmark(b, "StepResponse", false) }
func BenchmarkStepResponseCgo(b *testing.B) { benchmark(b, "StepResponse", true) }
func BenchmarkFreeResponseGo(b *testing.B)  { benchmark(b, "FreeResponse", false) }
func BenchmarkFreeResponseCgo(b *testing.B) { benchmark(b, "FreeResponse", true) }
