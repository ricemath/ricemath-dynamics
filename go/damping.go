package dynamics

import "math"

// RayleighCoefficients returns [a0,a1] for C=a0*M+a1*K, in inverse time and
// time. With d=(omegaJ-omegaI)*(omegaJ+omegaI), a0=2*omegaI*omegaJ*
// (zetaI*omegaJ-zetaJ*omegaI)/d and a1=2*(zetaJ*omegaJ-zetaI*omegaI)/d.
// InvalidInputError checks positive finite frequencies (radians/time), distinct
// omega_j, then nonnegative finite dimensionless zeta_i and zeta_j, in that order.
func RayleighCoefficients[T Float](omegaI T, omegaJ T, zetaI T, zetaJ T) ([2]T, error) {
	if e := checkPositive("omega_i", omegaI); e != nil {
		return [2]T{}, e
	}
	if e := checkPositive("omega_j", omegaJ); e != nil {
		return [2]T{}, e
	}
	if omegaJ == omegaI {
		return [2]T{}, &InvalidInputError{"omega_j", "must differ from omega_i"}
	}
	if e := checkNonnegative("zeta_i", zetaI); e != nil {
		return [2]T{}, e
	}
	if e := checkNonnegative("zeta_j", zetaJ); e != nil {
		return [2]T{}, e
	}
	d := T((omegaJ - omegaI) * (omegaJ + omegaI))
	a0 := T(T(T(2*omegaI)*omegaJ)*T(T(zetaI*omegaJ)-T(zetaJ*omegaI))) / d
	a1 := T(2*T(T(zetaJ*omegaJ)-T(zetaI*omegaI))) / d
	return [2]T{a0, a1}, nil
}

// RayleighRatio returns dimensionless a0/(2*omega)+a1*omega/2.
// a0 has units 1/time, a1 time, omega radians/time. InvalidInputError checks
// finite a0, finite a1, then positive finite omega. Negative coefficients are valid.
func RayleighRatio[T Float](a0 T, a1 T, omega T) (T, error) {
	if e := checkFinite("a0", a0); e != nil {
		return 0, e
	}
	if e := checkFinite("a1", a1); e != nil {
		return 0, e
	}
	if e := checkPositive("omega", omega); e != nil {
		return 0, e
	}
	return T(a0/T(2*omega)) + T(T(a1*omega)/2), nil
}

// ZetaFromDecay returns dimensionless delta/hypot(2*pi,delta), where
// delta=ln(uFirst/uLast)/cycles. Peaks use the same displacement unit.
// InvalidInputError checks finite positive u_first, then u_last<=u_first,
// then cycles>=1, in that order.
func ZetaFromDecay[T Float](uFirst T, uLast T, cycles uint32) (T, error) {
	if e := checkPositive("u_first", uFirst); e != nil {
		return 0, e
	}
	if e := checkPositive("u_last", uLast); e != nil {
		return 0, e
	}
	if uLast > uFirst {
		return 0, &InvalidInputError{"u_last", "must not exceed u_first"}
	}
	if cycles == 0 {
		return 0, &InvalidInputError{"cycles", "must be at least 1"}
	}
	delta := ln(uFirst/uLast) / T(cycles)
	return delta / hypot(T(2*math.Pi), delta), nil
}

// ZetaFromHalfPower returns dimensionless sin(atan2((f2-f1)*(f2+f1),
// f1*f1+f2*f2)/2). Frequencies use any consistent unit.
// InvalidInputError checks finite positive f1, then finite f2>f1.
func ZetaFromHalfPower[T Float](f1 T, f2 T) (T, error) {
	if e := checkPositive("f1", f1); e != nil {
		return 0, e
	}
	if e := checkPositive("f2", f2); e != nil {
		return 0, e
	}
	if f2 <= f1 {
		return 0, &InvalidInputError{"f2", "must exceed f1"}
	}
	return sin(atan2(T((f2-f1)*(f2+f1)), T(f1*f1)+T(f2*f2)) / 2), nil
}

func matrixSize(n int) (int, error) {
	if n <= 0 || n > int(^uint(0)>>1)/n {
		return 0, &InvalidInputError{"n", "invalid order"}
	}
	return n * n, nil
}

func bufferLen[T Float](a []T, size int, name string) error {
	if len(a) < size {
		return &InvalidInputError{name, "slice is too short"}
	}
	return nil
}

func matrixInput[T Float](a []T, size int, name string, check func(string, T) error) error {
	if e := bufferLen(a, size, name); e != nil {
		return e
	}
	for _, v := range a[:size] {
		if e := check(name, v); e != nil {
			return e
		}
	}
	return nil
}

// RayleighDampingMatrix writes row-major C=a0*M+a1*K, with damping units
// mass/time. InvalidInputError checks n, a0, a1, m, k, c in that order.
// Only finite inputs and sufficient slice lengths are required; errors preserve c.
func RayleighDampingMatrix[T Float](a0 T, a1 T, m []T, k []T, n int, c []T) error {
	size, e := matrixSize(n)
	if e != nil {
		return e
	}
	if e = checkFinite("a0", a0); e != nil {
		return e
	}
	if e = checkFinite("a1", a1); e != nil {
		return e
	}
	if e = matrixInput(m, size, "m", checkFinite[T]); e != nil {
		return e
	}
	if e = matrixInput(k, size, "k", checkFinite[T]); e != nil {
		return e
	}
	if e = bufferLen(c, size, "c"); e != nil {
		return e
	}
	for i := 0; i < size; i++ {
		c[i] = T(a0*m[i]) + T(a1*k[i])
	}
	return nil
}

// ModalDampingMatrix writes C=(M*Phi)*diag(2*zeta*sqrt(omega2))*(M*Phi)^T,
// in mass/time units. Modes use phi[j*n+i], omega2 uses (radians/time)^2.
// InvalidInputError checks n, finite m and phi, positive omega2, nonnegative
// zeta, then work and c lengths. Errors preserve both buffers; tails stay intact.
func ModalDampingMatrix[T Float](m []T, phi []T, omega2 []T, zeta []T, n int, work []T, c []T) error {
	size, e := matrixSize(n)
	if e != nil {
		return e
	}
	if e = matrixInput(m, size, "m", checkFinite[T]); e != nil {
		return e
	}
	if e = matrixInput(phi, size, "phi", checkFinite[T]); e != nil {
		return e
	}
	if e = matrixInput(omega2, n, "omega2", checkPositive[T]); e != nil {
		return e
	}
	if e = matrixInput(zeta, n, "zeta", checkNonnegative[T]); e != nil {
		return e
	}
	if e = bufferLen(work, size, "work"); e != nil {
		return e
	}
	if e = bufferLen(c, size, "c"); e != nil {
		return e
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			sum := T(0)
			for r := 0; r < n; r++ {
				sum = T(m[i*n+r]*phi[j*n+r]) + sum
			}
			work[i*n+j] = sum
		}
	}
	for i := 0; i < n; i++ {
		for l := 0; l < n; l++ {
			sum := T(0)
			for j := 0; j < n; j++ {
				sum = T(T(work[i*n+j]*T(T(2*zeta[j])*sqrt(omega2[j])))*work[l*n+j]) + sum
			}
			c[i*n+l] = sum
		}
	}
	symmetrize(c, n)
	return nil
}

// ModalDampingRatios writes dimensionless phi_j^T*C*phi_j/(2*sqrt(omega2_j)).
// C uses mass/time, mass-normalized phi uses phi[j*n+i], omega2 is frequency squared.
// InvalidInputError checks n, finite c and phi, positive omega2, then zeta length.
// Errors preserve zeta; unused tails stay intact.
func ModalDampingRatios[T Float](c []T, phi []T, omega2 []T, n int, zeta []T) error {
	size, e := matrixSize(n)
	if e != nil {
		return e
	}
	if e = matrixInput(c, size, "c", checkFinite[T]); e != nil {
		return e
	}
	if e = matrixInput(phi, size, "phi", checkFinite[T]); e != nil {
		return e
	}
	if e = matrixInput(omega2, n, "omega2", checkPositive[T]); e != nil {
		return e
	}
	if e = bufferLen(zeta, n, "zeta"); e != nil {
		return e
	}
	for j := 0; j < n; j++ {
		sum := T(0)
		for i := 0; i < n; i++ {
			cp := T(0)
			for l := 0; l < n; l++ {
				cp = T(c[i*n+l]*phi[j*n+l]) + cp
			}
			sum = T(phi[j*n+i]*cp) + sum
		}
		zeta[j] = sum / T(2*sqrt(omega2[j]))
	}
	return nil
}
