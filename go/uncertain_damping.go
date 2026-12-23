package dynamics

import "math"

// RayleighCoefficientsResult holds the two outputs of RayleighCoefficientsU.
type RayleighCoefficientsResult[T Float] struct{ A0, A1 Uncertain[T] }

// HarmonicResponseResult holds the five outputs of HarmonicResponseU.
type HarmonicResponseResult[T Float] struct{ Rd, Phase, Rv, Ra, Tr Uncertain[T] }

// ResonancePeakResult holds the two outputs of ResonancePeakU.
type ResonancePeakResult[T Float] struct{ Ratio, Amplification Uncertain[T] }

var rayleighNames = []string{"omega_i", "omega_j", "zeta_i", "zeta_j"}

// RayleighCoefficientsPropagate is RayleighCoefficients with a standard
// deviation for each of [omega_i, omega_j, zeta_i, zeta_j] and an optional
// correlation matrix (nil: identity). The outputs are [a0, a1] and their
// gradients. Both outputs are unavailable (an error) when omega_i and omega_j
// are within 2 standard deviations of each other.
func RayleighCoefficientsPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, rayleighNames, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	plain, e := RayleighCoefficients(values[0], values[1], values[2], values[3])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	wi, wj, zi, zj := x[0], x[1], x[2], x[3]
	d := (wj - wi) * (wj + wi)
	v0 := 2 * wi * wj * (zi*wj - zj*wi) / d
	v1 := 2 * (zj*wj - zi*wi) / d
	dd := []float64{-2 * wi, 2 * wj, 0, 0}
	n0 := []float64{
		2*wj*(zi*wj-zj*wi) - 2*wi*wj*zj,
		2*wi*(zi*wj-zj*wi) + 2*wi*wj*zi,
		2 * wi * wj * wj,
		-2 * wi * wi * wj,
	}
	n1 := []float64{-2 * zi, 2 * zj, -2 * wi, 2 * wj}
	g0, g1 := make([]float64, 4), make([]float64, 4)
	for i := range g0 {
		g0[i] = (n0[i] - v0*dd[i]) / d
		g1[i] = (n1[i] - v1*dd[i]) / d
	}
	warn := first(
		low("omega_i", wi, p.u[0], 0, true), low("omega_j", wj, p.u[1], 0, true),
		low("zeta_i", zi, p.u[2], 0, false), low("zeta_j", zj, p.u[3], 0, false))
	rho := 0.0
	if p.r != nil {
		rho = p.r[0][1]
	}
	varDiff := p.u[0]*p.u[0] + p.u[1]*p.u[1] - 2*rho*p.u[0]*p.u[1]
	pole := ""
	if (p.u[0] > 0 || p.u[1] > 0) && math.Abs(wj-wi) <= 2*math.Sqrt(math.Max(varDiff, 0)) {
		pole = "omega_i and omega_j are within 2 std_dev of each other: the formula has a pole"
	}
	return many(plain[:], [][]float64{g0, g1}, p, warn, pole)
}

// RayleighCoefficientsU is RayleighCoefficients with a Measured for each input.
func RayleighCoefficientsU[T Float](omegaI, omegaJ, zetaI, zetaJ Measured[T]) (RayleighCoefficientsResult[T], error) {
	v, s := splitMeasured(omegaI, omegaJ, zetaI, zetaJ)
	p, e := RayleighCoefficientsPropagate(v, s, nil)
	if e != nil {
		return RayleighCoefficientsResult[T]{}, e
	}
	return RayleighCoefficientsResult[T]{p.Outputs[0], p.Outputs[1]}, nil
}

// RayleighRatioPropagate is RayleighRatio with a standard deviation for each of
// [a0, a1, omega] and an optional correlation matrix.
func RayleighRatioPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"a0", "a1", "omega"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	value, e := RayleighRatio(values[0], values[1], values[2])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	a0, a1, w := x[0], x[1], x[2]
	g := []float64{1 / (2 * w), w / 2, -a0/(2*w*w) + a1/2}
	return single(value, g, p, low("omega", w, p.u[2], 0, true))
}

// RayleighRatioU is RayleighRatio with a Measured for each input.
func RayleighRatioU[T Float](a0, a1, omega Measured[T]) (Uncertain[T], error) {
	v, s := splitMeasured(a0, a1, omega)
	p, e := RayleighRatioPropagate(v, s, nil)
	if e != nil {
		return Uncertain[T]{}, e
	}
	return p.Outputs[0], nil
}

// ZetaFromDecayPropagate is ZetaFromDecay with a standard deviation for each of
// [u_first, u_last] (cycles is exact) and an optional correlation matrix.
func ZetaFromDecayPropagate[T Float](values, stdDev []T, cycles uint32, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"u_first", "u_last"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	value, e := ZetaFromDecay(values[0], values[1], cycles)
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	uf, ul := x[0], x[1]
	n := float64(cycles)
	delta := math.Log(uf/ul) / n
	h := math.Hypot(2*math.Pi, delta)
	dz := 2 * math.Pi * 2 * math.Pi / (h * h * h)
	g := []float64{dz / (n * uf), -dz / (n * ul)}
	sf, sl := p.u[0], p.u[1]
	var pairWarn *Warning
	if ul+2*sl > uf-2*sf && (sf > 0 || sl > 0) {
		pairWarn = near("u_last")
	}
	warn := first(low("u_first", uf, sf, 0, true), low("u_last", ul, sl, 0, true), pairWarn)
	return single(value, g, p, warn)
}

// ZetaFromDecayU is ZetaFromDecay with a Measured for each peak (cycles is exact).
func ZetaFromDecayU[T Float](uFirst, uLast Measured[T], cycles uint32) (Uncertain[T], error) {
	v, s := splitMeasured(uFirst, uLast)
	p, e := ZetaFromDecayPropagate(v, s, cycles, nil)
	if e != nil {
		return Uncertain[T]{}, e
	}
	return p.Outputs[0], nil
}

// ZetaFromHalfPowerPropagate is ZetaFromHalfPower with a standard deviation for
// each of [f1, f2] and an optional correlation matrix.
func ZetaFromHalfPowerPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"f1", "f2"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	value, e := ZetaFromHalfPower(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	f1, f2 := x[0], x[1]
	theta := math.Atan2((f2-f1)*(f2+f1), f1*f1+f2*f2)
	c := math.Cos(theta/2) / 2
	q := (f1*f1)*(f1*f1) + (f2*f2)*(f2*f2)
	g := []float64{c * (-2 * f1 * f2 * f2 / q), c * (2 * f2 * f1 * f1 / q)}
	var pairWarn *Warning
	if f2-2*p.u[1] <= f1+2*p.u[0] && (p.u[0] > 0 || p.u[1] > 0) {
		pairWarn = near("f2")
	}
	return single(value, g, p, first(low("f1", f1, p.u[0], 0, true), pairWarn))
}

// ZetaFromHalfPowerU is ZetaFromHalfPower with a Measured for each input.
func ZetaFromHalfPowerU[T Float](f1, f2 Measured[T]) (Uncertain[T], error) {
	v, s := splitMeasured(f1, f2)
	p, e := ZetaFromHalfPowerPropagate(v, s, nil)
	if e != nil {
		return Uncertain[T]{}, e
	}
	return p.Outputs[0], nil
}

// HarmonicResponsePropagate is HarmonicResponse with a standard deviation for
// each of [zeta, r] and an optional correlation matrix. The outputs are
// [rd, phase, rv, ra, tr]. It is an error when zeta is within 2 standard
// deviations of 0 and r within 2 of 1 (no single slope at the resonance).
func HarmonicResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"zeta", "r"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	plain, e := HarmonicResponse(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	z, r := x[0], x[1]
	sz, sr := p.u[0], p.u[1]
	d := (1 - r) * (1 + r)
	q := 2 * z * r
	h := math.Hypot(d, q)
	h2 := h * h
	hr, hz := (d*(-2*r)+q*2*z)/h, q*2*r/h
	rd := 1 / h
	rdR, rdZ := -hr/h2, -hz/h2
	gg := math.Hypot(1, q)
	ggZ, ggR := q*2*r/gg, q*2*z/gg
	grads := [][]float64{
		{rdZ, rdR},
		{d * 2 * r / h2, (d*2*z + q*2*r) / h2},
		{r * rdZ, rd + r*rdR},
		{r * r * rdZ, 2*r*rd + r*r*rdR},
		{ggZ/h - gg*hz/h2, ggR/h - gg*hr/h2},
	}
	warn := first(low("zeta", z, sz, 0, false), low("r", r, sr, 0, false))
	pole := ""
	if (sz > 0 || sr > 0) && z <= 2*sz && math.Abs(r-1) <= 2*sr {
		pole = "zeta is within 2 std_dev of 0 and r within 2 std_dev of 1: the slope at the resonance has no single value"
	}
	return many(plain[:], grads, p, warn, pole)
}

// HarmonicResponseU is HarmonicResponse with a Measured for each input.
func HarmonicResponseU[T Float](zeta, r Measured[T]) (HarmonicResponseResult[T], error) {
	v, s := splitMeasured(zeta, r)
	p, e := HarmonicResponsePropagate(v, s, nil)
	if e != nil {
		return HarmonicResponseResult[T]{}, e
	}
	o := p.Outputs
	return HarmonicResponseResult[T]{o[0], o[1], o[2], o[3], o[4]}, nil
}

// peakSlope is the slope of 1/(2 zeta sqrt(1-zeta^2)).
func peakSlope(zz float64) float64 {
	side := 1 - zz*zz
	return -(1 - 2*zz*zz) / (2 * zz * zz * side * math.Sqrt(side))
}

// ResonancePeakPropagate is ResonancePeak with a standard deviation for zeta
// (one-element slices). The outputs are [ratio, amplification]. At
// zeta = 1/sqrt(2) the amplification is a corner and the ratio has a root
// singularity: the ratio is unavailable above the seam within 2 std_dev.
func ResonancePeakPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"zeta"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	plain, e := ResonancePeak(values[0])
	if e != nil {
		return Propagated[T]{}, e
	}
	z, s := float64(values[0]), p.u[0]
	seam := math.Sqrt(0.5)
	x := 1 - 2*(z*z)
	nearSeam := s > 0 && math.Abs(z-seam) <= 2*s
	lowWarn := low("zeta", z, s, 0, true)
	gRatio := 0.0
	if x > 0 {
		gRatio = -2 * z / math.Sqrt(x)
	}
	ratioWarn := lowWarn
	if x > 0 && s > 0 && z+2*s >= seam {
		ratioWarn = first(lowWarn, near("zeta"))
	}
	ratio, gr := unavailable[T]("the slope of the ratio at zeta = 1/sqrt(2) is infinite on one side and 0 on the other"), []T{0}
	if !(x == 0 || (x < 0 && nearSeam)) {
		ratio, gr = field(plain[0], []float64{gRatio}, p, ratioWarn)
	}
	amp, ga := resonanceAmplification(plain[1], z, s, nearSeam, lowWarn, p)
	if ratio.Err != nil && amp.Err != nil {
		return Propagated[T]{}, &UnavailableError{"no output of the resonance peak is available at this point"}
	}
	return Propagated[T]{[]Uncertain[T]{ratio, amp}, [][]T{gr, ga}}, nil
}

// resonanceAmplification is the amplification output of ResonancePeakPropagate.
func resonanceAmplification[T Float](amp T, z, s float64, nearSeam bool, lowWarn *Warning, p prepared) (Uncertain[T], []T) {
	seam := math.Sqrt(0.5)
	g := 0.0
	if 1-2*(z*z) > 0 {
		g = peakSlope(z)
	}
	if !(nearSeam && z < 1) {
		return field(amp, []float64{g}, p, lowWarn)
	}
	// The largest slope of the formula side over the 2 std_dev interval.
	big := 0.0
	for _, zz := range []float64{z - 2*s, z, z + 2*s} {
		if zz > 0 && zz < 1 {
			big = math.Max(big, math.Abs(peakSlope(zz)))
		}
	}
	sign := 1.0
	if peakSlope(z) < 0 {
		sign = -1
	}
	ua := big * s
	step := math.Abs(1/(2*seam*math.Sqrt(1-seam*seam)) - 1)
	if step <= 1e-14 {
		step = 0
	}
	if step > 0.01*ua && step != 0 {
		return unavailable[T]("the amplification jumps at zeta = 1/sqrt(2)"), []T{0}
	}
	g = 0
	if ua > 0 {
		g = sign * big * (ua + step) / ua
	} else if step > 0 {
		g = step / s
	}
	return field(amp, []float64{g}, p, first(lowWarn, near("zeta")))
}

// ResonancePeakU is ResonancePeak with a Measured for zeta.
func ResonancePeakU[T Float](zeta Measured[T]) (ResonancePeakResult[T], error) {
	v, s := splitMeasured(zeta)
	p, e := ResonancePeakPropagate(v, s, nil)
	if e != nil {
		return ResonancePeakResult[T]{}, e
	}
	return ResonancePeakResult[T]{p.Outputs[0], p.Outputs[1]}, nil
}

// CqcCorrelationPropagate is CqcCorrelation with a standard deviation for each
// of [beta, zeta] and an optional correlation matrix.
func CqcCorrelationPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"beta", "zeta"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	value, e := CqcCorrelation(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	b, z := x[0], x[1]
	rb := math.Sqrt(b)
	k := b * rb
	w := 1 - b*b
	num := 8 * z * z * (1 + b) * k
	den := w*w + 4*z*z*b*((1+b)*(1+b))
	rho := num / den
	dnumZ := 16 * z * (1 + b) * k
	dnumB := 8 * z * z * (k + 1.5*(1+b)*rb)
	ddenZ := 8 * z * b * ((1 + b) * (1 + b))
	ddenB := -4*b*w + 4*z*z*(1+b)*(1+3*b)
	g := []float64{(dnumB - rho*ddenB) / den, (dnumZ - rho*ddenZ) / den}
	return single(value, g, p, first(low("beta", b, p.u[0], 0, true), low("zeta", z, p.u[1], 0, true)))
}

// CqcCorrelationU is CqcCorrelation with a Measured for each input.
func CqcCorrelationU[T Float](beta, zeta Measured[T]) (Uncertain[T], error) {
	v, s := splitMeasured(beta, zeta)
	p, e := CqcCorrelationPropagate(v, s, nil)
	if e != nil {
		return Uncertain[T]{}, e
	}
	return p.Outputs[0], nil
}
