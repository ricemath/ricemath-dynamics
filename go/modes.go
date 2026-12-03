package dynamics

// ModesWorkLen returns 3*n*n scalar work slots for Modes. n is a matrix order,
// not a physical quantity; the product must fit in int. It returns no error.
func ModesWorkLen(n int) int { return 3 * n * n }

func cholesky[T Float](m, l []T, n int) error {
	clear(l)
	for j := 0; j < n; j++ {
		sum := T(0)
		for r := 0; r < j; r++ {
			v := l[j*n+r]
			sum = sum + T(v*v)
		}
		d := m[j*n+j] - sum
		if d <= 0 || isNaN(d) {
			return &NotPositiveDefiniteError{Column: j}
		}
		pivot := sqrt(d)
		l[j*n+j] = pivot
		for i := j + 1; i < n; i++ {
			sum = T(0)
			for r := 0; r < j; r++ {
				sum = sum + T(l[i*n+r]*l[j*n+r])
			}
			l[i*n+j] = (m[i*n+j] - sum) / pivot
		}
	}
	return nil
}

func symmetrize[T Float](a []T, n int) {
	for i := 0; i < n; i++ {
		for j := i + 1; j < n; j++ {
			v := (a[i*n+j] + a[j*n+i]) / 2
			a[i*n+j] = v
			a[j*n+i] = v
		}
	}
}

func transform[T Float](l, a []T, n int) {
	for j := 0; j < n; j++ {
		for i := 0; i < n; i++ {
			sum := T(0)
			for r := 0; r < i; r++ {
				sum = sum + T(l[i*n+r]*a[r*n+j])
			}
			a[i*n+j] = (a[i*n+j] - sum) / l[i*n+i]
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			sum := T(0)
			for r := 0; r < j; r++ {
				sum = sum + T(a[i*n+r]*l[j*n+r])
			}
			a[i*n+j] = (a[i*n+j] - sum) / l[j*n+j]
		}
	}
	symmetrize(a, n)
}

func rotateColumns[T Float](a []T, n, p, q int, c, s T) {
	for r := 0; r < n; r++ {
		x, y := a[r*n+p], a[r*n+q]
		a[r*n+p] = T(c*x) - T(s*y)
		a[r*n+q] = T(s*x) + T(c*y)
	}
}

func jacobiRotate[T Float](a, v []T, n, p, q int) {
	x := a[p*n+q]
	th := (a[q*n+q] - a[p*n+p]) / T(2*x)
	t := 1 / (abs(th) + sqrt(T(th*th)+1))
	if th < 0 {
		t = -t
	}
	c := 1 / sqrt(T(t*t)+1)
	s := t * c
	rotateColumns(a, n, p, q, c, s)
	for r := 0; r < n; r++ {
		x, y := a[p*n+r], a[q*n+r]
		a[p*n+r] = T(c*x) - T(s*y)
		a[q*n+r] = T(s*x) + T(c*y)
	}
	a[p*n+q] = 0
	a[q*n+p] = 0
	rotateColumns(v, n, p, q, c, s)
}

func jacobi[T Float](a, v []T, n int) error {
	clear(v)
	for i := 0; i < n; i++ {
		v[i*n+i] = 1
	}
	norm2 := T(0)
	for _, x := range a {
		norm2 = norm2 + T(x*x)
	}
	for sweep := 0; sweep < 30; sweep++ {
		off := T(0)
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				x := a[p*n+q]
				off = off + T(x*x)
			}
		}
		if off <= T(epsilon[T]()*epsilon[T]())*norm2 {
			return nil
		}
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				if a[p*n+q] != 0 {
					jacobiRotate(a, v, n, p, q)
				}
			}
		}
	}
	return &NotConvergedError{Sweeps: 30}
}

func finishModes[T Float](l, v []T, n int, omega2, phi []T) {
	for j := 0; j < n; j++ {
		for i := n - 1; i >= 0; i-- {
			sum := T(0)
			for r := i + 1; r < n; r++ {
				sum = sum + T(l[r*n+i]*phi[j*n+r])
			}
			phi[j*n+i] = (v[i*n+j] - sum) / l[i*n+i]
		}
	}
	for j := 1; j < n; j++ {
		for i := j; i > 0 && omega2[i] < omega2[i-1]; i-- {
			omega2[i], omega2[i-1] = omega2[i-1], omega2[i]
			for r := 0; r < n; r++ {
				phi[i*n+r], phi[(i-1)*n+r] = phi[(i-1)*n+r], phi[i*n+r]
			}
		}
	}
	for j := 0; j < n; j++ {
		mode := phi[j*n : (j+1)*n]
		largest := T(0)
		for _, x := range mode {
			largest = fmax(largest, abs(x))
		}
		for _, x := range mode {
			if 2*abs(x) >= largest {
				if x < 0 {
					for i := range mode {
						mode[i] = -mode[i]
					}
				}
				break
			}
		}
	}
}

// Modes solves K*phi=omega2*M*phi by Cholesky reduction and cyclic Jacobi,
// with phi_j^T*M*phi_j=1. Matrices are symmetric and row-major; phi[j*n+i]
// is component i of mode j. Frequencies squared rise, equal values keep order.
// Units are consistent: omega2 is (radians/time)^2; mass-normalized phi has
// units 1/sqrt(mass). The first component at least half the largest is positive.
// InvalidInputError checks positive representable n, finite k then m, and
// omega2, phi, work lengths. NotPositiveDefiniteError gives a bad mass pivot;
// NotConvergedError reports failure after 30 sweeps. Unused tails are preserved.
func Modes[T Float](k []T, m []T, n int, omega2 []T, phi []T, work []T) error {
	size, e := matrixSize(n)
	if e != nil || size > int(^uint(0)>>1)/3 {
		return &InvalidInputError{"n", "order must be positive and fit in usize"}
	}
	if e = matrixInput(k, size, "k", checkFinite[T]); e != nil {
		return e
	}
	if e = matrixInput(m, size, "m", checkFinite[T]); e != nil {
		return e
	}
	if e = bufferLen(omega2, n, "omega2"); e != nil {
		return e
	}
	if e = bufferLen(phi, size, "phi"); e != nil {
		return e
	}
	if e = bufferLen(work, ModesWorkLen(n), "work"); e != nil {
		return e
	}
	l, a, v := work[:size], work[size:2*size], work[2*size:3*size]
	if e = cholesky(m, l, n); e != nil {
		return e
	}
	copy(a, k[:size])
	transform(l, a, n)
	if e = jacobi(a, v, n); e != nil {
		return e
	}
	for j := 0; j < n; j++ {
		omega2[j] = a[j*n+j]
	}
	finishModes(l, v, n, omega2, phi[:size])
	return nil
}
