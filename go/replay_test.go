package dynamics

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

type replayCase[T Float] struct {
	fields   []string
	raw, rec []float64
}

func must[V any](v V, e error) V { demand(e == nil, fmt.Sprint(e)); return v }

func number(text string) float64 {
	v, present, e := fixture.Float(text)
	return selectValue(must(v, e), math.NaN(), present)
}

func convert[T Float](raw []float64) []T {
	v := make([]T, len(raw))
	for i, x := range raw {
		v[i] = T(x)
	}
	return v
}

func (c *replayCase[T]) rawArg(i int) float64 {
	if i >= len(c.raw) {
		return math.NaN()
	}
	return c.raw[i]
}
func (c *replayCase[T]) arg(i int) T       { return T(c.rawArg(i)) }
func (c *replayCase[T]) args(from int) []T { return convert[T](c.raw[min(from, len(c.raw)):]) }
func (c *replayCase[T]) count(i int) int {
	n, e := strconv.ParseUint(strconv.FormatFloat(c.rawArg(i), 'f', -1, 64), 10, strconv.IntSize-1)
	return selectValue(int(n), 0, e == nil)
}
func (c *replayCase[T]) record(n int) []T { return convert[T](c.rec[:min(n, len(c.rec))]) }
func (c *replayCase[T]) short() bool {
	return c.fields[2] == "short_out" || c.fields[2] == "short_work"
}

type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64
}

func readReplay[T Float]() []replayCase[T] {
	recs := map[string][]float64{}
	for _, r := range must(fixture.Read("../tests/fixtures/records.tsv")).Rows {
		recs[r[0]] = must(fixture.Floats(r[1], ","))
	}
	name := selectValue("cases_f32.tsv", "cases.tsv", is32[T]())
	table := must(fixture.Read("../tests/fixtures/" + name))
	demand(strings.Join(table.Columns, ",") == "function,method,case,args,record,index,error,o,scale,k,x", "bad fixture columns")
	cases := make([]replayCase[T], 0, len(table.Rows))
	pairs := map[string]bool{}
	for _, r := range table.Rows {
		raw := must(fixture.Floats(selectValue(r[3], "-", r[3] != ""), ","))
		c := replayCase[T]{r, raw, recs[r[4]]}
		checkReplayCase(&c)
		cases = append(cases, c)
		pairs[r[0]+" "+r[1]] = true
	}
	for _, pair := range strings.Split("sdof mks,sdof period,free_response -,harmonic_response -,resonance_peak -,step_response -,rectangular_pulse_response -,ramp_step_response -,newmark average,newmark linear,central_difference -,piecewise_exact -,piecewise_peak -,response_spectrum -,rayleigh_coefficients -,rayleigh_ratio -,zeta_from_decay -,zeta_from_half_power -,modes -,participation -,srss -,cqc_correlation -,cqc -", ",") {
		demand(pairs[pair], "no rows of "+pair)
	}
	return cases
}

func checkReplayCase[T Float](c *replayCase[T]) {
	r := c.fields
	_ = must(strconv.ParseUint(r[5], 10, strconv.IntSize-1))
	demand(r[4] == "-" || len(c.rec) > 0, "no record "+r[4])
	o, scale, k := number(r[7]), number(r[8]), number(r[9])
	_ = number(r[10])
	demand(selectValue(k >= 16 && scale > 0 && isFinite(o), math.IsNaN(o) && math.IsNaN(k) && r[10] == "-", r[6] == "-"), "bad fixture bound/error row")
	_, _, _, _ = c.arg(0), c.args(1), c.record(c.count(0)), c.short()
}

func errorMatches(want string, e error) bool {
	var v *InvalidInputError
	return errors.As(e, &v) && want == "InvalidInput:"+v.Name || errors.Is(e, map[string]error{"Unstable": ErrUnstable, "NotPositiveDefinite": ErrNotPositiveDefinite, "NotConverged": ErrNotConverged}[want]) && e != nil
}

// replay preserves O: |y-o| <= k*eps*scale and X: |y-x| <= bound+|x-o|.
// Closures return whole vectors; one diagnostic collects every failed row/check.
func replay[T Float](errorf func(string, ...any), function, method string, f any) replayReport {
	var report replayReport
	var failures []string
	check := func(ok bool, at, message string) {
		if !ok {
			failures = append(failures, at+": "+message)
		}
	}
	eps := float64(epsilon[T]())
	for _, c := range readReplay[T]() {
		r := c.fields
		if r[0] != function || r[1] != method {
			continue
		}
		report.rows++
		at := strings.Join(r[:3], " ") + " record=" + r[4] + " index=" + r[5]
		values, e := callCase[T](&c, f)
		if r[6] != "-" {
			report.errorRows++
			check(errorMatches(r[6], e), at, fmt.Sprintf("want %s, got %v", r[6], e))
			continue
		}
		index := int(number(r[5]))
		if e != nil || index >= len(values) {
			check(false, at, fmt.Sprintf("missing value or error %v", e))
			continue
		}
		y, o, scale, k := float64(values[index]), number(r[7]), number(r[8]), number(r[9])
		bound := k * eps * scale
		delta := math.Abs(y - o)
		report.worst = math.Max(report.worst, delta/(eps*scale))
		check(delta <= bound && !math.IsNaN(y), at, fmt.Sprintf("route O got %g oracle %g error %g bound %g", y, o, delta, bound))
		if r[10] != "-" {
			report.xRows++
			x := number(r[10])
			check(math.Abs(y-x) <= bound+math.Abs(x-o), at, fmt.Sprintf("route X got %g x %g", y, x))
		}
	}
	check(report.rows > 0, function+" "+method, "no rows")
	if len(failures) > 0 {
		errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

// callCase adapts constructors, scalar responses and sampled histories to whole vectors.
func callCase[T Float](c *replayCase[T], function any) ([]T, error) {
	switch f := function.(type) {
	case func(T, T) (*Sdof[T], error):
		return systemValues(f(c.arg(0), c.arg(1)))
	case func(T, T, T) (*Sdof[T], error):
		return systemValues(f(c.arg(0), c.arg(1), c.arg(2)))
	case func(*replayCase[T]) ([]T, error):
		return f(c)
	}
	s, e := NewSdof(c.arg(0), c.arg(1))
	if e != nil {
		return nil, e
	}
	switch f := function.(type) {
	case func(*Sdof[T], T, T, T) ([3]T, error):
		out, err := f(s, c.arg(2), c.arg(3), c.arg(4))
		return out[:], err
	case func(*Sdof[T], T, []T, [2]T, [][3]T) error:
		n := c.count(5)
		out := make([][3]T, selectValue(max(0, n-1), n, c.short()))
		e = f(s, c.arg(2), c.record(n), [2]T{c.arg(3), c.arg(4)}, out)
		var flat []T
		for _, row := range out {
			flat = append(flat, row[:]...)
		}
		return flat, e
	default:
		panic("unsupported replay argument shape")
	}
}

func demand(ok bool, message string) {
	if !ok {
		panic(message)
	}
}
