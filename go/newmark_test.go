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
