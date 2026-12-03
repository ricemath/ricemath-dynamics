package dynamics

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

func namedError(t *testing.T, e error, name string) {
	t.Helper()
	var v *InvalidInputError
	if !errors.As(e, &v) || v.Name != name {
		t.Fatalf("want InvalidInput:%s, got %v", name, e)
	}
}

func dampingReplay[T Float](t *testing.T) {
	t.Helper()
	functions := []struct {
		name          string
		rows, errs, x int
		f             func(*replayCase[T]) ([]T, error)
	}{
		{"rayleigh_coefficients", 14, 4, 10, func(c *replayCase[T]) ([]T, error) {
			v, e := RayleighCoefficients(c.arg(0), c.arg(1), c.arg(2), c.arg(3))
			return v[:], e
		}},
		{"rayleigh_ratio", 4, 1, 3, func(c *replayCase[T]) ([]T, error) {
			v, e := RayleighRatio(c.arg(0), c.arg(1), c.arg(2))
			return []T{v}, e
		}},
		{"zeta_from_decay", 8, 3, 5, func(c *replayCase[T]) ([]T, error) {
			count := c.count(2)
			if int64(count) > math.MaxUint32 {
				count = 0
			}
			v, e := ZetaFromDecay(c.arg(0), c.arg(1), uint32(count))
			return []T{v}, e
		}},
		{"zeta_from_half_power", 7, 3, 4, func(c *replayCase[T]) ([]T, error) { v, e := ZetaFromHalfPower(c.arg(0), c.arg(1)); return []T{v}, e }},
	}
	for _, f := range functions {
		r := replay[T](t.Errorf, f.name, "-", f.f)
		t.Logf("%s: %+v", f.name, r)
		require(t, r.rows == f.rows && r.errorRows == f.errs && r.xRows == f.x, r)
	}
}

func TestRayleighCoefficientsRayleighRatioDecayHalfPowerReplay(t *testing.T) {
	dampingReplay[float64](t)
	dampingReplay[float32](t)
}

func TestRayleighCoefficientsMatchesBothModes(t *testing.T) {
	wi, wj := 2*math.Pi, 6*math.Pi
	for _, a := range [][4]float64{{wi, wj, 0.05, 0.03}, {wj, wi, 0.03, 0.05}} {
		v := must(RayleighCoefficients(a[0], a[1], a[2], a[3]))
		require(t, math.Abs(must(RayleighRatio(v[0], v[1], a[0]))-a[2]) < 1e-15, v)
		require(t, math.Abs(must(RayleighRatio(v[0], v[1], a[1]))-a[3]) < 1e-15, v)
	}
	require(t, must(RayleighCoefficients(wi, wj, 0.0, 0.0)) == [2]float64{}, "zero damping")
}

func TestRayleighRatioDecayRecoversFreeResponseDamping(t *testing.T) {
	s := must(NewSdof(3.0, 0.05))
	period := 2 * math.Pi / (s.Omega * math.Sqrt(1-s.Zeta*s.Zeta))
	first := must(FreeResponse(s, 1, 0, 0))[0]
	for _, cycles := range []uint32{1, 3} {
		last := must(FreeResponse(s, 1, 0, period*float64(cycles)))[0]
		require(t, math.Abs(must(ZetaFromDecay(first, last, cycles))-s.Zeta) < 1e-13, last)
	}
	require(t, must(ZetaFromDecay(1.0, 1.0, 1)) == 0, "constant amplitude")
}

func TestRayleighRatioHalfPowerRecoversExactDamping(t *testing.T) {
	z := 0.1
	center := 1 - 2*z*z
	width := 2 * z * math.Sqrt(1-z*z)
	for _, scale := range []float64{1, 17} {
		got := must(ZetaFromHalfPower(math.Sqrt(center-width)*scale, math.Sqrt(center+width)*scale))
		require(t, math.Abs(got-z) < 1e-14, got)
	}
}

func TestRayleighCoefficientsInputErrorsAndArgumentOrder(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, -1} {
		_, e := RayleighCoefficients(bad, 2, 0.1, 0.1)
		namedError(t, e, "omega_i")
		_, e = RayleighCoefficients(1, bad, 0.1, 0.1)
		namedError(t, e, "omega_j")
		_, e = RayleighRatio(0.1, 0.1, bad)
		namedError(t, e, "omega")
		_, e = ZetaFromDecay(bad, 0.5, 1)
		namedError(t, e, "u_first")
		_, e = ZetaFromDecay(1, bad, 1)
		namedError(t, e, "u_last")
		_, e = ZetaFromHalfPower(bad, 2)
		namedError(t, e, "f1")
		_, e = ZetaFromHalfPower(1, bad)
		namedError(t, e, "f2")
		if bad == 0 {
			continue
		}
		_, e = RayleighCoefficients(1, 2, bad, 0.1)
		namedError(t, e, "zeta_i")
		_, e = RayleighCoefficients(1, 2, 0.1, bad)
		namedError(t, e, "zeta_j")
		if bad == -1 {
			continue
		}
		_, e = RayleighRatio(bad, 0.1, 1)
		namedError(t, e, "a0")
		_, e = RayleighRatio(0.1, bad, 1)
		namedError(t, e, "a1")
	}
}

func TestRayleighCoefficientsArgumentOrder(t *testing.T) {
	_, e := RayleighCoefficients(1.0, 1, math.NaN(), 0.1)
	namedError(t, e, "omega_j")
	_, e = RayleighCoefficients(1.0, 2, -1, -1)
	namedError(t, e, "zeta_i")
	_, e = RayleighRatio(math.NaN(), math.NaN(), 0)
	namedError(t, e, "a0")
	_, e = ZetaFromDecay(1.0, 2, 0)
	namedError(t, e, "u_last")
	_, e = ZetaFromDecay(1.0, 0.5, 0)
	namedError(t, e, "cycles")
	for _, v := range [][2]float64{{1, 1}, {2, 1}} {
		_, e = ZetaFromHalfPower(v[0], v[1])
		namedError(t, e, "f2")
	}
	_ = must(RayleighRatio(-0.1, -0.1, 1))
}

func dampingMatrixCall[T Float](name string, a [][]T, n int, w, c []T) error {
	switch name {
	case "rayleigh_damping_matrix", "rayleigh":
		return RayleighDampingMatrix(a[0][0], a[0][1], a[1], a[2], n, c)
	case "modal_damping_matrix", "modal":
		return ModalDampingMatrix(a[1], a[3], a[4], a[5], n, w, c)
	default:
		return ModalDampingRatios(a[6], a[3], a[4], n, c)
	}
}

func dampingMatrixReplay[T Float](t *testing.T) {
	t.Helper()
	name := selectValue("damping_matrix_f32.tsv", "damping_matrix.tsv", is32[T]())
	table := must(fixture.Read("../tests/data/" + name))
	errorsCount := 0
	for _, f := range table.Rows {
		n := int(number(f[2]))
		groups := strings.Split(f[3], ";")
		a := make([][]T, len(groups))
		for i, v := range groups {
			a[i] = convert[T](must(fixture.Floats(v, ",")))
		}
		out, work := make([]T, n*n+1), make([]T, n*n+1)
		e := dampingMatrixCall(f[0], a, n, work, out)
		if f[6] != "-" {
			require(t, errorMatches(f[6], e), f, e)
			errorsCount++
			continue
		}
		require(t, e == nil, f, e)
		i := int(number(f[5]))
		o, scale, k, x := number(f[7]), number(f[8]), number(f[9]), number(f[10])
		bound := k * float64(epsilon[T]()) * scale
		y := float64(out[i])
		require(t, k >= 16 && math.Trunc(math.Log2(k)) == math.Log2(k) && scale > 0, f)
		require(t, math.Abs(y-o) <= bound && math.Abs(y-x) <= bound+math.Abs(x-o), f, y)
		require(t, out[len(out)-1] == 0 && work[len(work)-1] == 0, "tails")
		if f[0] == "modal_damping_matrix" {
			dampingMatrixProperties(t, a, n, out, bound)
		}
	}
	require(t, len(table.Rows) == 13, len(table.Rows))
	t.Logf("%s: rows=%d errorRows=%d", name, len(table.Rows), errorsCount)
}

func dampingMatrixProperties[T Float](t *testing.T, a [][]T, n int, out []T, bound float64) {
	t.Helper()
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			require(t, out[i*n+j] == out[j*n+i], "symmetry")
		}
	}
	z := make([]T, n)
	require(t, ModalDampingRatios(out, a[3], a[4], n, z) == nil, "ratios")
	for i, v := range z {
		require(t, abs(v-a[5][i]) <= 64*epsilon[T](), v, a[5])
	}
	if n == 1 {
		require(t, math.Abs(float64(out[0]-T(T(2*a[5][0])*sqrt(a[4][0])*a[1][0]))) <= bound, "scalar")
	}
	p, w, scratch := make([]T, n*n), make([]T, n), make([]T, ModesWorkLen(n))
	require(t, Modes(a[2], a[1], n, w, p, scratch) == nil, "modes")
	require(t, RayleighDampingMatrix(a[0][0], a[0][1], a[1], a[2], n, out) == nil, "rayleigh")
	require(t, ModalDampingRatios(out, p, w, n, z) == nil, "ratios")
	for i, v := range z {
		want := must(RayleighRatio(a[0][0], a[0][1], sqrt(w[i])))
		require(t, abs(v-want) <= 64*epsilon[T](), v, want)
	}
}

func TestRayleighDampingMatrixModalDampingMatrixModalDampingRatiosOracleRowsAndProperties(t *testing.T) {
	dampingMatrixReplay[float64](t)
	dampingMatrixReplay[float32](t)
}

func TestModalDampingMatrixModalDampingRatiosErrorsPreserveBuffers(t *testing.T) {
	checks := map[string]map[int]string{"rayleigh": {1: "m", 2: "k"}, "modal": {1: "m", 3: "phi", 4: "omega2", 5: "zeta"}, "ratios": {6: "c", 3: "phi", 4: "omega2"}}
	for name, inputs := range checks {
		for index, want := range inputs {
			for _, bad := range [][]float64{nil, {math.NaN()}, {math.Inf(1)}, {math.Inf(-1)}, {-1}, {0}} {
				if len(bad) > 0 && bad[0] <= 0 && index != 4 && !(index == 5 && bad[0] < 0) {
					continue
				}
				a := make([][]float64, 7)
				for i := range a {
					a[i] = []float64{1, 1}
				}
				a[index] = bad
				w, c := []float64{123}, []float64{123}
				namedError(t, dampingMatrixCall(name, a, 1, w, c), want)
				require(t, w[0] == 123 && c[0] == 123, "buffers")
			}
		}
	}
	out := []float64{123}
	namedError(t, RayleighDampingMatrix(math.NaN(), math.NaN(), nil, nil, 1, out), "a0")
	namedError(t, RayleighDampingMatrix(0.0, math.Inf(1), nil, nil, 1, out), "a1")
	namedError(t, RayleighDampingMatrix(0.0, 0, nil, nil, int(^uint(0)>>1), out), "n")
	namedError(t, ModalDampingMatrix([]float64{1}, []float64{1}, []float64{1}, []float64{0}, 1, nil, out), "work")
	namedError(t, ModalDampingMatrix([]float64{1}, []float64{1}, []float64{1}, []float64{0}, 1, out, nil), "c")
	namedError(t, ModalDampingRatios([]float64{1}, []float64{1}, []float64{1}, 1, nil), "zeta")
	namedError(t, RayleighDampingMatrix(0.0, 0, []float64{1}, []float64{1}, 1, nil), "c")
	require(t, out[0] == 123, "buffer")
}

func dampingMatrixTails[T Float](t *testing.T) {
	t.Helper()
	// Active entries are valid; nonfinite input tails must not enter validation.
	mass, stiffness := []T{4, T(math.NaN())}, []T{36, T(math.Inf(1))}
	phi, w2, z := []T{0.5, T(math.NaN())}, []T{9, T(math.NaN())}, []T{0.05, T(math.NaN())}
	out, work, ratios := []T{0, 17}, []T{0, 19}, []T{0, 23}
	require(t, RayleighDampingMatrix(T(0.1), T(0.02), mass, stiffness, 1, out) == nil, "rayleigh input tails")
	require(t, out[1] == 17, "rayleigh output tail")
	require(t, ModalDampingMatrix(mass, phi, w2, z, 1, work, out) == nil, "modal input tails")
	require(t, out[1] == 17 && work[1] == 19, "modal output tails")
	require(t, ModalDampingRatios(out, phi, w2, 1, ratios) == nil, "ratio input tails")
	require(t, abs(ratios[0]-z[0]) < 64*epsilon[T]() && ratios[1] == 23, "ratio output tail")
	// Invalid dimensions take precedence even when all slices are absent.
	for _, n := range []int{-1, 0, int(^uint(0) >> 1)} {
		namedError(t, RayleighDampingMatrix(T(math.NaN()), T(math.NaN()), nil, nil, n, nil), "n")
		namedError(t, ModalDampingMatrix[T](nil, nil, nil, nil, n, nil, nil), "n")
		namedError(t, ModalDampingRatios[T](nil, nil, nil, n, nil), "n")
	}
}

func TestRayleighDampingMatrixModalDampingMatrixModalDampingRatiosTailsAndDimensions(t *testing.T) {
	dampingMatrixTails[float64](t)
	dampingMatrixTails[float32](t)
}
