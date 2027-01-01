package dynamics

import (
	"math"
	"strconv"
)

// Measured is a value with its standard deviation (the unit of the value; for a
// temperature a difference). StdDev 0 is an exact input.
type Measured[T Float] struct{ Value, StdDev T }

// Exact returns a Measured with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind is the kind of a Warning.
type WarningKind int

// NearLimit means: nominal +/- 2 standard deviations of an input leaves its range, or a
// corner of the function is within that distance.
const NearLimit WarningKind = iota

// Warning names the input that is near a limit.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String gives "near_limit: input".
func (w Warning) String() string { return "near_limit: " + w.Input }

// UnavailableError is the reason that an output has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
// Input is empty when the error comes from a check before an input is named.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// NewMeasured checks the standard deviation (finite, not negative).
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{value, stdDev}, nil
}

// Uncertain is one output with its standard deviation. A warning is in Warning
// (nil when none). An unavailable output has NaN in Value and StdDev and the
// reason in Err.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
	Err           *UnavailableError
}

// String shows "value +/- std_dev" and the warning, or the reason.
func (u Uncertain[T]) String() string {
	if u.Err != nil {
		return u.Err.Error()
	}
	bits := selectValue(32, 64, is32[T]())
	s := strconv.FormatFloat(float64(u.Value), 'g', -1, bits) + " +/- " +
		strconv.FormatFloat(float64(u.StdDev), 'g', -1, bits)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is the result of a Propagate form: each output and its gradient
// (all zeros for an unavailable output).
type Propagated[T Float] struct {
	Outputs   []Uncertain[T]
	Gradients [][]T
}

func unavailable[T Float](reason string) Uncertain[T] {
	n := T(math.NaN())
	return Uncertain[T]{Value: n, StdDev: n, Err: &UnavailableError{reason}}
}

func near(input string) *Warning { return &Warning{NearLimit, input} }

func first(list ...*Warning) *Warning {
	for _, w := range list {
		if w != nil {
			return w
		}
	}
	return nil
}

// low warns when v-2s leaves the lower bound 0 (open: the bound is outside).
func low(name string, v, s float64, open bool) *Warning {
	x := v - 2*s
	if selectValue(x <= 0, x < 0, open) {
		return near(name)
	}
	return nil
}

func toF64s[T Float](v []T) []float64 {
	o := make([]float64, len(v))
	for i, x := range v {
		o[i] = float64(x)
	}
	return o
}

func splitMeasured[T Float](m ...Measured[T]) (values, std []T) {
	for _, x := range m {
		values = append(values, x.Value)
		std = append(std, x.StdDev)
	}
	return values, std
}

// prepared holds the checked deviations and correlation matrix of a call.
type prepared struct {
	u []float64
	r [][]float64
}

func prepare[T Float](values, std []T, names []string, corr [][]T) (prepared, error) {
	n := len(names)
	if len(values) != n || len(std) != n {
		return prepared{}, &InvalidInputError{"std_dev", "needs one number for each input"}
	}
	u := make([]float64, n)
	for i, s := range std {
		if !isFinite(s) || s < 0 {
			return prepared{}, &BadStdDevError{names[i]}
		}
		u[i] = float64(s)
	}
	if corr == nil {
		return prepared{u: u}, nil
	}
	r, e := checkCorrelation(corr, n)
	return prepared{u, r}, e
}

func notFinite(x float64) bool { return math.IsNaN(x) || math.IsInf(x, 0) }

func checkCorrelation[T Float](corr [][]T, n int) ([][]float64, error) {
	bad := func(reason string) error { return &BadCorrelationError{reason} }
	if len(corr) != n {
		return nil, bad("has the wrong size")
	}
	m := make([][]float64, n)
	for i, row := range corr {
		if len(row) != n {
			return nil, bad("has the wrong size")
		}
		m[i] = toF64s(row)
	}
	tol := 1e-12 * float64(n+1)
	for i := range n {
		if notFinite(m[i][i]) || math.Abs(m[i][i]-1) > tol {
			return nil, bad("has a diagonal other than 1")
		}
		for j := range i {
			a, b := m[i][j], m[j][i]
			if notFinite(a) || notFinite(b) || math.Abs(a-b) > tol {
				return nil, bad("is not symmetric")
			}
		}
	}
	if !positiveSemidefinite(m, tol) {
		return nil, bad("is not positive semidefinite")
	}
	return m, nil
}

// positiveSemidefinite is a Cholesky with a tolerance: a column with a zero
// pivot must have a zero remainder.
func positiveSemidefinite(m [][]float64, tol float64) bool {
	n := len(m)
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := range n {
		d := m[j][j]
		for k := range j {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return false
		}
		piv := 0.0
		if d > tol {
			piv = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := m[i][j]
			for k := range j {
				s -= l[i][k] * l[j][k]
			}
			if piv == 0 {
				if math.Abs(s) > 1e-9 {
					return false
				}
			} else {
				l[i][j] = s / piv
			}
		}
		l[j][j] = piv
	}
	return true
}

// variance is sum g_i g_j u_i u_j r_ij (identity when r is nil).
func variance(g, u []float64, r [][]float64) float64 {
	sum := 0.0
	if r == nil {
		for i := range g {
			sum += (g[i] * u[i]) * (g[i] * u[i])
		}
		return sum
	}
	for i := range g {
		row := 0.0
		for j := range g {
			if u[i] != 0 && u[j] != 0 && r[i][j] != 0 {
				row += g[i] * g[j] * u[i] * u[j] * r[i][j]
			}
		}
		sum += row
	}
	return sum
}

func standardDeviation(g, u []float64, r [][]float64) float64 {
	v := variance(g, u, r)
	if !math.IsNaN(v) && !math.IsInf(v, 0) {
		return math.Sqrt(math.Max(v, 0))
	}
	m := 0.0
	for i := range g {
		m = math.Max(m, math.Abs(g[i]*u[i]))
	}
	if math.IsInf(m, 0) || m == 0 {
		return math.Inf(1)
	}
	sum := 0.0
	if r == nil {
		for i := range g {
			q := (g[i] * u[i]) / m
			sum += q * q
		}
	} else {
		for i := range g {
			row := 0.0
			for j := range g {
				if u[i] != 0 && u[j] != 0 && r[i][j] != 0 {
					row += ((g[i] * u[i]) / m) * ((g[j] * u[j]) / m) * r[i][j]
				}
			}
			sum += row
		}
	}
	return m * math.Sqrt(math.Max(sum, 0))
}

// field makes one output from its value, gradient, deviations and warning. It
// has a reason (and a zero gradient) when the gradient or the deviation is not
// finite.
func field[T Float](value T, grad []float64, p prepared, w *Warning) (out Uncertain[T], gradT []T) {
	zero := make([]T, len(grad))
	for _, g := range grad {
		if notFinite(g) {
			return unavailable[T]("the slope of the output is not finite at this point"), zero
		}
	}
	sd := standardDeviation(grad, p.u, p.r)
	if notFinite(sd) {
		return unavailable[T]("the standard deviation is not finite"), zero
	}
	g := make([]T, len(grad))
	for i, x := range grad {
		g[i] = T(x)
	}
	return Uncertain[T]{Value: value, StdDev: T(sd), Warning: w}, g
}

// single makes the Propagated of a function with one output; an unavailable
// output is an error.
func single[T Float](value T, grad []float64, p prepared, w *Warning) (Propagated[T], error) {
	o, g := field(value, grad, p, w)
	if o.Err != nil {
		return Propagated[T]{}, o.Err
	}
	return Propagated[T]{[]Uncertain[T]{o}, [][]T{g}}, nil
}

// many makes the Propagated of a function with several outputs from the plain
// values and the gradients; pole gives the reason when every output is
// unavailable. It is an error when no output is available.
func many[T Float](values []T, grads [][]float64, p prepared, w *Warning, pole string) (Propagated[T], error) {
	out := Propagated[T]{Outputs: make([]Uncertain[T], len(values)), Gradients: make([][]T, len(values))}
	var firstErr *UnavailableError
	available := false
	for i, v := range values {
		if pole != "" {
			out.Outputs[i], out.Gradients[i] = unavailable[T](pole), make([]T, len(grads[i]))
		} else {
			out.Outputs[i], out.Gradients[i] = field(v, grads[i], p, w)
		}
		if out.Outputs[i].Err == nil {
			available = true
		} else if firstErr == nil {
			firstErr = out.Outputs[i].Err
		}
	}
	if !available {
		return Propagated[T]{}, firstErr
	}
	return out, nil
}
