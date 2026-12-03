package dynamics

import (
	"cmp"
	"math"
)

// StepResponse returns [u,v] from rest for a unit step load, per unit static
// deflection p0/k: [1+uf, vf] with [uf,vf,_]=FreeResponse(sys,-1,0,t).
// Units: t in the time unit of sys.Omega; u dimensionless, v per time.
// InvalidInputError "t" when t is not finite and >= 0 or the response is not finite.
func StepResponse[T Float](sys *Sdof[T], t T) ([2]T, error) {
	if e := checkNonnegative("t", t); e != nil {
		return [2]T{}, e
	}
	f, e := FreeResponse(sys, -1, 0, t)
	return [2]T{1 + f[0], f[1]}, e
}

// RectangularPulseResponse returns [u,v] for a unit load held from 0 to td:
// StepResponse for t <= td, then the free vibration from the state at td run for t-td.
// Units: td and t in time; u per static deflection. InvalidInputError checks
// "td" (finite, > 0), then "t" (finite, >= 0), then the states of the inner calls.
func RectangularPulseResponse[T Float](sys *Sdof[T], td T, t T) ([2]T, error) {
	if e := cmp.Or(checkPositive("td", td), checkNonnegative("t", t)); e != nil {
		return [2]T{}, e
	}
	if t <= td {
		return StepResponse(sys, t)
	}
	s, e := StepResponse(sys, td)
	if e != nil {
		return [2]T{}, e
	}
	return freeFrom(sys, s[0], s[1], t-td)
}

func freeFrom[T Float](sys *Sdof[T], u0, v0, t T) ([2]T, error) {
	f, e := FreeResponse(sys, u0, v0, t)
	return [2]T{f[0], f[1]}, e
}

// RampStepResponse returns [u,v] for a load rising linearly to 1 at tr, then held.
// For t <= tr: [(t-2*zeta/omega)/tr+uf, 1/tr+vf] with the free response from
// [2*zeta/(omega*tr), -1/tr]; after tr: [1+uf, vf] from [u(tr)-1, v(tr)] run for t-tr.
// Units: tr and t in time; u per static deflection. InvalidInputError checks
// "tr" (finite, > 0), then "t" (finite, >= 0), then the states of the inner calls.
func RampStepResponse[T Float](sys *Sdof[T], tr T, t T) ([2]T, error) {
	if e := cmp.Or(checkPositive("tr", tr), checkNonnegative("t", t)); e != nil {
		return [2]T{}, e
	}
	if t <= tr {
		f, e := FreeResponse(sys, 2*sys.Zeta/(sys.Omega*tr), -(1 / tr), t)
		if e != nil {
			return [2]T{}, e
		}
		return [2]T{(t-2*sys.Zeta/sys.Omega)/tr + f[0], 1/tr + f[1]}, nil
	}
	s, e := RampStepResponse(sys, tr, tr)
	if e != nil {
		return [2]T{}, e
	}
	f, e := FreeResponse(sys, s[0]-1, s[1], t-tr)
	return [2]T{1 + f[0], f[1]}, e
}

// halfSineForced gives the state under sin(pi t/td) for t <= td, from rest.
func halfSineForced[T Float](sys *Sdof[T], td T, t T) ([2]T, error) {
	w, om := fromF64[T](math.Pi)/td, sys.Omega
	r := w / om
	if sys.Zeta > 0 {
		h, e := HarmonicResponse(sys.Zeta, r)
		if e != nil {
			return [2]T{}, e
		}
		rd, phase := h[0], h[1]
		f, e := FreeResponse(sys, rd*sin(phase), -T(T(rd*w)*cos(phase)), t)
		if e != nil {
			return [2]T{}, e
		}
		arg := T(w*t) - phase
		return [2]T{T(rd*sin(arg)) + f[0], T(T(rd*w)*cos(arg)) + f[1]}, nil
	}
	if r == 1 {
		s, c := sin(om*t), cos(om*t)
		return [2]T{(s - T(T(om*t)*c)) * 0.5, T(T(T(om*om)*t)*s) * 0.5}, nil
	}
	a, b := T(om*(r+1))*0.5, T(om*(r-1))*0.5
	sb := sin(b * t)
	u := (T(T(2*cos(a*t))*sb)/(1-r) + sin(om*t)) / (1 + r)
	v := T(T(T(2*r)*om) * sin(a*t))
	return [2]T{u, T(v*sb) / T((r-1)*(1+r))}, nil
}

// HalfSinePulseResponse returns [u,v] for the load sin(pi t/td) on 0 <= t <= td, from rest.
// For zeta > 0 it adds the free vibration that cancels the start of the steady
// HarmonicResponse; for zeta = 0 it uses a form without cancellation near r = 1.
// After td it is the free vibration from the state at td. Units: td and t in time;
// u per static deflection. InvalidInputError checks "td" (finite, > 0), then "t"
// (finite, >= 0), then the states of the inner calls.
func HalfSinePulseResponse[T Float](sys *Sdof[T], td T, t T) ([2]T, error) {
	if e := cmp.Or(checkPositive("td", td), checkNonnegative("t", t)); e != nil {
		return [2]T{}, e
	}
	s, e := halfSineForced(sys, td, fmin(t, td))
	if e != nil || t <= td {
		return s, e
	}
	return freeFrom(sys, s[0], s[1], t-td)
}

// TriangularPulseResponse returns [u,v] for a unit triangle load peaking at td/2 and
// ending at td: RampStepResponse with rise td/2 up to td/2, then the falling
// ramp slope -2/td added to the free vibration, then free vibration after td.
// Units: td and t in time; u per static deflection. InvalidInputError checks
// "td" (finite, > 0), then "t" (finite, >= 0), then the states of the inner calls.
func TriangularPulseResponse[T Float](sys *Sdof[T], td T, t T) ([2]T, error) {
	if e := cmp.Or(checkPositive("td", td), checkNonnegative("t", t)); e != nil {
		return [2]T{}, e
	}
	h := td * 0.5
	if t <= h {
		return RampStepResponse(sys, h, t)
	}
	b := -(1 / h)
	k := 2 * sys.Zeta * b / sys.Omega
	s1, e := RampStepResponse(sys, h, h)
	if e != nil {
		return [2]T{}, e
	}
	s := fmin(t, td) - h
	f, e := FreeResponse(sys, s1[0]-(1-k), s1[1]-b, s)
	if e != nil {
		return [2]T{}, e
	}
	s2 := [2]T{1 + T(b*s) - k + f[0], b + f[1]}
	if t <= td {
		return s2, nil
	}
	return freeFrom(sys, s2[0], s2[1], t-td)
}
