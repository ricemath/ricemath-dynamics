package dynamics

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

type pulseFn[T Float] func(*Sdof[T], T, T) ([2]T, error)

// pulseCase adapts a pulse function; the time arguments start at index first.
func pulseCase[T Float](first int, f pulseFn[T]) func(*replayCase[T]) ([]T, error) {
	return func(c *replayCase[T]) ([]T, error) {
		s, e := NewSdof(c.arg(0), c.arg(1))
		if e != nil {
			return nil, e
		}
		td := selectValue(c.arg(first), 0, first == 3)
		v, e := f(s, td, c.arg(first+selectValue(-1, 0, first == 3)+1-selectValue(0, 1, first == 3)))
		return v[:], e
	}
}

func replayPulses[T Float](t *testing.T) {
	t.Helper()
	rows := []struct {
		name         string
		fn           func(*replayCase[T]) ([]T, error)
		rows, errors int
	}{
		{"step_response", pulseCase(2, func(s *Sdof[T], _ T, x T) ([2]T, error) { return StepResponse(s, x) }), 49, 1},
		{"rectangular_pulse_response", pulseCase(3, RectangularPulseResponse[T]), 97, 1},
		{"ramp_step_response", pulseCase(3, RampStepResponse[T]), 97, 1},
	}
	for _, r := range rows {
		got := replay[T](t.Errorf, r.name, "-", r.fn)
		t.Logf("%s: %+v", r.name, got)
		require(t, got.rows == r.rows && got.errorRows == r.errors, got)
	}
}

func TestPulseResponseRows(t *testing.T) { replayPulses[float64](t); replayPulses[float32](t) }

// dataRows reads a table of tests/data and checks its columns.
func dataRows[T Float](t *testing.T, name, columns string) [][]string {
	t.Helper()
	table := must(fixture.Read("../tests/data/" + name + selectValue("_f32", "", is32[T]()) + ".tsv"))
	require(t, strings.Join(table.Columns, ",") == columns, table.Columns)
	return table.Rows
}

func withinBound[T Float](got T, o, scale, k float64) bool {
	return math.Abs(float64(got)-o) <= k*float64(epsilon[T]())*scale
}

func shapesReplay[T Float](t *testing.T) {
	t.Helper()
	fns := map[string]pulseFn[T]{"half_sine_pulse_response": HalfSinePulseResponse[T], "triangular_pulse_response": TriangularPulseResponse[T]}
	rows, errs := 0, 0
	for _, r := range dataRows[T](t, "pulse_shapes", "function,method,case,args,error,ou,ov,scale,k,s,x") {
		a := convert[T](must(fixture.Floats(r[3], ",")))
		rows++
		s, e := NewSdof(a[0], a[1])
		var got [2]T
		if e == nil {
			got, e = fns[r[0]](s, a[2], a[3])
		}
		if r[4] != "-" {
			errs++
			require(t, errorMatches(r[4], e), r, e)
			continue
		}
		scale, k := number(r[7]), number(r[8])
		require(t, e == nil && k >= 16 && math.Log2(k) == math.Floor(math.Log2(k)) && scale > 0, r, e)
		require(t, withinBound(got[0], number(r[5]), scale, k) && withinBound(got[1], number(r[6]), scale, k), r, got)
		require(t, number(r[9]) < 1e-20 && number(r[10]) < 1e-9, "routes S and X", r)
	}
	t.Logf("pulse_shapes: %d rows, %d error rows", rows, errs)
	require(t, rows == 56 && errs >= 8, rows, errs)
}

func TestPulseShapesOracleRows(t *testing.T) {
	shapesReplay[float64](t)
	shapesReplay[float32](t)
	records := piecewiseRecords[float64]()
	require(t, len(records) == 4 && len(records["quake"]) == 600 && len(records["sine"]) == 300 && len(records["zero"]) == 401 && len(records["unit"]) == 201, len(records))
	t.Logf("records.tsv: %d rows", len(records))
}

func restStates[T Float](t *testing.T) {
	for _, z := range []T{0, 0.05, 1, 2} {
		s := must(NewSdof[T](2, z))
		for _, fn := range []pulseFn[T]{RectangularPulseResponse[T], RampStepResponse[T], HalfSinePulseResponse[T], TriangularPulseResponse[T]} {
			require(t, must(fn(s, 0.5, 0)) == [2]T{}, z)
		}
		require(t, must(StepResponse(s, 0)) == [2]T{}, z)
	}
}

func TestAllResponsesStartFromRest(t *testing.T) { restStates[float64](t); restStates[float32](t) }

func TestUndampedStepPeaksAtTwiceStaticDeflection(t *testing.T) {
	s := must(NewSdof(3.0, 0))
	at := math.Pi / s.Omega
	p := must(StepResponse(s, at))
	require(t, math.Abs(p[0]-2) < 1e-14 && math.Abs(p[1]) < 1e-14, p)
	for _, off := range []float64{-0.01, 0.01} {
		require(t, must(StepResponse(s, at+off))[0] < p[0], off)
	}
}

func TestLongPulseEqualsStepAndShortRampApproachesStep(t *testing.T) {
	for _, z := range []float64{0, 0.05, 1, 2} {
		s := must(NewSdof(2.0, z))
		step := must(StepResponse(s, 1.7))
		require(t, must(RectangularPulseResponse(s, 1e6, 1.7)) == step, z)
		ramp := must(RampStepResponse(s, 1e-6*2*math.Pi/s.Omega, 1.7))
		require(t, math.Abs(ramp[0]-step[0]) < 1e-5 && math.Abs(ramp[1]-step[1]) < 1e-5, z, ramp, step)
	}
}

func pulseInputErrors[T Float](t *testing.T) {
	s := must(NewSdof[T](2, 0.5))
	bad := []T{-1, 0, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}
	for _, b := range bad {
		_, e := RectangularPulseResponse(s, b, -1)
		namedError(t, e, "td")
		_, e = RampStepResponse(s, b, -1)
		namedError(t, e, "tr")
		_, e = HalfSinePulseResponse(s, b, -1)
		namedError(t, e, "td")
		_, e = TriangularPulseResponse(s, b, -1)
		namedError(t, e, "td")
	}
	for _, b := range bad[:1] {
		_, e := StepResponse(s, b)
		namedError(t, e, "t")
	}
	for _, b := range append([]T{-1}, bad[2:]...) {
		_, e := StepResponse(s, b)
		namedError(t, e, "t")
		for _, fn := range []pulseFn[T]{RectangularPulseResponse[T], RampStepResponse[T], HalfSinePulseResponse[T], TriangularPulseResponse[T]} {
			_, e = fn(s, 1, b)
			namedError(t, e, "t")
		}
	}
}

func TestPulseInputsAreCheckedInArgumentOrder(t *testing.T) {
	pulseInputErrors[float64](t)
	pulseInputErrors[float32](t)
}

func TestPulseShapeProperties(t *testing.T) {
	near := func(x, y float64) bool { return math.Abs(x-y) <= 1e-9*(1+math.Abs(y)) }
	for _, z := range []float64{0, 0.05, 1, 2} {
		s := must(NewSdof(3.0, z))
		for _, td := range []float64{0.2, 1, math.Pi / 3, 3} {
			for _, f := range []pulseFn[float64]{HalfSinePulseResponse[float64], TriangularPulseResponse[float64]} {
				a, b := must(f(s, td, td)), must(f(s, td, td*(1+1e-12)))
				require(t, must(f(s, td, 0)) == [2]float64{} && near(a[0], b[0]) && near(a[1], b[1]), z, td)
				if z == 0 {
					e := func(t float64) float64 { p := must(f(s, td, t)); return p[1]*p[1] + 9*p[0]*p[0] }
					require(t, near(e(td*1.5), e(td*4)), z, td)
				}
			}
			for _, at := range []float64{0, 0.3 * td, 0.5 * td} {
				require(t, must(TriangularPulseResponse(s, td, at)) == must(RampStepResponse(s, 0.5*td, at)), z, td, at)
			}
		}
	}
}
