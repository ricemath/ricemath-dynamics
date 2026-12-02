package dynamics

import (
	"cmp"
	"math"
)

// Sdof describes u” + 2 Zeta Omega u' + Omega² u = p; Omega is radians/time, Zeta dimensionless.
type Sdof[T Float] struct{ Omega, Zeta T }

// NewSdof checks positive finite omega (radians/time), then nonnegative finite zeta; errors are InvalidInputError.
func NewSdof[T Float](omega, zeta T) (*Sdof[T], error) { return checkedSdof(omega, zeta, nil) }

// SdofFromPeriod uses omega=2*pi/period (time units); invalid period/zeta or overflow returns InvalidInputError.
func SdofFromPeriod[T Float](period, zeta T) (*Sdof[T], error) {
	return checkedSdof(fromF64[T](2*math.Pi)/period, zeta, cmp.Or(checkPositive("period", period), checkNonnegative("zeta", zeta)))
}

// SdofFromMassStiffness uses omega=sqrt(k/m), zeta=c/(2*sqrt(k)*sqrt(m)).
// Units: mass, force/length, force*time/length; InvalidInputError checks m,k,c then computed omega,zeta.
func SdofFromMassStiffness[T Float](m, k, c T) (*Sdof[T], error) {
	return checkedSdof(sqrt(k/m), c/(2*(sqrt(k)*sqrt(m))), cmp.Or(checkPositive("m", m), checkPositive("k", k), checkNonnegative("c", c)))
}

func checkedSdof[T Float](omega, zeta T, prior error) (*Sdof[T], error) {
	e := cmp.Or(prior, checkPositive("omega", omega), checkNonnegative("zeta", zeta))
	return selectValue(&Sdof[T]{omega, zeta}, nil, e == nil), e
}

// Period returns 2 pi / Omega in time units; it cannot fail for a valid system.
func (s *Sdof[T]) Period() T { return fromF64[T](2*math.Pi) / s.Omega }

// DampedOmega returns Omega*sqrt((1-Zeta)(1+Zeta)) in radians/time when Zeta<1, else zero; no errors.
func (s *Sdof[T]) DampedOmega() T {
	return selectValue(s.Omega*sqrt((1-s.Zeta)*(1+s.Zeta)), 0, s.Zeta < 1)
}
