package dynamics

func transition[T Float](sys *Sdof[T], t T) (T, T) {
	w, z := sys.Omega, sys.Zeta
	s := z * w
	b2 := w * w * ((1 - z) * (1 + z))
	if abs(b2)*t*t < fromF64[T](0.0625) {
		e, y := exp(-(s * t)), -(b2 * t * t)
		cs, ss := T(1), T(1)
		for _, d := range [...]float64{182, 132, 90, 56, 30, 12, 2} {
			cs = 1 + T(y/fromF64[T](d)*cs)
		}
		for _, d := range [...]float64{210, 156, 110, 72, 42, 20, 6} {
			ss = 1 + T(y/fromF64[T](d)*ss)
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

// FreeResponse returns [u,v,a] in length, length/time, length/time² for
// u = EC*u0 + ES*(v0 + Zeta*Omega*u0), v its derivative, a = -2*s*v-w²*u.
// EC,ES use a series near critical damping and stable exponentials above it.
// InvalidInputError checks finite u0,v0, nonnegative finite time t, then finite
// response (named t), in order. sys must come from a valid constructor.
func FreeResponse[T Float](sys *Sdof[T], u0, v0, t T) ([3]T, error) {
	if e := checkFinite("u0", u0); e != nil {
		return [3]T{}, e
	}
	if e := checkFinite("v0", v0); e != nil {
		return [3]T{}, e
	}
	if e := checkNonnegative("t", t); e != nil {
		return [3]T{}, e
	}
	w, s := sys.Omega, sys.Zeta*sys.Omega
	ec, es := transition(sys, t)
	u := T(ec*u0) + T(es*(v0+T(s*u0)))
	v := T(ec*v0) - T(es*(T(s*v0)+T(w*w*u0)))
	a := -T(2*s*v) - T(w*w*u)
	if !isFinite(u) || !isFinite(v) || !isFinite(a) {
		return [3]T{}, &InvalidInputError{"t", "the response is not finite in the type"}
	}
	return [3]T{u, v, a}, nil
}
