package dynamics

import "cmp"

func transition[T Float](sys *Sdof[T], t T) (cosTerm, sinTerm T) {
	w, z := sys.Omega, sys.Zeta
	s := z * w
	b2 := w * w * ((1 - z) * (1 + z))
	if abs(b2)*t*t < fromF64[T](0.0625) {
		e, y := exp(-(s * t)), -(b2 * t * t)
		cs, ss := T(1), T(1)
		for _, d := range [...][2]float64{{182, 210}, {132, 156}, {90, 110}, {56, 72}, {30, 42}, {12, 20}, {2, 6}} {
			cs, ss = 1+T(y/fromF64[T](d[0])*cs), 1+T(y/fromF64[T](d[1])*ss)
		}
		return e * cs, e * (t * ss)
	}
	if b2 > 0 {
		b, e := sqrt(b2), exp(-(s * t))
		return e * cos(b*t), e * (sin(b*t) / b)
	}
	b := w * sqrt((z-1)*(z+1))
	slow := w * w / (s + b)
	es, ef := exp(-(slow * t)), exp(-((s + b) * t))
	return (es + ef) / 2, (es - ef) / (2 * b)
}

// FreeResponse returns [u,v,a] (length, length/time, length/time²): u=EC*u0+ES*(v0+Zeta*Omega*u0), a=-2*s*v-w²*u.
// EC,ES use a near-critical series and stable overdamped exponentials; sys must be valid.
// InvalidInputError checks finite u0,v0, nonnegative finite t, then finite response (named t), in order.
func FreeResponse[T Float](sys *Sdof[T], u0, v0, t T) ([3]T, error) {
	if e := cmp.Or(checkFinite("u0", u0), checkFinite("v0", v0), checkNonnegative("t", t)); e != nil {
		return [3]T{}, e
	}
	w, s := sys.Omega, sys.Zeta*sys.Omega
	ec, es := transition(sys, t)
	u := T(ec*u0) + T(es*(v0+T(s*u0)))
	v := T(ec*v0) - T(es*(T(s*v0)+T(w*w*u0)))
	a := -T(2*s*v) - T(w*w*u)
	e := inputCheck("t", "the response is not finite in the type", isFinite(u) && isFinite(v) && isFinite(a))
	return selectValue([3]T{u, v, a}, [3]T{}, e == nil), e
}
