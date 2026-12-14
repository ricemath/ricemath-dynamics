// Package dynamics calculates the response of linear structures to motion and
// loads, for float32 and float64.
//
// It is a port of the Rust crate ricemath-dynamics in the same repository.
// Values use one consistent unit system. Angles are in radians. The frequency
// omega is in radians per unit time.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Types
//
// [Float] admits float32 and float64. [Sdof] is a single-degree-of-freedom
// system. Build one with [NewSdof], [SdofFromPeriod] or [SdofFromMassStiffness].
//
// # Errors
//
// Each function that can fail returns an error as its last value. A bad
// argument gives an [InvalidInputError]. Test it with errors.As. Check the
// error before you use the other results.
//
// # Examples
//
// See the examples in example_test.go. They show on pkg.go.dev with the
// functions. The README of the module has a complete program.
package dynamics
