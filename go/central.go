package dynamics

// CentralDifference writes [u,v,a] at i*dt for load p (force per mass), using
// un = (p[i]-ca*um-cb*u)/kh, kh=1/dt²+s/dt, ca=1/dt²-s/dt, cb=w²-2/dt².
// dt uses time units; init gives length and length/time. Extra out rows remain.
// InvalidInputError checks dt, nonempty finite p, u0, v0, out length, in order.
// UnstableError gives limit 2/Omega when Omega*dt >= 2. sys must be valid.
func CentralDifference[T Float](sys *Sdof[T], dt T, p []T, init [2]T, out [][3]T) error {
	if e := checkPositive("dt", dt); e != nil {
		return e
	}
	if len(p) == 0 {
		return &InvalidInputError{"p", "must not be empty"}
	}
	for _, v := range p {
		if e := checkFinite("p", v); e != nil {
			return e
		}
	}
	if e := checkFinite("u0", init[0]); e != nil {
		return e
	}
	if e := checkFinite("v0", init[1]); e != nil {
		return e
	}
	if len(out) < len(p) {
		return &InvalidInputError{"out", "must hold one row per load sample"}
	}
	if sys.Omega*dt >= 2 {
		return &UnstableError[T]{2 / sys.Omega}
	}
	march(sys, dt, p, init, out)
	return nil
}

func march[T Float](sys *Sdof[T], dt T, p []T, init [2]T, out [][3]T) {
	s, w2 := sys.Zeta*sys.Omega, sys.Omega*sys.Omega
	u, v := init[0], init[1]
	a := p[0] - T(2*s*v) - T(w2*u)
	out[0] = [3]T{u, v, a}
	step2 := dt * dt
	prior := u - T(dt*v) + T(step2/2*a)
	kh, ca, cb := 1/step2+s/dt, 1/step2-s/dt, w2-2/step2
	for i, load := range p {
		ahead := (load - T(ca*prior) - T(cb*u)) / kh
		if i > 0 {
			out[i] = [3]T{u, (ahead - prior) / (2 * dt), (ahead - T(2*u) + prior) / step2}
		}
		prior, u = u, ahead
	}
}
