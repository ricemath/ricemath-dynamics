package dynamics

import (
	"errors"
	"math"
	"testing"
)

func modeCase[T Float](c *replayCase[T]) ([]T, error) {
	n := c.count(0)
	a := c.args(1)
	size := n * n
	var k, m []T
	if len(a) >= size {
		k = a[:size]
	}
	if len(a) >= 2*size {
		m = a[size : 2*size]
	}
	values, phi := make([]T, n, n+size), make([]T, size)
	work := make([]T, ModesWorkLen(n)-selectValue(1, 0, c.short()))
	e := Modes(k, m, n, values, phi, work)
	if e == nil && c.fields[2] == "shear3" && !is32[T]() {
		for j := 0; j < n; j++ {
			for l := 0; l < n; l++ {
				product := func(matrix []T) float64 {
					sum := 0.0
					for r := 0; r < n; r++ {
						for s := 0; s < n; s++ {
							sum += float64(phi[j*n+r]) * float64(matrix[r*n+s]) * float64(phi[l*n+s])
						}
					}
					return sum
				}
				d := selectValue(1.0, 0.0, j == l)
				demand(math.Abs(product(m)-d) < 1e-10, "mass orthogonality")
				demand(math.Abs(product(k)-d*float64(values[j])) < 1e-10*math.Abs(float64(values[j])), "stiffness orthogonality")
			}
		}
	}
	return append(values, phi...), e
}

func TestModesReplayAndShearBuildingIdentities(t *testing.T) {
	a := replay[float64](t.Errorf, "modes", "-", modeCase[float64])
	b := replay[float32](t.Errorf, "modes", "-", modeCase[float32])
	for _, r := range []replayReport{a, b} {
		t.Logf("Modes: %+v", r)
		require(t, r.rows == 66 && r.errorRows == 3, r)
	}
}

func TestModesWorkLenDiagonalSortedAndEqualModesKeepOrder(t *testing.T) {
	k := []float64{12, 0, 0, 0, 2, 0, 0, 0, 6}
	m := []float64{2, 0, 0, 0, 1, 0, 0, 0, 3}
	w, p, work := make([]float64, 3), make([]float64, 9), make([]float64, 27)
	require(t, Modes(k, m, 3, w, p, work) == nil, "modes")
	for i, want := range []float64{2, 2, 6} {
		require(t, math.Abs(w[i]-want) < 1e-14, w)
	}
	require(t, p[1] > 0 && p[5] > 0 && p[6] > 0, p)
	require(t, ModesWorkLen(3) == 27 && ModesWorkLen(0) == 0, "work length")
}

func TestModesInputErrorsAndIndefiniteMass(t *testing.T) {
	v, p, w := make([]float64, 2), make([]float64, 4), make([]float64, 12)
	id := []float64{1, 0, 0, 1}
	namedError(t, Modes[float64](nil, nil, 0, nil, nil, nil), "n")
	namedError(t, Modes[float64](nil, nil, -1, nil, nil, nil), "n")
	namedError(t, Modes[float64](nil, nil, int(^uint(0)>>1), nil, nil, nil), "n")
	var e *NotPositiveDefiniteError
	err := Modes(id, []float64{1, 2, 2, 1}, 2, v, p, w)
	require(t, errors.As(err, &e) && e.Column == 1, err)
	namedError(t, Modes(id, id, 2, v, p, w[:11]), "work")
}

func TestModesValidationOrderAndScalarOutputTails(t *testing.T) {
	values, phi, work := []float64{0, 17}, []float64{0, 19}, make([]float64, 4)
	cases := []struct {
		k, m                 []float64
		out, shapes, scratch int
		name                 string
	}{
		{nil, nil, 0, 0, 0, "k"},
		{[]float64{math.NaN()}, nil, 0, 0, 0, "k"},
		{[]float64{1}, nil, 0, 0, 0, "m"},
		{[]float64{1}, []float64{math.Inf(1)}, 0, 0, 0, "m"},
		{[]float64{1}, []float64{1}, 0, 0, 0, "omega2"},
		{[]float64{1}, []float64{1}, 1, 0, 0, "phi"},
		{[]float64{1}, []float64{1}, 1, 1, 0, "work"},
	}
	for _, c := range cases {
		namedError(t, Modes(c.k, c.m, 1, values[:c.out], phi[:c.shapes], work[:c.scratch]), c.name)
		require(t, values[0] == 0 && phi[0] == 0, "validation writes")
	}
	require(t, Modes([]float64{8}, []float64{2}, 1, values, phi, work) == nil, "scalar")
	require(t, math.Abs(values[0]-4) < 1e-14 && math.Abs(phi[0]-1/math.Sqrt(2)) < 1e-14, values, phi)
	require(t, values[1] == 17 && phi[1] == 19 && work[3] == 0, "tails")
}
