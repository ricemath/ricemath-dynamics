package dynamics

import "math"

// Sdof describes u” + 2 Zeta Omega u' + Omega² u = p, in consistent units.
// Omega is radians per time, Zeta dimensionless. Use constructors to validate inputs.
type Sdof[T Float] struct{ Omega, Zeta T }

// NewSdof sets omega and zeta; InvalidInputError rejects nonpositive/nonfinite
// omega (radians per time), then negative/nonfinite zeta (dimensionless).
func NewSdof[T Float](omega, zeta T) (*Sdof[T], error) {
	return checkedSdof(omega, zeta, nil)
}

// SdofFromPeriod uses omega=2*pi/period (time units); invalid period/zeta or overflow returns InvalidInputError.
func SdofFromPeriod[T Float](period, zeta T) (*Sdof[T], error) {
	return checkedSdof(fromF64[T](2*math.Pi)/period, zeta, firstError(checkPositive("period", period), checkNonnegative("zeta", zeta)))
}

// SdofFromMassStiffness uses omega=sqrt(k/m), zeta=c/(2*sqrt(k)*sqrt(m)).
// Units: mass, force/length, force*time/length; InvalidInputError checks m,k,c then computed omega,zeta.
func SdofFromMassStiffness[T Float](m, k, c T) (*Sdof[T], error) {
	return checkedSdof(sqrt(k/m), c/(2*(sqrt(k)*sqrt(m))), firstError(checkPositive("m", m), checkPositive("k", k), checkNonnegative("c", c)))
}

func checkedSdof[T Float](omega, zeta T, prior error) (*Sdof[T], error) {
	if e := firstError(prior, checkPositive("omega", omega), checkNonnegative("zeta", zeta)); e != nil {
		return nil, e
	}
	return &Sdof[T]{omega, zeta}, nil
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
