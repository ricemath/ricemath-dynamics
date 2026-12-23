package dynamics

import "math"

// PulseResponseResult holds the displacement and velocity outputs of a pulse
// response with uncertainty (per unit static deflection).
type PulseResponseResult[T Float] struct{ U, V Uncertain[T] }

// FreeResponseResult holds the three outputs of FreeResponseU.
type FreeResponseResult[T Float] struct{ U, V, A Uncertain[T] }

type pulseKind int

const (
	kindRectangular pulseKind = iota
	kindRamp
	kindHalfSine
	kindTriangular
)

func pulseResult[T Float](p Propagated[T], e error) (PulseResponseResult[T], error) {
	if e != nil {
		return PulseResponseResult[T]{}, e
	}
	return PulseResponseResult[T]{p.Outputs[0], p.Outputs[1]}, nil
}

func lowWarnings(x, s []float64, names []string) *Warning {
	bounds := []bool{true, false, true, false}
	if len(names) == 3 {
		bounds = []bool{true, false, false}
	}
	list := make([]*Warning, 0, len(bounds))
	for i, b := range bounds {
		list = append(list, low(names[i], x[i], s[i], b))
	}
	return first(list...)
}

// StepResponsePropagate is StepResponse with a standard deviation for each of
// [omega, zeta, t] and an optional correlation matrix. The outputs are [u, v].
func StepResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	names := []string{"omega", "zeta", "t"}
	p, e := prepare(values, stdDev, names, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := NewSdof(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	plain, e := StepResponse(sys, values[2])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	return runSeams(dualInputs(x), plain[:], p, 2, [2]*seam{}, lowWarnings(x, p.u, names),
		func(x []dual, _ sides) []dual {
			r := stepD(x[0], x[1], x[2])
			return r[:]
		})
}

// StepResponseU is StepResponse with a Measured for each input.
func StepResponseU[T Float](omega, zeta, t Measured[T]) (PulseResponseResult[T], error) {
	v, s := splitMeasured(omega, zeta, t)
	return pulseResult(StepResponsePropagate(v, s, nil))
}

func pulse4[T Float](kind pulseKind, values, stdDev []T, corr [][]T) (Propagated[T], error) {
	pname := selectValue("tr", "td", kind == kindRamp)
	names := []string{"omega", "zeta", pname, "t"}
	p, e := prepare(values, stdDev, names, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := NewSdof(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	var plain [2]T
	switch kind {
	case kindRectangular:
		plain, e = RectangularPulseResponse(sys, values[2], values[3])
	case kindRamp:
		plain, e = RampStepResponse(sys, values[2], values[3])
	case kindHalfSine:
		plain, e = HalfSinePulseResponse(sys, values[2], values[3])
	case kindTriangular:
		plain, e = TriangularPulseResponse(sys, values[2], values[3])
	}
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	warn := lowWarnings(x, p.u, names)
	xs := dualInputs(x)
	if kind == kindHalfSine {
		if e := halfSinePole(xs, x[1], p); e != nil {
			return Propagated[T]{}, e
		}
	}
	t, q := xs[3], xs[2]
	mk := func(a dual, thr float64) *seam { return &seam{a, thr, "t"} }
	seams := [2]*seam{mk(t.sub(q), q.v), nil}
	if kind == kindTriangular {
		seams = [2]*seam{mk(t.sub(q.mul(cst(0.5))), q.v*0.5), mk(t.sub(q), q.v)}
	}
	return runSeams(xs, plain[:], p, 3, seams, warn, func(x []dual, sd sides) []dual {
		var r [2]dual
		switch kind {
		case kindRectangular:
			r = rectD(x[0], x[1], x[2], x[3], sd)
		case kindRamp:
			r = rampD(x[0], x[1], x[2], x[3], sd.a)
		case kindHalfSine:
			r = halfSineD(x[0], x[1], x[2], x[3], sd)
		case kindTriangular:
			r = triangularD(x[0], x[1], x[2], x[3], sd)
		}
		return r[:]
	})
}

// halfSinePole is an error when zeta is within 2 std_dev of 0 and the frequency
// ratio within 2 std_dev of 1 (no single slope).
func halfSinePole(x []dual, zeta float64, p prepared) error {
	r := cst(math.Pi).div(x[2]).div(x[0])
	sr := stdOf(r, p)
	sz := p.u[1]
	atPole := math.Abs(r.v-1) <= 2*sr
	if (zeta == 0 && math.Abs(r.v-1) < 1e-12) || ((sz > 0 || sr > 0) && zeta <= 2*sz && atPole) {
		return &UnavailableError{"zeta is within 2 std_dev of 0 and the frequency ratio within 2 std_dev of 1: the slope has no single value"}
	}
	return nil
}

// RectangularPulseResponsePropagate is RectangularPulseResponse with a standard
// deviation for each of [omega, zeta, td, t]. The outputs are [u, v].
func RectangularPulseResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return pulse4(kindRectangular, values, stdDev, corr)
}

// RectangularPulseResponseU is RectangularPulseResponse with a Measured for each input.
func RectangularPulseResponseU[T Float](omega, zeta, td, t Measured[T]) (PulseResponseResult[T], error) {
	v, s := splitMeasured(omega, zeta, td, t)
	return pulseResult(RectangularPulseResponsePropagate(v, s, nil))
}

// RampStepResponsePropagate is RampStepResponse with a standard deviation for
// each of [omega, zeta, tr, t]. The outputs are [u, v].
func RampStepResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return pulse4(kindRamp, values, stdDev, corr)
}

// RampStepResponseU is RampStepResponse with a Measured for each input.
func RampStepResponseU[T Float](omega, zeta, tr, t Measured[T]) (PulseResponseResult[T], error) {
	v, s := splitMeasured(omega, zeta, tr, t)
	return pulseResult(RampStepResponsePropagate(v, s, nil))
}

// HalfSinePulseResponsePropagate is HalfSinePulseResponse with a standard
// deviation for each of [omega, zeta, td, t]. The outputs are [u, v].
func HalfSinePulseResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return pulse4(kindHalfSine, values, stdDev, corr)
}

// HalfSinePulseResponseU is HalfSinePulseResponse with a Measured for each input.
func HalfSinePulseResponseU[T Float](omega, zeta, td, t Measured[T]) (PulseResponseResult[T], error) {
	v, s := splitMeasured(omega, zeta, td, t)
	return pulseResult(HalfSinePulseResponsePropagate(v, s, nil))
}

// TriangularPulseResponsePropagate is TriangularPulseResponse with a standard
// deviation for each of [omega, zeta, td, t]. The outputs are [u, v].
func TriangularPulseResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	return pulse4(kindTriangular, values, stdDev, corr)
}

// TriangularPulseResponseU is TriangularPulseResponse with a Measured for each input.
func TriangularPulseResponseU[T Float](omega, zeta, td, t Measured[T]) (PulseResponseResult[T], error) {
	v, s := splitMeasured(omega, zeta, td, t)
	return pulseResult(TriangularPulseResponsePropagate(v, s, nil))
}

// FreeResponsePropagate is FreeResponse with a standard deviation for each of
// [omega, zeta, u0, v0, t]. The outputs are [u, v, a].
func FreeResponsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	names := []string{"omega", "zeta", "u0", "v0", "t"}
	p, e := prepare(values, stdDev, names, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := NewSdof(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	plain, e := FreeResponse(sys, values[2], values[3], values[4])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	xs := dualInputs(x)
	w, z, t := xs[0], xs[1], xs[4]
	b2 := w.mul(w).mul(cst(1).sub(z).mul(cst(1).add(z))).abs()
	var s *seam
	if b2.v > 0 {
		s = &seam{q: b2.mul(t).mul(t).sub(cst(0.0625)), thr: 0.25 / math.Sqrt(b2.v), name: "t"}
	}
	warn := first(low("omega", x[0], p.u[0], true), low("zeta", x[1], p.u[1], false), low("t", x[4], p.u[4], false))
	return runSeams(xs, plain[:], p, 4, [2]*seam{s, nil}, warn, func(x []dual, sd sides) []dual {
		r := freeD(x[0], x[1], x[2], x[3], x[4], sd.a)
		return r[:]
	})
}

// FreeResponseU is FreeResponse with a Measured for omega, zeta, u0, v0 and t.
func FreeResponseU[T Float](omega, zeta, u0, v0, t Measured[T]) (FreeResponseResult[T], error) {
	v, s := splitMeasured(omega, zeta, u0, v0, t)
	p, e := FreeResponsePropagate(v, s, nil)
	if e != nil {
		return FreeResponseResult[T]{}, e
	}
	return FreeResponseResult[T]{p.Outputs[0], p.Outputs[1], p.Outputs[2]}, nil
}
