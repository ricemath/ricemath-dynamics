package dynamics

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

func newmarkCase[T Float](c *replayCase[T]) ([]T, error) {
	s, err := NewSdof(c.arg(0), c.arg(1))
	if err != nil {
		return nil, err
	}
	n := c.count(7)
	out := make([][3]T, n-selectValue(1, 0, c.short()))
	err = Newmark(s, c.arg(2), c.arg(3), c.arg(4), c.record(n), [2]T{c.arg(5), c.arg(6)}, out)
	flat := make([]T, 0, 3*len(out))
	for _, row := range out {
		flat = append(flat, row[:]...)
	}
	return flat, err
}

func TestNewmarkReplayAverageAndLinear(t *testing.T) {
	for i, method := range []string{"average", "linear"} {
		for _, r := range []replayReport{replay[float64](t.Errorf, "newmark", method, newmarkCase[float64]), replay[float32](t.Errorf, "newmark", method, newmarkCase[float32])} {
			t.Logf("%s: %+v", method, r)
			require(t, r.rows == []int{132, 108}[i] && r.errorRows == []int{6, 0}[i], r)
		}
	}
}

func mdofCompute[T Float](a []T) ([]T, error) {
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
	err := NewmarkMdof(MdofMatrices[T]{m, c, k}, n, a[1], p, [2][]T{u, v}, work, out)
	for _, x := range work[min(len(work), NewmarkMdofWorkLen(n)):] {
		demand(x == 1, "work tail")
	}
	for i, x := range out {
		demand((err == nil && i < 3*len(p)) || x == 1, "output preservation")
	}
	if err == nil {
		mdofEnergy(m, c, k, p, out, n)
	}
	return out, err
}

func mdofEnergy[T Float](m, c, k, p, out []T, n int) {
	for _, x := range append(append([]T{}, c...), p...) {
		if x != 0 {
			return
		}
	}
	energy := func(row []T) T {
		sum := T(0)
		for i := range n * n {
			sum += T(k[i]*row[i/n]*row[i%n]) + T(m[i]*row[n+i/n]*row[n+i%n])
		}
		return sum
	}
	initial := energy(out)
	for i := 0; i < 3*len(p); i += 3 * n {
		demand(math.Abs(float64(energy(out[i:])-initial)) <= 16384*float64(epsilon[T]()*initial), "MDOF energy")
	}
}

func bilinearCompute[T Float](a []T, short bool) ([]T, error) {
	s, err := NewSdof(a[0], a[1])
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

func newmarkDataReplay[T Float](t *testing.T, name string) {
	t.Helper()
	suffix := selectValue("_f32.tsv", ".tsv", is32[T]())
	table := must(fixture.Read("../tests/data/" + name + suffix))
	report := replayReport{}
	for _, f := range table.Rows {
		a := convert[T](must(fixture.Floats(f[3], ",")))
		var out []T
		var err error
		if name == "elastoplastic" {
			out, err = bilinearCompute(a, f[2] == "short_out")
		} else {
			out, err = mdofCompute(a)
		}
		report.rows++
		if f[6] != "-" {
			report.errorRows++
			var pivot *NotPositiveDefiniteError
			ok := errorMatches(f[6], err)
			if strings.HasPrefix(f[6], "NotPositiveDefinite:") {
				ok = errors.As(err, &pivot) && pivot.Column == int(number(strings.TrimPrefix(f[6], "NotPositiveDefinite:")))
			}
			require(t, ok, f[2]+": "+f[6])
			continue
		}
		require(t, err == nil, err)
		y, o, scale, k := float64(out[int(number(f[5]))]), number(f[7]), number(f[8]), number(f[9])
		bound := k * float64(epsilon[T]()) * scale
		report.worst = math.Max(report.worst, math.Abs(y-o)/(float64(epsilon[T]())*scale))
		require(t, k >= 16 && math.Trunc(math.Log2(k)) == math.Log2(k) && scale > 0, "fixture bounds")
		require(t, math.Abs(y-o) <= bound, []any{f[2], f[5], y, o, bound})
		if f[10] != "-" {
			report.xRows++
			x := number(f[10])
			extra := math.Abs(x - o)
			if name == "newmark_mdof" {
				extra = .001 * scale
			} else {
				require(t, extra <= .1*scale, "route X distance")
			}
			require(t, math.Abs(y-x) <= bound+extra, []any{f[2], y, x, bound})
		}
	}
	want := selectValue(514, 557, name == "elastoplastic")
	require(t, report.rows == want, report)
	if name == "elastoplastic" {
		require(t, report.errorRows == 10 && report.xRows > 400, report)
	}
	t.Logf("%s f32=%v: %+v", name, is32[T](), report)
}

func TestNewmarkBilinearAndMdofOracleRowsAndErrors(t *testing.T) {
	for _, name := range []string{"elastoplastic", "newmark_mdof"} {
		newmarkDataReplay[float64](t, name)
		newmarkDataReplay[float32](t, name)
	}
}

func TestNewmarkMdofWorkLen(t *testing.T) {
	maxInt := int(^uint(0) >> 1)
	for _, c := range [][2]int{{0, 0}, {1, 4}, {2, 12}, {-1, maxInt}, {maxInt, maxInt}, {maxInt / 2, maxInt}} {
		require(t, NewmarkMdofWorkLen(c[0]) == c[1], c)
	}
}

func TestNewmarkAverageAccelerationConservesUndampedEnergy(t *testing.T) {
	omega := 2 * math.Pi
	sys := must(NewSdof(omega, 0))
	out := make([][3]float64, 1001)
	require(t, Newmark(sys, .5, .25, .01, make([]float64, len(out)), [2]float64{1, 0}, out) == nil, "newmark")
	initial := omega * omega / 2
	for _, r := range out {
		energy := .5*r[1]*r[1] + .5*omega*omega*r[0]*r[0]
		require(t, math.Abs(energy-initial) <= 1e-12*initial, energy)
	}
}

func TestNewmarkDisplacementErrorIsSecondOrder(t *testing.T) {
	sys := must(NewSdof(3.0, .05))
	exact := must(FreeResponse(sys, 1, 0, 1))[0]
	for _, beta := range []float64{.25, 1.0 / 6} {
		errorAt := func(dt float64, n int) float64 {
			out := make([][3]float64, n)
			require(t, Newmark(sys, .5, beta, dt, make([]float64, n), [2]float64{1, 0}, out) == nil, "newmark")
			return math.Abs(out[n-1][0] - exact)
		}
		ratio := errorAt(.02, 51) / errorAt(.01, 101)
		require(t, ratio >= 3.5 && ratio <= 4.5, ratio)
	}
}

func TestNewmarkInvalidInputsAreCheckedBeforeOutputIsWritten(t *testing.T) {
	sys := must(NewSdof(2.0, .1))
	cases := []struct {
		gamma, beta, dt float64
		p               []float64
		init            [2]float64
		size            int
		name            string
	}{
		{.5, .25, .01, nil, [2]float64{}, 1, "p"},
		{.5, .25, .01, []float64{0}, [2]float64{}, 0, "out"},
		{.5, 0, .01, []float64{0}, [2]float64{}, 1, "beta"},
		{math.NaN(), 0, 0, nil, [2]float64{math.NaN(), math.NaN()}, 0, "gamma"},
		{.5, math.Inf(1), 0, nil, [2]float64{}, 0, "beta"},
		{.5, .25, -.01, []float64{0}, [2]float64{}, 1, "dt"},
		{.5, .25, .01, []float64{0, math.NaN()}, [2]float64{}, 2, "p"},
		{.5, .25, .01, []float64{0}, [2]float64{math.Inf(1), 0}, 1, "u0"},
		{.5, .25, .01, []float64{0}, [2]float64{0, math.NaN()}, 1, "v0"},
	}
	for _, c := range cases {
		out := make([][3]float64, c.size)
		for i := range out {
			out[i] = [3]float64{123, 123, 123}
		}
		namedError(t, Newmark(sys, c.gamma, c.beta, c.dt, c.p, c.init, out), c.name)
		for _, r := range out {
			require(t, r == [3]float64{123, 123, 123}, r)
		}
	}
}

func TestNewmarkOneSampleInitializesStateAndPreservesOutputTail(t *testing.T) {
	sys := must(NewSdof(2.0, .25))
	out := [][3]float64{{99, 99, 99}, {99, 99, 99}}
	require(t, Newmark(sys, .5, .25, .01, []float64{7}, [2]float64{1, 2}, out) == nil, "newmark")
	require(t, out[0] == [3]float64{1, 2, 1} && out[1] == [3]float64{99, 99, 99}, out)
	bilinear := [][4]float32{{99, 99, 99, 99}, {99, 99, 99, 99}}
	require(t, NewmarkBilinear(must(NewSdof[float32](2, .25)), 1, 0, .01, []float32{7}, bilinear) == nil, "bilinear")
	require(t, bilinear[0] == [4]float32{0, 0, 7, 0} && bilinear[1] == [4]float32{99, 99, 99, 99}, bilinear)
}

func TestNewmarkBilinearElasticLimitsMatchLinearNewmark(t *testing.T) {
	sys := must(NewSdof(3.0, .05))
	p := make([]float64, 301)
	for i := range p {
		p[i] = math.Sin(float64(i) * .07)
	}
	linear := make([][3]float64, len(p))
	require(t, Newmark(sys, .5, .25, .01, p, [2]float64{}, linear) == nil, "newmark")
	for _, pair := range [][2]float64{{100, 0}, {.01, 1}} {
		out := make([][4]float64, len(p))
		require(t, NewmarkBilinear(sys, pair[0], pair[1], .01, p, out) == nil, "bilinear")
		for i, row := range out {
			for j, want := range linear[i] {
				require(t, math.Abs(row[j]-want) < 1e-9, []float64{row[j], want})
			}
		}
	}
}

func newmarkYieldBranches[T Float](t *testing.T) {
	t.Helper()
	sys := must(NewSdof[T](2, 0))
	for _, sign := range []float64{-1, 1} {
		for _, c := range [][3]float64{{2, .25, 1}, {4, 7.0 / 12, 5.0 / 3}} {
			out := make([][4]T, 2)
			require(t, NewmarkBilinear(sys, 1, .5, 1, []T{0, T(sign * c[0])}, out) == nil, "bilinear")
			for i, want := range []float64{c[1], 2 * c[1], 4 * c[1], c[2]} {
				require(t, math.Abs(float64(out[1][i])-sign*want) <= 8*float64(epsilon[T]()), out)
			}
		}
	}
}

func TestNewmarkBilinearExactYieldTieAndSignedBranchSolutions(t *testing.T) {
	newmarkYieldBranches[float64](t)
	newmarkYieldBranches[float32](t)
}

func TestNewmarkBilinearReversedCyclesDissipateAndObeyEquilibrium(t *testing.T) {
	sys := must(NewSdof(3.0, .05))
	p := make([]float64, 2001)
	for i := range p {
		p[i] = 2 * math.Sin(float64(i)*.025)
	}
	for _, h := range []float64{0, .05, .5} {
		out := make([][4]float64, len(p))
		require(t, NewmarkBilinear(sys, .12, h, .01, p, out) == nil, "bilinear")
		work, previousPlastic, dissipation := 0.0, 0.0, 0.0
		for i, r := range out {
			u, v, a, fs := r[0], r[1], r[2], r[3]
			require(t, math.Abs(a+.3*v+fs-p[i]) < 1e-8, r)
			q := (fs - h*9*u) / (1 - h)
			require(t, math.Abs(q) <= .12+1e-12, q)
			plastic := u - q/9
			increment := (1 - h) * q * (plastic - previousPlastic)
			require(t, increment >= -1e-12, increment)
			dissipation += increment
			previousPlastic = plastic
			if i > 0 {
				prev := out[i-1]
				require(t, math.Abs(u-prev[0]-.005*(v+prev[1])) < 1e-10, r)
				require(t, math.Abs(v-prev[1]-.005*(a+prev[2])) < 1e-10, r)
				work += (fs + prev[3]) / 2 * (u - prev[0])
			}
		}
		require(t, dissipation > .01 && work >= 0, []float64{dissipation, work})
	}
}

func newmarkScalarCase(c *replayCase[float64]) ([]float64, error) {
	scalar, err := newmarkCase(c)
	if err != nil {
		return nil, err
	}
	sys := must(NewSdof(c.arg(0), c.arg(1)))
	p := c.record(c.count(7))
	out := make([]float64, 3*len(p))
	matrices := MdofMatrices[float64]{[]float64{1}, []float64{2 * sys.Zeta * sys.Omega}, []float64{sys.Omega * sys.Omega}}
	err = NewmarkMdof(matrices, 1, c.arg(4), p, [2][]float64{{c.arg(5)}, {c.arg(6)}}, make([]float64, 4), out)
	if err != nil {
		return nil, err
	}
	for i, x := range out {
		demand(math.Abs(x-scalar[i]) < 1e-7*(1+math.Abs(scalar[i])), "scalar equivalence")
	}
	return scalar, nil
}

func TestNewmarkMdofScalarEquivalence(t *testing.T) {
	report := replay[float64](t.Errorf, "newmark", "average", newmarkScalarCase)
	require(t, report.rows == 132 && report.errorRows == 6, report)
	t.Logf("scalar equivalence: %+v", report)
}
