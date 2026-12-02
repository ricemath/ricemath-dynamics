package dynamics

import "math"

// Abs and the comparisons preserve Rust/libm bits; sqrt is correctly rounded
// (float32 uses a float64 intermediate). Log, atan2, hypot, exp, sin and cos use
// Go algorithms rather than libm, with float32 evaluated in float64 then rounded.
// Their results agree within the unchanged shared fixture tolerances.
func is32[T Float]() bool { return T(1+0x1p-30) == 1 }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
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
func inputCheck(name, reason string, valid bool) error {
	if valid {
		return nil
	}
	return &InvalidInputError{name, reason}
}

func checkFinite[T Float](name string, v T) error {
	return inputCheck(name, "must be finite", isFinite(v))
}

func checkPositive[T Float](name string, v T) error {
	return inputCheck(name, "must be finite and greater than 0", isFinite(v) && v > 0)
}

func checkNonnegative[T Float](name string, v T) error {
	return inputCheck(name, "must be finite and not negative", isFinite(v) && v >= 0)
}

// firstError preserves argument order for independent, side-effect-free checks.
func firstError(checks ...error) error {
	for _, e := range checks {
		if e != nil {
			return e
		}
	}
	return nil
}
