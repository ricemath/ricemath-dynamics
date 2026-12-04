package dynamics

// HarmonicResponse returns [rd, phase, rv, ra, tr], dimensionless factors and
// phase in radians. With d=(1-r)*(1+r), q=2*zeta*r: rd=1/hypot(d,q),
// phase=atan2(q,d), rv=r*rd, ra=r*(r*rd), tr=rd*hypot(1,q).
// InvalidInputError checks nonnegative finite zeta, then r; undamped r=1 fails.
func HarmonicResponse[T Float](zeta T, r T) ([5]T, error) {
	if e := checkNonnegative("zeta", zeta); e != nil {
		return [5]T{}, e
	}
	if e := checkNonnegative("r", r); e != nil {
		return [5]T{}, e
	}
	if zeta == 0 && r == 1 {
		return [5]T{}, &InvalidInputError{"r", "undamped resonance has no finite steady state"}
	}
	d := T((1 - r) * (1 + r))
	q := T(2*zeta) * r
	rd := 1 / hypot(d, q)
	return [5]T{rd, atan2(q, d), r * rd, r * (r * rd), rd * hypot(T(1), q)}, nil
}

// ResonancePeak returns dimensionless [sqrt(1-2*zeta*zeta),
// 1/(2*zeta*sqrt((1-zeta)*(1+zeta)))], or [0,1] without a positive peak.
// InvalidInputError identifies zeta unless it is finite and positive.
func ResonancePeak[T Float](zeta T) ([2]T, error) {
	if e := checkPositive("zeta", zeta); e != nil {
		return [2]T{}, e
	}
	x := 1 - T(2*T(zeta*zeta))
	if x > 0 {
		return [2]T{sqrt(x), 1 / (T(2*zeta) * sqrt(T((1-zeta)*(1+zeta))))}, nil
	}
	return [2]T{0, 1}, nil
}
