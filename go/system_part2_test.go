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
		s, edge := &Sdof[float64]{1, z}, 0.25/math.Sqrt(math.Abs(1-z*z))
		a, b := transition(s, edge*(1-1e-12))
		c, d := transition(s, edge*(1+1e-12))
		require(t, !(math.Abs(a-c) >= 1e-12 || math.Abs(b-d) >= 1e-12), z, a, b, c, d)
	}
	o := must(FreeResponse(&Sdof[float32]{3, 1}, 2, 0, 0))
	require(t, o == [3]float32{2, 0, -18} && math.Float32bits(o[1]) == 0, o)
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

func centralChecks[T Float](t *testing.T) {
	t.Helper()
	s, nan, inf := &Sdof[T]{2, T(0.05)}, T(math.NaN()), T(math.Inf(1))
	p, out := []T{0, 1}, make([][3]T, 2)
	for _, bad := range []T{0, -1, nan, inf, -inf} {
		require(t, errorMatches("InvalidInput:dt", CentralDifference(s, bad, nil, [2]T{nan, nan}, nil)), bad)
	}
	for name, e := range map[string]error{
		"p":  CentralDifference(s, 1, []T{0, nan}, [2]T{nan, nan}, nil),
		"u0": CentralDifference(s, 1, p, [2]T{nan, nan}, nil),
		"v0": CentralDifference(s, 1, p, [2]T{0, nan}, nil),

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
		name := "free_response"
		if factor == 1 {
			name = "absent"
		}
		replay(capture, name, "-", freeCase(func(s *Sdof[float64], u, v, at float64) ([3]float64, error) {
			o, e := FreeResponse(s, u, v, at)
			return [3]float64{o[0] * factor, o[1] * factor, o[2] * factor}, e
		}))
		require(t, calls == 1 && strings.HasPrefix(message, "failed rows"), message)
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
