package dynamics

import "cmp"

// CentralDifference writes [u,v,a] at i*dt for load p (force per mass), using
// un = (p[i]-ca*um-cb*u)/kh, kh=1/dt²+s/dt, ca=1/dt²-s/dt, cb=w²-2/dt².
// dt uses time units; init gives length and length/time. Extra out rows remain.
// InvalidInputError checks dt, nonempty finite p, u0, v0, out length, in order.
// UnstableError gives limit 2/Omega when Omega*dt >= 2; omega² overflow gives InvalidInputError "omega".
// sys must be valid.
func CentralDifference[T Float](sys *Sdof[T], dt T, p []T, init [2]T, out [][3]T) error {
	if e := cmp.Or(checkPositive("dt", dt), checkLoad(p), checkFinite("u0", init[0]), checkFinite("v0", init[1]), inputCheck("out", "must hold one row per load sample", len(out) >= len(p))); e != nil {
		return e
	}
	if sys.Omega*dt >= 2 {
		return &UnstableError[T]{2 / sys.Omega}
	}
	s, w2 := sys.Zeta*sys.Omega, sys.Omega*sys.Omega
	if !isFinite(w2) {
		return &InvalidInputError{"omega", "omega squared must be finite"}
	}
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
	return nil
}

func checkLoad[T Float](p []T) error {
	e := inputCheck("p", "must not be empty", len(p) > 0)
	for _, v := range p {
		e = cmp.Or(e, checkFinite("p", v))
	}
	return e
}
