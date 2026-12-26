package dynamics

import "cmp"

// PiecewiseExact writes [u,v,a] at i*dt for p linear between samples, using
// up0=p/omega²-2*s*dp/(dt*omega⁴), vp=dp/(dt*omega²) plus free vibration.
// p is force per mass, dt is time, and init is [length,length/time].
// InvalidInputError checks dt, nonempty finite p, finite u0 and v0, out length,
// then finite omega², in that order. sys must be valid. Extra output rows remain unchanged.
func PiecewiseExact[T Float](sys *Sdof[T], dt T, p []T, init [2]T, out [][3]T) error {
	if e := cmp.Or(checkPositive("dt", dt), checkLoad(p), checkFinite("u0", init[0]), checkFinite("v0", init[1]), inputCheck("out", "must have at least one row per sample", len(out) >= len(p))); e != nil {
		return e
	}
	if !isFinite(sys.Omega * sys.Omega) {
		return &InvalidInputError{"omega", "omega squared must be finite"}
	}
	step := newPiecewiseStep(sys, dt)
	u, v := init[0], init[1]
	out[0] = [3]T{u, v, step.acceleration(p[0], u, v)}
	for i := 1; i < len(p); i++ {
		u, v = step.advance(p[i-1], p[i], u, v)
		out[i] = [3]T{u, v, step.acceleration(p[i], u, v)}
	}
	return nil
}

// PiecewisePeak returns max |u_i| from rest, with the PiecewiseExact recurrence.
// p is force per mass and dt is time; the result has length units.
// InvalidInputError checks positive finite dt, nonempty finite p, then finite omega².
// sys must be valid; only peaks at the supplied samples are included.
func PiecewisePeak[T Float](sys *Sdof[T], dt T, p []T) (T, error) {
	if e := cmp.Or(checkPositive("dt", dt), checkLoad(p)); e != nil {
		return 0, e
	}
	if !isFinite(sys.Omega * sys.Omega) {
		return 0, &InvalidInputError{"omega", "omega squared must be finite"}
	}
	step := newPiecewiseStep(sys, dt)
	u, v, peak := T(0), T(0), T(0)
	for i := 1; i < len(p); i++ {
		u, v = step.advance(p[i-1], p[i], u, v)
		peak = fmax(peak, abs(u))
	}
	return peak, nil
}

// EnergyHistory writes [EK,ED,ES,EI] from rest under ground acceleration ag.
// EK=v²/2, ES=omega²*u²/2; ED integrates 2*zeta*omega*v² and EI integrates
// -ag*v with trapezoids of width dt. Row zero is zero; balance error is O(dt²).
// dt is time; energies per mass have units length²/time².
// InvalidInputError checks positive finite dt, nonempty finite ag, then out
// length, in order. Checks leave out unchanged; extra rows remain. sys must be valid.
func EnergyHistory[T Float](sys *Sdof[T], dt T, ag []T, out [][4]T) error {
	if e := cmp.Or(checkPositive("dt", dt), checkGroundRecord(ag), inputCheck("out", "must have at least one row per sample", len(out) >= len(ag))); e != nil {
		return e
	}
	i := 0
	energyWalk(sys, dt, ag, func(row [4]T) { out[i] = row; i++ })
	return nil
}

// InputEnergySpectrum writes [max EI,sqrt(2*max EI)] for each period using
// EnergyHistory from rest; the peak starts at zero. ag is ground acceleration;
// dt and periods are time, energy is per mass, equivalent velocity is length/time.
// InvalidInputError checks ag, dt, zeta, nonempty positive finite periods, then
// out length, in order. These checks leave out unchanged. A computed frequency
// overflow is named omega and can follow writes for earlier periods. Extra rows remain.
func InputEnergySpectrum[T Float](ag []T, dt, zeta T, periods []T, out [][2]T) error {
	if e := cmp.Or(checkGroundRecord(ag), checkPositive("dt", dt), checkNonnegative("zeta", zeta), checkEnergyPeriods(periods), inputCheck("out", "must have at least one row per period", len(out) >= len(periods))); e != nil {
		return e
	}
	for i, period := range periods {
		sys, e := SdofFromPeriod(period, zeta)
		if e != nil {
			return e
		}
		peak := T(0)
		energyWalk(sys, dt, ag, func(row [4]T) { peak = fmax(peak, row[3]) })
		out[i] = [2]T{peak, sqrt(2 * peak)}
	}
	return nil
}

func checkGroundRecord[T Float](ag []T) error {
	if len(ag) == 0 {
		return &InvalidInputError{"ag", "must not be empty"}
	}
	for _, x := range ag {
		if e := checkFinite("ag", x); e != nil {
			return e
		}
	}
	return nil
}

func checkEnergyPeriods[T Float](periods []T) error {
	if len(periods) == 0 {
		return &InvalidInputError{"periods", "must not be empty"}
	}
	for _, x := range periods {
		if e := checkPositive("periods", x); e != nil {
			return e
		}
	}
	return nil
}

type piecewiseStep[T Float] struct{ ec, es, s, w2, dt T }

func newPiecewiseStep[T Float](sys *Sdof[T], dt T) piecewiseStep[T] {
	ec, es := transition(sys, dt)
	return piecewiseStep[T]{ec, es, sys.Zeta * sys.Omega, sys.Omega * sys.Omega, dt}
}

func (step piecewiseStep[T]) acceleration(load, u, v T) T {
	return load - T(2*step.s*v) - T(step.w2*u)
}

func (step piecewiseStep[T]) advance(prev, next, u, v T) (un, vn T) {
	dp := next - prev
	up0 := prev/step.w2 - 2*step.s*dp/(step.dt*step.w2*step.w2)
	vp := dp / (step.dt * step.w2)
	x0, y0 := u-up0, v-vp
	un = up0 + dp/step.w2 + (T(step.ec*x0) + T(step.es*(y0+T(step.s*x0))))
	vn = vp + (T(step.ec*y0) - T(step.es*(T(step.s*y0)+T(step.w2*x0))))
	return un, vn
}

func energyWalk[T Float](sys *Sdof[T], dt T, ag []T, emit func([4]T)) {
	step := newPiecewiseStep(sys, dt)
	damping := 2 * step.s
	u, v, ed, ei := T(0), T(0), T(0), T(0)
	for i, ground := range ag {
		if i > 0 {
			pg, pv := ag[i-1], v
			u, v = step.advance(-pg, -ground, u, v)
			oldD, newD := damping*pv*pv, damping*v*v
			ed += dt * (oldD + newD) / 2
			ei -= dt * (T(pg*pv) + T(ground*v)) / 2
		}
		emit([4]T{v * v / 2, ed, step.w2 * u * u / 2, ei})
	}
}
