package dynamics

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func TestReplaySdofFreeResponseCentralDifference(t *testing.T) {
	replayPart2[float64](t)
	replayPart2[float32](t)
	centralChecks[float64](t)
	centralChecks[float32](t)
}

func replayPart2[T Float](t *testing.T) {
	t.Helper()
	functions := map[string]any{"sdof mks": SdofFromMassStiffness[T], "sdof period": SdofFromPeriod[T], "free_response -": FreeResponse[T], "central_difference -": CentralDifference[T]}
	for key, f := range functions {
		names := strings.Fields(key)
		r := replay[T](t.Errorf, names[0], names[1], f)
		t.Logf("%s: %+v", key, r)
		want := map[string][2]int{"sdof mks": {36, 4}, "sdof period": {6, 2}, "free_response -": {605, 5}, "central_difference -": {129, 3}}[key]
		require(t, [2]int{r.rows, r.errorRows} == want && (names[0] != "free_response" || r.xRows == 600), r)
	}
}

func TestSdofConstructorsAndChecks(t *testing.T) {
	s := must(SdofFromPeriod(0.5, 0.05))
	require(t, s.Omega == 4*math.Pi && math.Abs(s.Period()-0.5) < 1e-16 && *must(NewSdof(s.Omega, s.Zeta)) == *s, s)
	for _, e := range []error{errorOnly(NewSdof(0.0, 0.1)), errorOnly(NewSdof(float32(1), -0.1)), errorOnly(SdofFromPeriod(math.NaN(), 0))} {
		require(t, errors.Is(e, ErrInvalidInput), e)
	}
	m := must(SdofFromMassStiffness(1.0, 4.0, 2.0))
	require(t, m.Omega == 2 && m.Zeta == 0.5, m)
	for _, v := range [][2]float64{{0.6, 1.6}, {1, 0}, {3, 0}} {
		require(t, math.Abs(must(NewSdof(2, v[0])).DampedOmega()-v[1]) < 1e-15, v)
	}
}

func TestFreeResponseEnergyContinuityAndBranches(t *testing.T) {
	s := &Sdof[float64]{Omega: 3}
	e0 := 0.5*4 + 0.5*9*0.4*0.4
	for _, at := range []float64{0.1, 1, 7.5, 40} {
		o := must(FreeResponse(s, 0.4, 2, at))
		require(t, !(math.Abs(0.5*o[1]*o[1]+0.5*9*o[0]*o[0]-e0) >= 1e-13*e0 || math.Abs(o[2]+9*o[0]) >= 1e-13), o)
	}
	at := func(z float64) [3]float64 { return must(FreeResponse(&Sdof[float64]{2, z}, 1, -0.5, 1.3)) }
	mid := at(1)
	for _, z := range []float64{1 - 1e-9, 1 + 1e-9} {
		for j, v := range at(z) {
			require(t, math.Abs(v-mid[j]) < 1e-8, z, j)
		}
	}
	for _, z := range []float64{0, 0.5, 2} {
		sz, edge := &Sdof[float64]{1, z}, 0.25/math.Sqrt(math.Abs(1-z*z))
		a, b := transition(sz, edge*(1-1e-12))
		c, d := transition(sz, edge*(1+1e-12))
		require(t, !(math.Abs(a-c) >= 1e-12 || math.Abs(b-d) >= 1e-12), z, a, b, c, d)
	}
	o := must(FreeResponse(&Sdof[float32]{3, 1}, 2, 0, 0))
	require(t, o == [3]float32{2, 0, -18} && math.Float32bits(o[1]) == 0, o)
	for _, a := range [][3]float64{{math.NaN(), 0, 1}, {0, math.Inf(1), 1}, {0, 0, -1}} {
		require(t, errorOnly(FreeResponse(s, a[0], a[1], a[2])) != nil, a)
	}
}

func TestCentralDifferenceStaticDeflection(t *testing.T) {
	s := &Sdof[float64]{2 * math.Pi, 0.05}
	p := make([]float64, 6001)
	out := make([][3]float64, len(p))
	for i := range p {
		p[i] = s.Omega * s.Omega
	}
	require(t, CentralDifference(s, 0.01, p, [2]float64{}, out) == nil, "static load")
	require(t, !(math.Abs(out[6000][0]-1) >= 1e-6), out[6000])
}

func centralChecks[T Float](t *testing.T) {
	t.Helper()
	s, nan, inf := &Sdof[T]{2, T(0.05)}, T(math.NaN()), T(math.Inf(1))
	p, out := []T{0, 1}, make([][3]T, 2)
	for _, bad := range []T{0, -1, nan, inf, -inf} {
		require(t, errorMatches("InvalidInput:dt", CentralDifference(s, bad, nil, [2]T{nan, nan}, nil)), bad)
	}
	require(t, errorMatches("InvalidInput:p", CentralDifference(s, 1, nil, [2]T{nan, 0}, out)), "empty p before init")
	for name, e := range map[string]error{
		"p":   CentralDifference(s, 1, []T{0, nan}, [2]T{nan, nan}, nil),
		"u0":  CentralDifference(s, 1, p, [2]T{nan, nan}, nil),
		"v0":  CentralDifference(s, 1, p, [2]T{0, nan}, nil),
		"out": CentralDifference(&Sdof[T]{1000, 0}, 1, p, [2]T{}, out[:1]),
	} {
		require(t, errorMatches("InvalidInput:"+name, e), name, e)
	}
	for _, dt := range []T{1, 2} {
		var u *UnstableError[T]
		require(t, errors.As(CentralDifference(s, dt, p, [2]T{}, out), &u) && u.Limit == 1, dt)
	}
	extra := [][3]T{{}, {}, {9, 9, 9}}
	require(t, CentralDifference(s, T(1.99)/2, p, [2]T{1, 0}, extra) == nil && isFinite(extra[1][0]) && extra[2] == [3]T{9, 9, 9}, extra)
}

func TestReplayRejectsWrongResults(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + math.Ldexp(1, -40), 1} {
		message, calls := "", 0
		capture := func(f string, a ...any) { message = fmt.Sprintf(f, a...); calls++ }
		name := selectValue("absent", "free_response", factor == 1)
		replay[float64](capture, name, "-", func(s *Sdof[float64], u, v, at float64) ([3]float64, error) {
			o, e := FreeResponse(s, u, v, at)
			return [3]float64{o[0] * factor, o[1] * factor, o[2] * factor}, e
		})
		require(t, calls == 1 && strings.HasPrefix(message, "failed rows"), message)
	}
}

func checkOmegaSquareOverflow[T Float](t *testing.T, omegas []float64) {
	t.Helper()
	p := []T{1, 0.5, 0}
	init := [2]T{1, -1}
	dt := fromF64[T](0.01)
	zeta := fromF64[T](0.05)
	marker := [3]T{9, 9, 9}
	for _, w := range omegas {
		omega := fromF64[T](w)
		require(t, isFinite(omega) && !isFinite(omega*omega), w)
		sys, err := NewSdof(omega, zeta)
		require(t, err == nil, w, err)
		small := T(1) / (omega * 4)

		out := [][3]T{marker, marker, marker}
		require(t, errorMatches("InvalidInput:omega", Newmark(sys, 0.5, 0.25, dt, p, init, out)), w)
		require(t, out[0] == marker && out[1] == marker && out[2] == marker, w, out)

		var u *UnstableError[T]
		require(t, errors.As(CentralDifference(sys, dt, p, init, out), &u), w)
		require(t, out[0] == marker && out[1] == marker && out[2] == marker, w, out)

		wantSmall := selectValue("InvalidInput:dt", "InvalidInput:omega", small == 0)
		require(t, errorMatches(wantSmall, CentralDifference(sys, small, p, init, out)), w, small)
		require(t, out[0] == marker && out[1] == marker && out[2] == marker, w, out)

		require(t, errorMatches("InvalidInput:omega", PiecewiseExact(sys, dt, p, init, out)), w)
		require(t, out[0] == marker && out[1] == marker && out[2] == marker, w, out)

		_, err = PiecewisePeak(sys, dt, p)
		require(t, errorMatches("InvalidInput:omega", err), w, err)

		specOut := [][3]T{marker}
		period := []T{fromF64[T](2*math.Pi) / omega}
		require(t, errorMatches("InvalidInput:omega", ResponseSpectrum(p, dt, zeta, period, specOut)), w)
		require(t, specOut[0] == marker, w, specOut)
	}
}

func TestOmegaSquareOverflow(t *testing.T) {
	checkOmegaSquareOverflow[float32](t, []float64{1e20, 3e38})
	checkOmegaSquareOverflow[float64](t, []float64{1e160, 1e300})
}

func require(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func systemValues[T Float](s *Sdof[T], e error) ([]T, error) {
	if e != nil {
		return nil, e
	}
	return []T{s.Omega, s.Zeta, s.Period(), s.DampedOmega()}, nil
}

func errorOnly[V any](_ V, e error) error { return e }
func TestReplayFloatHelpers(t *testing.T) {
	require(t, fromU32[float32](16777217) == 16777216 && toF64(float32(0.5)) == 0.5 && ln(1.0) == 0 && atan2(0.0, 1.0) == 0 && hypot(float32(3), 4) == 5, "float wrappers")
	n, neg := math.NaN(), math.Copysign(0, -1)
	require(t, fmin(1.0, 2.0) == 1 && fmax(1.0, 2.0) == 2 && fmin(n, 1) == 1 && fmax(n, 1) == 1 && isNaN(fmin(1, n)) && isNaN(fmax(1, n)) && math.Signbit(fmin(0.0, neg)) && !math.Signbit(abs(neg)), "comparison bits")
	c := replayCase[float32]{raw: []float64{16777217, -1, 0.5, n, math.Inf(1)}}
	require(t, c.count(0) == 16777217 && c.count(1) == 0 && c.count(2) == 0 && c.count(3) == 0 && c.count(4) == 0 && c.count(5) == 0, "raw counts")
}
