package dynamics

import "math"

// SdofResult holds the two outputs (omega, zeta) of the Sdof constructors' U forms.
type SdofResult[T Float] struct{ Omega, Zeta Uncertain[T] }

func sdofPair[T Float](sys *Sdof[T], grads [][]float64, p prepared, w0, w1 *Warning) Propagated[T] {
	o0, g0 := field(sys.Omega, grads[0], p, w0)
	o1, g1 := field(sys.Zeta, grads[1], p, w1)
	return Propagated[T]{[]Uncertain[T]{o0, o1}, [][]T{g0, g1}}
}

func sdofSingle[T Float](value T, grad []float64, p prepared, w *Warning) Propagated[T] {
	o, g := field(value, grad, p, w)
	return Propagated[T]{[]Uncertain[T]{o}, [][]T{g}}
}

func sdofResult[T Float](p Propagated[T], e error) (SdofResult[T], error) {
	if e != nil {
		return SdofResult[T]{}, e
	}
	return SdofResult[T]{p.Outputs[0], p.Outputs[1]}, nil
}

// NewSdofPropagate is NewSdof with a standard deviation for each of [omega, zeta]
// and an optional correlation matrix. The outputs are [omega, zeta].
func NewSdofPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"omega", "zeta"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := NewSdof(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	return sdofPair(sys, [][]float64{{1, 0}, {0, 1}}, p,
		low("omega", x[0], p.u[0], true), low("zeta", x[1], p.u[1], false)), nil
}

// NewSdofU is NewSdof with a Measured for each input.
func NewSdofU[T Float](omega, zeta Measured[T]) (SdofResult[T], error) {
	v, s := splitMeasured(omega, zeta)
	return sdofResult(NewSdofPropagate(v, s, nil))
}

// SdofFromPeriodPropagate is SdofFromPeriod with a standard deviation for each of
// [period, zeta] and an optional correlation matrix. The outputs are [omega, zeta].
func SdofFromPeriodPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"period", "zeta"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := SdofFromPeriod(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	dw := -2 * math.Pi / (x[0] * x[0])
	return sdofPair(sys, [][]float64{{dw, 0}, {0, 1}}, p,
		low("period", x[0], p.u[0], true), low("zeta", x[1], p.u[1], false)), nil
}

// SdofFromPeriodU is SdofFromPeriod with a Measured for each input.
func SdofFromPeriodU[T Float](period, zeta Measured[T]) (SdofResult[T], error) {
	v, s := splitMeasured(period, zeta)
	return sdofResult(SdofFromPeriodPropagate(v, s, nil))
}

// SdofFromMassStiffnessPropagate is SdofFromMassStiffness with a standard deviation
// for each of [m, k, c] and an optional correlation matrix. The outputs are [omega, zeta].
func SdofFromMassStiffnessPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"m", "k", "c"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := SdofFromMassStiffness(values[0], values[1], values[2])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	m, k, c := x[0], x[1], x[2]
	w := math.Sqrt(k / m)
	root := math.Sqrt(k) * math.Sqrt(m)
	z := c / (2 * root)
	lm, lk, lc := low("m", m, p.u[0], true), low("k", k, p.u[1], true), low("c", c, p.u[2], false)
	return sdofPair(sys, [][]float64{
		{-w / (2 * m), w / (2 * k), 0},
		{-z / (2 * m), -z / (2 * k), 1 / (2 * root)},
	}, p, first(lm, lk), first(lm, lk, lc)), nil
}

// SdofFromMassStiffnessU is SdofFromMassStiffness with a Measured for each input.
func SdofFromMassStiffnessU[T Float](m, k, c Measured[T]) (SdofResult[T], error) {
	v, s := splitMeasured(m, k, c)
	return sdofResult(SdofFromMassStiffnessPropagate(v, s, nil))
}

// SdofPeriodPropagate is Sdof.Period with a standard deviation for each of
// [omega, zeta] of the system. The output is the period.
func SdofPeriodPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"omega", "zeta"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := NewSdof(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	warn := first(low("omega", x[0], p.u[0], true), low("zeta", x[1], p.u[1], false))
	return sdofSingle(sys.Period(), []float64{-2 * math.Pi / (x[0] * x[0]), 0}, p, warn), nil
}

// SdofPeriodU is Sdof.Period for a system with a Measured omega and zeta.
func SdofPeriodU[T Float](omega, zeta Measured[T]) (Uncertain[T], error) {
	v, s := splitMeasured(omega, zeta)
	p, e := SdofPeriodPropagate(v, s, nil)
	if e != nil {
		return Uncertain[T]{}, e
	}
	return p.Outputs[0], nil
}

// SdofDampedOmegaPropagate is Sdof.DampedOmega with a standard deviation for each of
// [omega, zeta] of the system. Zeta = 1 is a corner of the value.
func SdofDampedOmegaPropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, e := prepare(values, stdDev, []string{"omega", "zeta"}, corr)
	if e != nil {
		return Propagated[T]{}, e
	}
	sys, e := NewSdof(values[0], values[1])
	if e != nil {
		return Propagated[T]{}, e
	}
	x := toF64s(values)
	w, z, sz := x[0], x[1], p.u[1]
	nearSeam := sz > 0 && math.Abs(z-1) <= 2*sz
	g := []float64{0, 0}
	if z < 1 {
		root := math.Sqrt((1 - z) * (1 + z))
		g = []float64{root, -w * z / root}
	} else if nearSeam {
		g = []float64{0, math.Inf(1)}
	}
	warn := first(low("omega", w, p.u[0], true), low("zeta", z, sz, false),
		selectValue(near("zeta"), nil, nearSeam))
	return sdofSingle(sys.DampedOmega(), g, p, warn), nil
}

// SdofDampedOmegaU is Sdof.DampedOmega for a system with a Measured omega and zeta.
func SdofDampedOmegaU[T Float](omega, zeta Measured[T]) (Uncertain[T], error) {
	v, s := splitMeasured(omega, zeta)
	p, e := SdofDampedOmegaPropagate(v, s, nil)
	if e != nil {
		return Uncertain[T]{}, e
	}
	return p.Outputs[0], nil
}
