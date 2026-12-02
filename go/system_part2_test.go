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
}

func replayPart2[T Float](t *testing.T) {
	t.Helper()
	for _, spec := range []struct {
		name, method string
		rows, errors int
		f            func(*replayCase[T]) ([]T, error)
	}{
		{"sdof", "mks", 36, 4, func(c *replayCase[T]) ([]T, error) {
			return systemValues(SdofFromMassStiffness(c.arg(0), c.arg(1), c.arg(2)))
		}},
		{"sdof", "period", 6, 2, func(c *replayCase[T]) ([]T, error) { return systemValues(SdofFromPeriod(c.arg(0), c.arg(1))) }},
		{"free_response", "-", 605, 5, freeCase[T](FreeResponse[T])},
		{"central_difference", "-", 129, 3, centralCase[T](CentralDifference[T])},
	} {
		r := replay(t.Errorf, spec.name, spec.method, spec.f)
		t.Logf("%s %s: %+v", spec.name, spec.method, r)
		require(t, r.rows == spec.rows && r.errorRows == spec.errors && (spec.name != "free_response" || r.xRows == 600), r)
	}
}

func TestSdofConstructorsAndChecks(t *testing.T) {
	for _, v := range [][3]float64{{0.5, 0.05, 4 * math.Pi}, {1, 0, 2 * math.Pi}} {
		s, e := SdofFromPeriod(v[0], v[1])
		require(t, e == nil && s.Omega == v[2] && math.Abs(s.Period()-v[0]) < 1e-16, s, e)
		n, e := NewSdof(s.Omega, s.Zeta)
		require(t, e == nil && *n == *s, n, e)
	}
	for _, e := range []error{errorOnly(NewSdof(0.0, 0.1)), errorOnly(NewSdof(float32(1), -0.1)), errorOnly(SdofFromPeriod(math.NaN(), 0))} {
		require(t, errors.Is(e, ErrInvalidInput), e)
	}
	m, e := SdofFromMassStiffness(1.0, 4.0, 2.0)
	require(t, e == nil && m.Omega == 2 && m.Zeta == 0.5, m, e)
	for _, v := range [][2]float64{{0.6, 1.6}, {1, 0}, {3, 0}} {
		s := must(NewSdof(2, v[0]))
		require(t, math.Abs(s.DampedOmega()-v[1]) < 1e-15, s)
	}
}

func TestFreeResponseEnergyContinuityAndBranches(t *testing.T) {
	s := &Sdof[float64]{Omega: 3}
	e0 := 0.5*4 + 0.5*9*0.4*0.4
	for _, at := range []float64{0.1, 1, 7.5, 40} {
		o, e := FreeResponse(s, 0.4, 2, at)
		require(t, !(e != nil || math.Abs(0.5*o[1]*o[1]+0.5*9*o[0]*o[0]-e0) >= 1e-13*e0 || math.Abs(o[2]+9*o[0]) >= 1e-13), o, e)
	}
	mid, e := FreeResponse(&Sdof[float64]{2, 1}, 1, -0.5, 1.3)
	require(t, e == nil, e)
	for _, z := range []float64{1 - 1e-9, 1 + 1e-9} {
		o, e := FreeResponse(&Sdof[float64]{2, z}, 1, -0.5, 1.3)
		require(t, e == nil, e)
		for j := range o {
			require(t, !(math.Abs(o[j]-mid[j]) >= 1e-8), o, mid)
		}
	}
	for _, z := range []float64{0, 0.5, 2} {
		s := &Sdof[float64]{1, z}
		edge := 0.25 / math.Sqrt(math.Abs(1-z*z))
		a, b := transition(s, edge*(1-1e-12))
		c, d := transition(s, edge*(1+1e-12))
		require(t, !(math.Abs(a-c) >= 1e-12 || math.Abs(b-d) >= 1e-12), z, a, b, c, d)
	}
	o, e := FreeResponse(&Sdof[float32]{3, 1}, 2, 0, 0)
	require(t, e == nil && o == [3]float32{2, 0, -18} && math.Float32bits(o[1]) == 0, o, e)
	for _, a := range [][3]float64{{math.NaN(), 0, 1}, {0, math.Inf(1), 1}, {0, 0, -1}} {
		_, e := FreeResponse(s, a[0], a[1], a[2])
		require(t, e != nil, a)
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

func TestCentralDifferenceStabilityAndArgumentOrder(t *testing.T) {
	centralChecks[float64](t)
	centralChecks[float32](t)
}

func centralChecks[T Float](t *testing.T) {
	t.Helper()
	s, nan, inf := &Sdof[T]{2, T(0.05)}, T(math.NaN()), T(math.Inf(1))
	p, out := []T{0, 1}, make([][3]T, 2)
	for _, bad := range []T{0, -1, nan, inf, -inf} {
		require(t, errorMatches("InvalidInput:dt", CentralDifference(s, bad, nil, [2]T{nan, nan}, nil)), bad)
	}
	for _, c := range []struct {
		name string
		e    error
	}{
		{"p", CentralDifference(s, 1, nil, [2]T{nan, 0}, out)},
		{"p", CentralDifference(s, 1, []T{0, nan}, [2]T{nan, nan}, nil)},
		{"u0", CentralDifference(s, 1, p, [2]T{nan, nan}, nil)},
		{"v0", CentralDifference(s, 1, p, [2]T{0, nan}, nil)},
		{"out", CentralDifference(s, 1, p, [2]T{}, out[:1])},
		{"out", CentralDifference(&Sdof[T]{1000, 0}, 1, p, [2]T{}, out[:1])},
	} {
		require(t, errorMatches("InvalidInput:"+c.name, c.e), c)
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
		messages := []string{}
		capture := func(f string, a ...any) { messages = append(messages, fmt.Sprintf(f, a...)) }
		name := "free_response"
		if factor == 1 {
			name = "absent"
		}
		replay(capture, name, "-", freeCase(func(s *Sdof[float64], u, v, at float64) ([3]float64, error) {
			o, e := FreeResponse(s, u, v, at)
			return [3]float64{o[0] * factor, o[1] * factor, o[2] * factor}, e
		}))
		require(t, len(messages) == 1 && strings.HasPrefix(messages[0], "failed rows"), messages)
	}
}

func require(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func errorOnly[V any](_ V, e error) error { return e }
func systemValues[T Float](s *Sdof[T], e error) ([]T, error) {
	if e != nil {
		return nil, e
	}
	return []T{s.Omega, s.Zeta, s.Period(), s.DampedOmega()}, nil
}

func TestReplayFloatHelpers(t *testing.T) {
	require(t, fromU32[float32](16777217) == 16777216 && toF64(float32(0.5)) == 0.5 && ln(1.0) == 0 && atan2(0.0, 1.0) == 0 && hypot(float32(3), 4) == 5, "float wrappers")
	n, neg := math.NaN(), math.Copysign(0, -1)
	require(t, fmin(1.0, 2.0) == 1 && fmax(1.0, 2.0) == 2 && fmin(n, 1) == 1 && fmax(n, 1) == 1 && math.IsNaN(fmin(1, n)) && math.IsNaN(fmax(1, n)) && math.Signbit(fmin(0.0, neg)) && !math.Signbit(abs(neg)), "comparison bits")
	c := replayCase[float32]{raw: []float64{16777217, -1, 0.5, n, math.Inf(1)}}
	require(t, c.count(0) == 16777217 && c.count(1) == 0 && c.count(2) == 0 && c.count(3) == 0 && c.count(4) == 0 && c.count(5) == 0, "raw count")
}
