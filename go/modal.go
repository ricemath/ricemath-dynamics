package dynamics

import "cmp"

// ModalBasis holds mass-normalized modes: Phi[j*N+i] is component i of mode j.
// Omega2 uses (radians/time)^2; Phi uses 1/sqrt(mass), Gamma uses sqrt(mass).
// Consumers require N positive, positive Omega2 and finite Phi and Gamma;
// invalid data produces InvalidInputError when a modal function reads the basis.
type ModalBasis[T Float] struct {
	Omega2 []T
	Phi    []T
	N      int
	Gamma  []T
}

func modalSize(n int, name string) (int, error) {
	if n <= 0 {
		return 0, &InvalidInputError{"n", "must be at least 1"}
	}
	if n > int(^uint(0)>>1)/n {
		return 0, &InvalidInputError{name, "matrix too large"}
	}
	return n * n, nil
}

// Participation returns [gamma,effective mass], gamma=(phi^T*M*iota)/(phi^T*M*phi),
// effective mass=gamma*(phi^T*M*iota). M is row-major; gamma follows the shape
// normalization and effective mass has mass units. InvalidInputError checks n,
// matrix size, finite prefixes m, phi, iota, then positive modal mass (name phi).
func Participation[T Float](m []T, n int, phi []T, influence []T) ([2]T, error) {
	nn, e := modalSize(n, "m")
	if e != nil {
		return [2]T{}, e
	}
	if e = cmp.Or(matrixInput(m, nn, "m", checkFinite[T]), matrixInput(phi, n, "phi", checkFinite[T]), matrixInput(influence, n, "iota", checkFinite[T])); e != nil {
		return [2]T{}, e
	}
	ln, mn := T(0), T(0)
	for i := 0; i < n; i++ {
		mi, mf := T(0), T(0)
		for j := 0; j < n; j++ {
			mi += T(m[i*n+j] * influence[j])
			mf += T(m[i*n+j] * phi[j])
		}
		ln += T(phi[i] * mi)
		mn += T(phi[i] * mf)
	}
	if mn <= 0 {
		return [2]T{}, &InvalidInputError{"phi", "modal mass must be positive"}
	}
	g := ln / mn
	return [2]T{g, g * ln}, nil
}

func modalResponseScale[T Float](r []T) (T, error) {
	if len(r) == 0 {
		return 0, &InvalidInputError{"r", "must not be empty"}
	}
	big := T(0)
	for _, v := range r {
		if e := checkFinite("r", v); e != nil {
			return 0, e
		}
		big = fmax(big, abs(v))
	}
	return big, nil
}

// Srss returns sqrt(sum r_i^2) in the response unit, scaling before squaring.
// InvalidInputError named r rejects empty or nonfinite responses; signs are allowed.
func Srss[T Float](r []T) (T, error) {
	big, e := modalResponseScale(r)
	if e != nil || big == 0 {
		return 0, e
	}
	acc := T(0)
	for _, v := range r {
		q := v / big
		acc += T(q * q)
	}
	return sqrt(acc) * big, nil
}

func modalCorrelation[T Float](b, z T) T {
	d := (1 - b) * (1 + b)
	num := 8 * z * z * (1 + b) * (b * sqrt(b))
	return num / (T(d*d) + T(4*z*z*b*((1+b)*(1+b))))
}

// CqcCorrelation returns dimensionless 8*zeta^2*(1+beta)*beta^1.5 /
// ((1-beta^2)^2+4*zeta^2*beta*(1+beta)^2), beta=omega_j/omega_i.
// InvalidInputError checks finite positive beta, then finite positive zeta.
func CqcCorrelation[T Float](beta T, zeta T) (T, error) {
	if e := cmp.Or(checkPositive("beta", beta), checkPositive("zeta", zeta)); e != nil {
		return 0, e
	}
	return modalCorrelation(beta, zeta), nil
}

// Cqc returns sqrt(max(sum_ij rho_ij*r_i*r_j,0)) in the response unit,
// scaling before squaring. Omega is circular frequency in radians/time.
// InvalidInputError checks nonempty finite r, matching positive finite omega,
// then positive finite dimensionless zeta, including for all-zero responses.
func Cqc[T Float](r []T, omega []T, zeta T) (T, error) {
	big, e := modalResponseScale(r)
	if e != nil {
		return 0, e
	}
	if len(omega) != len(r) {
		return 0, &InvalidInputError{"omega", "length must equal r length"}
	}
	for _, w := range omega {
		if e = checkPositive("omega", w); e != nil {
			return 0, e
		}
	}
	if e = checkPositive("zeta", zeta); e != nil {
		return 0, e
	}
	if big == 0 {
		return 0, nil
	}
	acc := T(0)
	for i, ri := range r {
		qi := ri / big
		for j, rj := range r {
			qj := rj / big
			acc += T(modalCorrelation(omega[j]/omega[i], zeta) * qi * qj)
		}
	}
	return sqrt(fmax(acc, 0)) * big, nil
}

func modalHistoryChecks[T Float](b ModalBasis[T], z T, ag []T, dt T, dof int, work [][3]T, out []T) error {
	// Unlike FRF, history checks the omega2 prefix before the square of N.
	if b.N <= 0 {
		return &InvalidInputError{"n", "must be at least 1"}
	}
	if e := bufferLen(b.Omega2, b.N, "omega2"); e != nil {
		return e
	}
	nn, e := modalSize(b.N, "phi")
	if e != nil {
		return e
	}
	if e = cmp.Or(bufferLen(b.Phi, nn, "phi"), bufferLen(b.Gamma, b.N, "gamma"), inputCheck("ag", "must not be empty", len(ag) > 0), inputCheck("work", "must have at least one row per sample", len(work) >= len(ag)), bufferLen(out, len(ag), "out")); e != nil {
		return e
	}
	if e = matrixInput(b.Omega2, b.N, "omega2", checkPositive[T]); e != nil {
		return e
	}
	if dof < 0 || dof >= b.N {
		return &InvalidInputError{"dof", "must be less than n"}
	}
	return cmp.Or(matrixInput(b.Phi, nn, "phi", checkFinite[T]), matrixInput(b.Gamma, b.N, "gamma", checkFinite[T]), checkNonnegative("zeta", z), checkGroundRecord(ag), checkPositive("dt", dt))
}

// ModalTimeHistory writes -sum_j Phi[j*N+dof]*Gamma[j]*D_j from rest,
// where D_j is the PiecewiseExact response to ag at sqrt(Omega2[j]).
// Ag is acceleration, dt is time and out is relative displacement. Work and out
// need one row per sample; tails remain unchanged. InvalidInputError checks n,
// omega2 length, matrix size, phi/gamma lengths, ag nonempty, work/out lengths,
// positive omega2, dof, finite phi/gamma, nonnegative zeta, finite ag, positive dt.
func ModalTimeHistory[T Float](basis ModalBasis[T], zeta T, ag []T, dt T, dof int, work [][3]T, out []T) error {
	if e := modalHistoryChecks(basis, zeta, ag, dt, dof, work, out); e != nil {
		return e
	}
	clear(out[:len(ag)])
	for j := 0; j < basis.N; j++ {
		sys, e := NewSdof(sqrt(basis.Omega2[j]), zeta)
		if e != nil {
			return e
		}
		if e = PiecewiseExact(sys, dt, ag, [2]T{}, work); e != nil {
			return e
		}
		factor := basis.Phi[j*basis.N+dof] * basis.Gamma[j]
		for i := range ag {
			out[i] -= T(factor * work[i][0])
		}
	}
	return nil
}

// ModalForceFrf writes sum_j phi_j*(phi_j^T*force)/(omega_j^2-w^2+i*2*zeta*omega_j*w)
// as [real,imag] for exp(i*w*t). Force has force units, w is radians/time and
// out is displacement. InvalidInputError checks n, matrix size, omega2/phi/force
// and out lengths, positive finite omega2, finite phi/force, nonnegative finite
// zeta and w, then undamped resonance (w). Errors preserve out; tails remain.
func ModalForceFrf[T Float](omega2 []T, phi []T, n int, zeta T, force []T, w T, out [][2]T) error {
	return modalRunFrf(ModalBasis[T]{omega2, phi, n, force}, zeta, w, out, false)
}

// ModalGroundFrf writes -sum_j phi_j*gamma_j/(omega_j^2-w^2+i*2*zeta*omega_j*w)
// as [real,imag] of relative displacement per unit acceleration, in time^2.
// W is radians/time. InvalidInputError checks n, matrix size, omega2/phi/gamma
// and out lengths, positive finite omega2, finite phi/gamma, nonnegative finite
// zeta and w, then undamped resonance (w). Errors preserve out; tails remain.
func ModalGroundFrf[T Float](basis ModalBasis[T], zeta T, w T, out [][2]T) error {
	return modalRunFrf(basis, zeta, w, out, true)
}

func modalFrfChecks[T Float](b ModalBasis[T], z, w T, out [][2]T, load string) error {
	nn, e := modalSize(b.N, "phi")
	if e != nil {
		return e
	}
	if e = cmp.Or(bufferLen(b.Omega2, b.N, "omega2"), bufferLen(b.Phi, nn, "phi"), bufferLen(b.Gamma, b.N, load), inputCheck("out", "slice too short", len(out) >= b.N)); e != nil {
		return e
	}
	if e = cmp.Or(matrixInput(b.Omega2, b.N, "omega2", checkPositive[T]), matrixInput(b.Phi, nn, "phi", checkFinite[T]), matrixInput(b.Gamma, b.N, load, checkFinite[T]), checkNonnegative("zeta", z), checkNonnegative("w", w)); e != nil {
		return e
	}
	for _, v := range b.Omega2[:b.N] {
		if z == 0 && (sqrt(v)-w)*(sqrt(v)+w) == 0 {
			return &InvalidInputError{"w", "undamped resonance"}
		}
	}
	return nil
}

func modalRunFrf[T Float](b ModalBasis[T], z, w T, out [][2]T, ground bool) error {
	if e := modalFrfChecks(b, z, w, out, selectValue("gamma", "force", ground)); e != nil {
		return e
	}
	clear(out[:b.N])
	for j := 0; j < b.N; j++ {
		shape := b.Phi[j*b.N : (j+1)*b.N]
		load := -b.Gamma[j]
		if !ground {
			load = 0
			for i, p := range shape {
				load += T(p * b.Gamma[i])
			}
		}
		wj := sqrt(b.Omega2[j])
		d := (wj - w) * (wj + w)
		q := 2 * z * wj * w
		s := 1 / hypot(d, q)
		re, im := d*s*s, -q*s*s
		for i, p := range shape {
			out[i][0] += T(p * load * re)
			out[i][1] += T(p * load * im)
		}
	}
	return nil
}
