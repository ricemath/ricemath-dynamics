package dynamics

import "math"

// Abs/comparisons preserve libm bits; sqrt is correctly rounded, including float32.
// Other math wrappers use Go algorithms (float64 intermediates for float32),
// agreeing with Rust/libm within the unchanged fixture tolerances.
func is32[T Float]() bool          { return T(1+0x1p-30) == 1 }
func epsilon[T Float]() T          { return selectValue[T](0x1p-23, 0x1p-52, is32[T]()) }
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func fmin[T Float](x, y T) T       { return selectValue(x, y, x < y) }
func fmax[T Float](x, y T) T       { return selectValue(x, y, x > y) }
func selectValue[V any](a, b V, useA bool) V {
	if useA {
		return a
	}
	return b
}
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func atan2[T Float](y, x T) T    { return T(math.Atan2(float64(y), float64(x))) }
func hypot[T Float](x, y T) T    { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func inputCheck(n, reason string, valid bool) error {
	return selectValue[error](nil, &InvalidInputError{n, reason}, valid)
}

func checkFinite[T Float](n string, v T) error      { return inputCheck(n, "must be finite", isFinite(v)) }
func checkPositive[T Float](n string, v T) error    { return checkBound(n, v, true) }
func checkNonnegative[T Float](n string, v T) error { return checkBound(n, v, false) }
func checkBound[T Float](n string, v T, positive bool) error {
	return inputCheck(n, selectValue("must be finite and greater than 0", "must be finite and not negative", positive), isFinite(v) && selectValue(v > 0, v >= 0, positive))
}
