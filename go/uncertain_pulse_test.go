package dynamics

import (
	"errors"
	"math"
	"testing"
)

type plainPulse func(*Sdof[float64], float64, float64) ([2]float64, error)

var pulseKinds = []struct {
	plain plainPulse
	prop  func(v, s []float64, c [][]float64) (Propagated[float64], error)
}{
	{RectangularPulseResponse[float64], RectangularPulseResponsePropagate[float64]},
	{RampStepResponse[float64], RampStepResponsePropagate[float64]},
	{HalfSinePulseResponse[float64], HalfSinePulseResponsePropagate[float64]},
	{TriangularPulseResponse[float64], TriangularPulseResponsePropagate[float64]},
}

func plain4(t *testing.T, k int, x []float64) [2]float64 {
	t.Helper()
	sys, e := NewSdof(x[0], x[1])
	if e != nil {
		t.Fatal(e)
	}
	r, e := pulseKinds[k].plain(sys, x[2], x[3])
	if e != nil {
		t.Fatal(e)
	}
	return r
}

func shifted(x []float64, i int, h float64) []float64 {
	y := append([]float64{}, x...)
	y[i] += h
	return y
}

func TestUncertainPulseGradientsMatchDifferencesAndBits(t *testing.T) {
	for kind := range pulseKinds {
		for _, tt := range []float64{0.3, 0.7, 1.7} {
			x := []float64{6, 0.05, 1, tt}
			p, e := pulseKinds[kind].prop(x, make([]float64, 4), nil)
			if e != nil {
				t.Fatal(e)
			}
			plain := plain4(t, kind, x)
			for out := range 2 {
				if math.Float64bits(p.Outputs[out].Value) != math.Float64bits(plain[out]) || p.Outputs[out].StdDev != 0 {
					t.Errorf("kind %d t %v out %d: bits or std_dev", kind, tt, out)
				}
				for i := range 4 {
					h := 1e-6 * math.Max(x[i], 1)
					fd := (plain4(t, kind, shifted(x, i, h))[out] - plain4(t, kind, shifted(x, i, -h))[out]) / (2 * h)
					if g := p.Gradients[out][i]; math.Abs(g-fd) > 1e-6*(1+math.Abs(fd)) {
						t.Errorf("kind %d t %v out %d input %d: %v vs %v", kind, tt, out, i, g, fd)
					}
				}
			}
		}
	}
}

func TestUncertainFreeAndStepGradientsMatchDifferences(t *testing.T) {
	for _, c := range [][2]float64{{0.05, 0.01}, {0.05, 2}, {2, 2}} {
		x := []float64{6, c[0], 1, 0.5, c[1]}
		p, e := FreeResponsePropagate(x, make([]float64, 5), nil)
		if e != nil {
			t.Fatal(e)
		}
		for out := range 3 {
			f := func(y []float64) float64 {
				sys, e := NewSdof(y[0], y[1])
				if e != nil {
					t.Fatal(e)
				}
				r, e := FreeResponse(sys, y[2], y[3], y[4])
				if e != nil {
					t.Fatal(e)
				}
				return r[out]
			}
			for i := range 5 {
				fd := (f(shifted(x, i, 1e-6)) - f(shifted(x, i, -1e-6))) / 2e-6
				if g := p.Gradients[out][i]; math.Abs(g-fd) > 1e-5*(1+math.Abs(fd)) {
					t.Errorf("free %v out %d input %d: %v vs %v", c, out, i, g, fd)
				}
			}
		}
	}
	x := []float64{6, 0.05, 0.9}
	p, e := StepResponsePropagate(x, make([]float64, 3), nil)
	if e != nil {
		t.Fatal(e)
	}
	f := func(y []float64) float64 {
		sys, e := NewSdof(y[0], y[1])
		if e != nil {
			t.Fatal(e)
		}
		r, e := StepResponse(sys, y[2])
		if e != nil {
			t.Fatal(e)
		}
		return r[1]
	}
	for i := range 3 {
		if fd := (f(shifted(x, i, 1e-6)) - f(shifted(x, i, -1e-6))) / 2e-6; math.Abs(p.Gradients[1][i]-fd) > 1e-6*(1+math.Abs(fd)) {
			t.Errorf("step %d", i)
		}
	}
}

// testRng is a fixed-seed xorshift generator with a normal deviate (Box-Muller).
type testRng uint64

func (r *testRng) uniform() float64 {
	*r ^= *r << 13
	*r ^= *r >> 7
	*r ^= *r << 17
	return (float64(uint32(*r>>32)) + 0.5) / 4294967296
}

func (r *testRng) normal() float64 {
	a, b := r.uniform(), r.uniform()
	return math.Sqrt(-2*math.Log(a)) * math.Cos(2*math.Pi*b)
}

func TestUncertainCornerIsNotBelowMonteCarlo(t *testing.T) {
	sd := []float64{0, 0, 0.02, 0.02}
	for kind := range pulseKinds {
		x := []float64{6, 0.05, 1, 1}
		p, e := pulseKinds[kind].prop(x, sd, nil)
		if e != nil {
			t.Fatal(e)
		}
		rng := testRng(0x9e3779b97f4a7c15)
		const n = 4000
		var sums [2][2]float64
		for range n {
			y := append([]float64{}, x...)
			for i := 2; i < 4; i++ {
				y[i] += sd[i] * rng.normal()
			}
			f := plain4(t, kind, y)
			for k := range 2 {
				sums[k][0] += f[k]
				sums[k][1] += f[k] * f[k]
			}
		}
		for k := range 2 {
			mean := sums[k][0] / n
			mc := math.Sqrt(math.Max(sums[k][1]/n-mean*mean, 0))
			o := p.Outputs[k]
			if o.Err != nil || o.StdDev < 0.97*mc || o.Warning == nil || o.Warning.Kind != NearLimit {
				t.Errorf("kind %d out %d: %v vs mc %v", kind, k, o, mc)
			}
		}
	}
}

func TestUncertainPulseNearLimitAndPoles(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	r, e := StepResponseU(m(6, 0.1), m(0.05, 0.03), m(0.5, 0.01))
	if e != nil || warnInput(r.U) != "zeta" {
		t.Fatalf("%v %v", r, e)
	}
	r, e = StepResponseU(m(6, 0.1), m(0.05, 0.001), m(0.5, 0.3))
	if e != nil || warnInput(r.U) != "t" {
		t.Fatalf("%v %v", r, e)
	}
	r, e = RampStepResponseU(m(6, 0.1), m(0.05, 0.001), m(0.1, 0.06), m(0.05, 0.001))
	if e != nil || warnInput(r.U) != "tr" {
		t.Fatalf("%v %v", r, e)
	}
	r, e = RectangularPulseResponseU(m(6, 4), m(0.05, 0.001), m(1, 0), m(0.5, 0))
	if e != nil || warnInput(r.V) != "omega" {
		t.Fatalf("%v %v", r, e)
	}
	f, e := FreeResponseU(m(6, 0.1), m(0.05, 0.03), m(1, 0), m(0, 0), m(0.5, 0))
	if e != nil || f.A.Warning == nil {
		t.Fatalf("%v %v", f, e)
	}
	if _, e := HalfSinePulseResponseU(m(6, 0.1), m(0.05, 0.001), m(1, 0.01), m(0.4, 0.01)); e != nil {
		t.Fatal(e)
	}
	if _, e := TriangularPulseResponseU(m(6, 0.1), m(0.05, 0.001), m(1, 0.01), m(0.4, 0.01)); e != nil {
		t.Fatal(e)
	}
	var bc *BadCorrelationError
	row := []float64{1, 0.5, 0, 0}
	if _, e := RectangularPulseResponsePropagate([]float64{6, 0.05, 1, 0.5}, make([]float64, 4), [][]float64{row, row, row, row}); !errors.As(e, &bc) {
		t.Fatalf("%v", e)
	}
	var un *UnavailableError
	if _, e := HalfSinePulseResponseU(m(6, 0.1), m(0, 0.01), m(math.Pi/6, 0.01), m(0.1, 0)); !errors.As(e, &un) {
		t.Fatalf("%v", e)
	}
}
