package dynamics

import "cmp"

func checkRecord[T Float](name string, v []T, check func(string, T) error) error {
	if len(v) == 0 {
		return &InvalidInputError{name, "must not be empty"}
	}
	for _, x := range v {
		if e := check(name, x); e != nil {
			return e
		}
	}
	return nil
}

func checkAg[T Float](ag []T) error     { return checkRecord("ag", ag, checkFinite[T]) }
func checkPeriods[T Float](p []T) error { return checkRecord("periods", p, checkPositive[T]) }
func hasRows[T any](name string, n int, rows []T) error {
	return inputCheck(name, "must have at least one row per "+selectValue("sample", "period", name == "out"), len(rows) >= n)
}

func checkSpectrum[T Float](ag []T, dt, zeta T, periods []T) error {
	return cmp.Or(checkAg(ag), checkPositive("dt", dt), checkNonnegative("zeta", zeta), checkPeriods(periods))
}

// ResponseSpectrum writes one row [SD, PSV, PSA] per period: SD is the peak |u| from
// rest (PiecewisePeak of ag), PSV=w*SD, PSA=w*(w*SD), w=2*pi/period. Units: dt and
// periods in time; SD is length when ag is length/time², PSV and PSA follow.
// InvalidInputError checks "ag", "dt", "zeta", "periods", then "out" (one row per period);
// a period whose omega or omega² overflows gives InvalidInputError "omega".
func ResponseSpectrum[T Float](ag []T, dt, zeta T, periods []T, out [][3]T) error {
	e := cmp.Or(checkSpectrum(ag, dt, zeta, periods), inputCheck("out", "must have at least one row per period", len(out) >= len(periods)))
	for i, period := range periods {
		if e != nil {
			return e
		}
		var sys *Sdof[T]
		if sys, e = SdofFromPeriod(period, zeta); e != nil {
			return e
		}
		var sd T
		if sd, e = PiecewisePeak(sys, dt, ag); e == nil {
			w := sys.Omega
			out[i] = [3]T{sd, w * sd, w * (w * sd)}
		}
	}
	return e
}

type totalState[T Float] struct{ w2, zw, ec, es, dt, zeta T }

// next advances [u,v] one step from load -prev to -ground (exact for a linear load).
func (s *totalState[T]) next(u, v, prev, ground T) (un, vn T) {
	dp := -ground + prev
	up0 := -prev/s.w2 - 2*s.zw*dp/(s.dt*s.w2*s.w2)
	vp := dp / (s.dt * s.w2)
	x0, y0 := u-up0, v-vp
	un = up0 + dp/s.w2 + (T(s.ec*x0) + T(s.es*(y0+T(s.zw*x0))))
	vn = vp + (T(s.ec*y0) - T(s.es*(T(s.zw*y0)+T(s.w2*x0))))
	return un, vn
}

// ResponseSpectrumTotal writes [SV, SA] per period: SV is the peak |v| and SA the peak
// |a+ag| (total acceleration) of the exact response to a piecewise linear ag, with
// a=-ag-2*zeta*w*v-w²*u. work rows [u,v,a] hold the last period's history.
// Units: dt and periods in time; SV velocity, SA acceleration of ag.
// InvalidInputError checks "ag", "dt", "zeta", "periods", "work" (one row per sample), then "out".
func ResponseSpectrumTotal[T Float](ag []T, dt, zeta T, periods []T, work [][3]T, out [][2]T) error {
	if e := cmp.Or(checkSpectrum(ag, dt, zeta, periods), hasRows("work", len(ag), work), hasRows("out", len(periods), out)); e != nil {
		return e
	}
	for i, period := range periods {
		sys, e := SdofFromPeriod(period, zeta)
		if e != nil {
			return e
		}
		om := sys.Omega
		ec, es := transition(sys, dt)
		st := &totalState[T]{T(om * om), zeta * om, ec, es, dt, zeta}
		damping := 2 * zeta * om
		u, v, sv, sa, prev := T(0), T(0), T(0), T(0), ag[0]
		for j, ground := range ag {
			if j > 0 {
				u, v = st.next(u, v, prev, ground)
			}
			acc := -ground - T(damping*v) - T(st.w2*u)
			work[j] = [3]T{u, v, acc}
			sv, sa, prev = fmax(sv, abs(v)), fmax(sa, abs(acc+ground)), ground
		}
		out[i] = [2]T{sv, sa}
	}
	return nil
}

func checkDuctility[T Float](h, dt T, ag []T, work [][4]T) error {
	return cmp.Or(checkFinite("hardening", h), inputCheck("hardening", "must be in [0, 1]", h >= 0 && h <= 1), checkPositive("dt", dt), checkAg(ag), hasRows("work", len(ag), work))
}

func checkMu[T Float](mu T) error {
	return cmp.Or(checkFinite("mu", mu), inputCheck("mu", "must be at least 1", mu >= 1))
}

// DuctilityDemand returns the peak |u| of the bilinear NewmarkBilinear response from
// rest divided by the yield displacement yieldForce/w² (dimensionless).
// Units: yieldForce force per mass; dt time; work rows [u,v,a,fs] (len(ag) used).
// InvalidInputError checks "yield_force", "hardening", "dt", "ag", then "work".
func DuctilityDemand[T Float](sys *Sdof[T], yieldForce, hardening, dt T, ag []T, work [][4]T) (T, error) {
	if e := cmp.Or(checkPositive("yield_force", yieldForce), checkDuctility(hardening, dt, ag, work)); e != nil {
		return 0, e
	}
	if e := NewmarkBilinear(sys, yieldForce, hardening, dt, ag, work); e != nil {
		return 0, e
	}
	peak := T(0)
	for _, row := range work[:len(ag)] {
		peak = fmax(peak, abs(row[0]))
	}
	return peak / (yieldForce / T(sys.Omega*sys.Omega)), nil
}

// YieldStrengthForDuctility returns the yield force per mass whose ductility demand
// equals mu: scan down from the elastic demand f0 in steps of f0/200 for a bracket,
// then at most 60 bisections to 4*eps*f0. Units: force per mass; mu dimensionless.
// InvalidInputError checks "mu" (finite, >= 1), "hardening", "dt", "ag", "work";
// NotConvergedError when f0 is not positive and finite (0 sweeps) or no bracket (199).
func YieldStrengthForDuctility[T Float](sys *Sdof[T], mu, hardening, dt T, ag []T, work [][4]T) (T, error) {
	if e := cmp.Or(checkMu(mu), checkDuctility(hardening, dt, ag, work)); e != nil {
		return 0, e
	}
	f0, e := DuctilityDemand(sys, 1, 1, dt, ag, work)
	if e != nil {
		return 0, e
	}
	if f0 <= 0 || !isFinite(f0) {
		return 0, &NotConvergedError{0}
	}
	if mu == 1 {
		return f0, nil
	}
	high := f0
	for j := uint32(1); j < 200; j++ {
		low := f0 * (1 - fromU32[T](j)/200)
		d, e := DuctilityDemand(sys, low, hardening, dt, ag, work)
		if e != nil {
			return 0, e
		}
		if d >= mu {
			return bisectYield(sys, mu, hardening, dt, ag, work, [3]T{low, high, f0})
		}
		high = low
	}
	return 0, &NotConvergedError{199}
}

func bisectYield[T Float](sys *Sdof[T], mu, hardening, dt T, ag []T, work [][4]T, b [3]T) (T, error) {
	low, high, f0 := b[0], b[1], b[2]
	for range 60 {
		if high-low <= T(4*epsilon[T]())*f0 {
			break
		}
		mid := low + T((high-low)*0.5)
		d, e := DuctilityDemand(sys, mid, hardening, dt, ag, work)
		if e != nil {
			return 0, e
		}
		if d >= mu {
			low = mid
		} else {
			high = mid
		}
	}
	return low + T((high-low)*0.5), nil
}

// ConstantDuctilitySpectrum writes [Fy, Fy/w², f0/Fy] per period: the yield force per
// mass for ductility mu (YieldStrengthForDuctility), the yield displacement and the
// strength reduction factor (elastic demand f0 over Fy). Units: dt, periods in time.
// InvalidInputError checks "ag", "dt", "zeta", "mu", "hardening" in [0, 1], "periods",
// "work", "out"; errors of YieldStrengthForDuctility follow.
func ConstantDuctilitySpectrum[T Float](ag []T, dt, zeta, mu, hardening T, periods []T, work [][4]T, out [][3]T) error {
	e := cmp.Or(checkAg(ag), checkPositive("dt", dt), checkNonnegative("zeta", zeta), checkMu(mu),
		checkFinite("hardening", hardening), inputCheck("hardening", "must be in [0, 1]", hardening >= 0 && hardening <= 1),
		checkPeriods(periods), hasRows("work", len(ag), work), hasRows("out", len(periods), out))
	for i, period := range periods {
		if e != nil {
			return e
		}
		var sys *Sdof[T]
		if sys, e = SdofFromPeriod(period, zeta); e != nil {
			return e
		}
		var fy, f0 T
		if fy, e = YieldStrengthForDuctility(sys, mu, hardening, dt, ag, work); e != nil {
			return e
		}
		if f0, e = DuctilityDemand(sys, 1, 1, dt, ag, work); e == nil {
			out[i] = [3]T{fy, fy / T(sys.Omega*sys.Omega), f0 / fy}
		}
	}
	return e
}
