package dynamics

import "math"

// Sdof describes u” + 2 Zeta Omega u' + Omega² u = p, in consistent units.
// Omega is radians per time, Zeta dimensionless. Use constructors to validate inputs.
type Sdof[T Float] struct{ Omega, Zeta T }

// NewSdof sets omega and zeta; InvalidInputError rejects nonpositive/nonfinite
// omega (radians per time), then negative/nonfinite zeta (dimensionless).
func NewSdof[T Float](omega, zeta T) (*Sdof[T], error) {
	if e := checkPositive("omega", omega); e != nil {
		return nil, e
	}
	if e := checkNonnegative("zeta", zeta); e != nil {
		return nil, e
	}
	return &Sdof[T]{omega, zeta}, nil
}

// SdofFromPeriod uses omega = 2 pi / period (time units). InvalidInputError
// checks period, zeta, then the computed omega and zeta, in that order.
func SdofFromPeriod[T Float](period, zeta T) (*Sdof[T], error) {
	if e := checkPositive("period", period); e != nil {
		return nil, e
	}
	if e := checkNonnegative("zeta", zeta); e != nil {
		return nil, e
	}
	return NewSdof(fromF64[T](2*math.Pi)/period, zeta)
}

// SdofFromMassStiffness uses omega = sqrt(k/m), zeta = c/(2 sqrt(k) sqrt(m)).
// Units are mass, force/length, force*time/length. InvalidInputError checks
// positive finite m,k and nonnegative finite c, then computed omega,zeta.
func SdofFromMassStiffness[T Float](m, k, c T) (*Sdof[T], error) {
	if e := checkPositive("m", m); e != nil {
		return nil, e
	}
	if e := checkPositive("k", k); e != nil {
		return nil, e
	}
	if e := checkNonnegative("c", c); e != nil {
		return nil, e
	}
	return NewSdof(sqrt(k/m), c/(2*(sqrt(k)*sqrt(m))))
}

// Period returns 2 pi / Omega in time units; it cannot fail for a valid system.
func (s *Sdof[T]) Period() T { return fromF64[T](2*math.Pi) / s.Omega }

// DampedOmega returns Omega sqrt((1-Zeta)(1+Zeta)) in radians per time for
// Zeta < 1, otherwise zero; it cannot fail for a valid system.
func (s *Sdof[T]) DampedOmega() T {
	if s.Zeta < 1 {
		return s.Omega * sqrt((1-s.Zeta)*(1+s.Zeta))
	}
	return 0
}
