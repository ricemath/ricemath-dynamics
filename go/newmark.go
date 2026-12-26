package dynamics

import "cmp"

// Newmark steps u”+2*zeta*omega*u'+omega²*u=p with Newmark beta:
// u1=u+dt*v+dt²*((1/2-beta)*a+beta*a1), v1=v+dt*((1-gamma)*a+gamma*a1).
// p is force per mass, dt is time, init is [length,length/time]; out is [u,v,a].
// InvalidInputError checks positive finite gamma,beta,dt, nonempty finite p,
// finite u0,v0, out length, and finite omega², in order, before writing. Extra rows remain.
// sys must be valid. The caller supplies output; no memory is allocated.
func Newmark[T Float](sys *Sdof[T], gamma, beta, dt T, p []T, init [2]T, out [][3]T) error {
	if err := cmp.Or(checkPositive("gamma", gamma), checkPositive("beta", beta), checkPositive("dt", dt), checkLoad(p), checkFinite("u0", init[0]), checkFinite("v0", init[1]), inputCheck("out", "must have at least p.len() rows", len(out) >= len(p))); err != nil {
		return err
	}
	s, w2 := sys.Zeta*sys.Omega, sys.Omega*sys.Omega
	if !isFinite(w2) {
		return &InvalidInputError{"omega", "omega squared must be finite"}
	}
	u, v := init[0], init[1]
	a := p[0] - T(2*s*v) - T(w2*u)
	out[0] = [3]T{u, v, a}
	c1, c2, c3 := 1/(beta*dt*dt), 1/(beta*dt), 1/(2*beta)-1
	c4, c5, c6 := gamma/(beta*dt), gamma/beta-1, dt*(gamma/(2*beta)-1)
	kh := w2 + T(2*s*c4) + c1
	for i, load := range p[1:] {
		ph := load + (T(c1*u) + T(c2*v) + T(c3*a)) + T(2*s*(T(c4*u)+T(c5*v)+T(c6*a)))
		un := ph / kh
		an := T(c1*(un-u)) - T(c2*v) - T(c3*a)
		vn := v + T(dt*(T((1-gamma)*a)+T(gamma*an)))
		u, v, a = un, vn, an
		out[i+1] = [3]T{u, v, a}
	}
	return nil
}

// NewmarkBilinear steps a bilinear kinematic spring from rest using average
// acceleration. k=omega²; post-yield stiffness=hardening*k. Each step solves
// the elastic branch, then the signed plastic branch exactly when |trial|>yieldForce.
// p and yieldForce are force per mass; dt is time; out rows are [u,v,a,fs].
// InvalidInputError checks positive finite yield_force, finite hardening in [0,1],
// positive finite dt, nonempty finite p, and out length in order before writing.
// sys must be valid. Extra rows remain unchanged; no memory is allocated.
func NewmarkBilinear[T Float](sys *Sdof[T], yieldForce, hardening, dt T, p []T, out [][4]T) error {
	if err := cmp.Or(checkPositive("yield_force", yieldForce), checkFinite("hardening", hardening), inputCheck("hardening", "must be in [0, 1]", hardening >= 0 && hardening <= 1), checkPositive("dt", dt), checkLoad(p), inputCheck("out", "must have at least p.len() rows", len(out) >= len(p))); err != nil {
		return err
	}
	k, c := sys.Omega*sys.Omega, 2*sys.Zeta*sys.Omega
	c1, c2, c4 := 4/(dt*dt), 4/dt, 2/dt
	dynamic := c1 + T(c*c4)
	u, v, a, plastic := T(0), T(0), p[0], T(0)
	out[0] = [4]T{u, v, a, 0}
	for i, load := range p[1:] {
		ph := load + (T(c1*u) + T(c2*v) + a) + T(c*(T(c4*u)+v))
		offset := (1 - hardening) * k * plastic
		un := (ph + offset) / (dynamic + k)
		trial := k * (un - plastic)
		fs := T(k*un) - offset
		if abs(trial) > yieldForce {
			limit := yieldForce
			if trial < 0 {
				limit = -yieldForce
			}
			un = (ph - T((1-hardening)*limit)) / (dynamic + T(hardening*k))
			plastic = un - limit/k
			fs = T(hardening*k*un) + T((1-hardening)*limit)
		}
		an := T(c1*(un-u)) - T(c2*v) - a
		vn := v + T(dt*.5*(a+an))
		u, v, a = un, vn, an
		out[i+1] = [4]T{u, v, a, fs}
	}
	return nil
}

// MdofMatrices holds symmetric row-major matrices for M*a+C*v+K*u=p.
// M has mass units, C mass/time, K mass/time²; NewmarkMdof checks shapes,
// finite values and symmetry, and reports nonpositive Cholesky pivots.
type MdofMatrices[T Float] struct {
	M []T // Mass matrix, positive definite.
	C []T // Viscous damping matrix.
	K []T // Stiffness matrix.
}

// NewmarkMdofWorkLen returns 2*n*n+2*n scalar slots (no physical units).
// It saturates at the largest int on overflow or negative n, with no error.
func NewmarkMdofWorkLen(n int) int {
	maxInt := int(^uint(0) >> 1)
	if n < 0 || n == maxInt || n > maxInt/2/(n+1) {
		return maxInt
	}
	return 2 * n * (n + 1)
}

func mdofInput[T Float](name string, a []T, size int) error {
	if err := inputCheck(name, "incorrect length", len(a) == size); err != nil {
		return err
	}
	for _, x := range a {
		if err := checkFinite(name, x); err != nil {
			return err
		}
	}
	return nil
}

func mdofCheck[T Float](s MdofMatrices[T], n int, dt T, p []T, init [2][]T, work, out []T) error {
	if n <= 0 || NewmarkMdofWorkLen(n) == int(^uint(0)>>1) {
		return &InvalidInputError{"n", "invalid matrix order"}
	}
	for _, entry := range []struct {
		name   string
		values []T
	}{{"m", s.M}, {"c", s.C}, {"k", s.K}} {
		if err := mdofInput(entry.name, entry.values, n*n); err != nil {
			return err
		}
		for i, x := range entry.values {
			if x != entry.values[(i%n)*n+i/n] {
				return &InvalidInputError{entry.name, "must be symmetric"}
			}
		}
	}
	if err := checkPositive("dt", dt); err != nil {
		return err
	}
	if len(p) == 0 || len(p)%n != 0 {
		return &InvalidInputError{"p", "must contain complete nonempty rows"}
	}
	return cmp.Or(mdofInput("p", p, len(p)), mdofInput("u0", init[0], n), mdofInput("v0", init[1], n), inputCheck("work", "too short", len(work) >= NewmarkMdofWorkLen(n)), inputCheck("out", "too short", len(p) <= len(out)/3))
}

// NewmarkMdof solves M*a+C*v+K*u=p by average-acceleration Newmark,
// factoring M and K+2*C/dt+4*M/dt². dt is time; p has force units.
// init=[u0,v0] has length and length/time; out holds [u vector,v vector,a vector]
// per load row. Caller work/output tails remain unchanged; no memory is allocated.
// InvalidInputError checks n, matrices m,c,k (shape, finite, symmetry), dt,
// complete nonempty finite p, u0,v0, work,out lengths in order.
// NotPositiveDefiniteError identifies a nonpositive/NaN pivot of M or the
// effective matrix. All errors leave out unchanged. Matrices must not alias work/out.
func NewmarkMdof[T Float](matrices MdofMatrices[T], n int, dt T, p []T, init [2][]T, work, out []T) error {
	if err := mdofCheck(matrices, n, dt, p, init, work, out); err != nil {
		return err
	}
	nn := n * n
	mass, effective := work[:nn], work[nn:2*nn]
	rhs, acc := work[2*nn:2*nn+n], work[2*nn+n:NewmarkMdofWorkLen(n)]
	m, c, k := matrices.M, matrices.C, matrices.K
	b, d, e := 4/(dt*dt), 4/dt, 2/dt
	copy(mass, m)
	for i := range effective {
		effective[i] = k[i] + T(e*c[i]) + T(b*m[i])
	}
	if err := mdofFactor(mass, n); err != nil {
		return err
	}
	if err := mdofFactor(effective, n); err != nil {
		return err
	}
	for i := range acc {
		acc[i] = p[i] - mdofDot(c, init[1], n, i) - mdofDot(k, init[0], n, i)
	}
	mdofSolve(mass, n, acc)
	copy(out, init[0])
	copy(out[n:], init[1])
	copy(out[2*n:], acc)
	for offset := n; offset < len(p); offset += n {
		previous, row := out[3*(offset-n):3*offset], out[3*offset:3*(offset+n)]
		mdofStep(matrices, n, p[offset:offset+n], previous, row, rhs, effective, [3]T{b, d, e})
	}
	return nil
}

func mdofDot[T Float](a, x []T, n, i int) T {
	sum := T(0)
	for j := range n {
		sum += T(a[i*n+j] * x[j])
	}
	return sum
}

func mdofStep[T Float](s MdofMatrices[T], n int, load, previous, row, rhs, effective []T, coeff [3]T) {
	b, d, e := coeff[0], coeff[1], coeff[2]
	u, v, a := previous[:n], previous[n:2*n], previous[2*n:]
	for i := range n {
		force := load[i]
		for j := range n {
			force = force + T(s.M[i*n+j]*(T(b*u[j])+T(d*v[j])+a[j])) + T(s.C[i*n+j]*(T(e*u[j])+v[j]))
		}
		rhs[i] = force
	}
	mdofSolve(effective, n, rhs)
	copy(row, rhs)
	for j := range n {
		delta := row[j] - u[j]
		row[n+j] = T(e*delta) - v[j]
		row[2*n+j] = T(b*delta) - T(d*v[j]) - a[j]
	}
}

func mdofFactor[T Float](a []T, n int) error {
	for j := range n {
		sum := T(0)
		for r := 0; r < j; r++ {
			sum += T(a[j*n+r] * a[j*n+r])
		}
		pivot := a[j*n+j] - sum
		if pivot <= 0 || isNaN(pivot) {
			return &NotPositiveDefiniteError{Column: j}
		}
		diagonal := sqrt(pivot)
		a[j*n+j] = diagonal
		for i := j + 1; i < n; i++ {
			sum = 0
			for r := 0; r < j; r++ {
				sum += T(a[i*n+r] * a[j*n+r])
			}
			a[i*n+j] = (a[i*n+j] - sum) / diagonal
		}
	}
	return nil
}

func mdofSolve[T Float](a []T, n int, x []T) {
	for _, backward := range []bool{false, true} {
		for r := 0; r < n; r++ {
			i, start, end := r, 0, r
			if backward {
				i = n - 1 - r
				start, end = i+1, n
			}
			sum := T(0)
			for j := start; j < end; j++ {
				index := i*n + j
				if backward {
					index = j*n + i
				}
				sum += T(a[index] * x[j])
			}
			x[i] = (x[i] - sum) / a[i*n+i]
		}
	}
}
