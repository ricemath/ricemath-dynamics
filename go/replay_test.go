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

func must[V any](v V, e error) V {
	if e != nil {
		panic(e)
	}
	return v
}

func number(text string) float64 {
	if text == "-" {
		return math.NaN()
	}
	return must(strconv.ParseFloat(text, 64))
}

func convert[T Float](raw []float64) []T {
	v := make([]T, len(raw))
	for i, x := range raw {
		v[i] = T(x)
	}
	return v
}

func (c *replayCase[T]) arg(i int) T {
	if i >= len(c.raw) {
		return T(math.NaN())
	}
	return T(c.raw[i])
}
func (c *replayCase[T]) args(from int) []T { return convert[T](c.raw[min(from, len(c.raw)):]) }
func (c *replayCase[T]) count(i int) int {
	if i >= len(c.raw) {
		return 0
	}
	v := c.raw[i]
	if v < 0 || v != math.Trunc(v) || v >= float64(int(^uint(0)>>1)) || math.IsNaN(v) {
		return 0
	}
	return int(v)
}
func (c *replayCase[T]) record(n int) []T { return convert[T](c.rec[:min(n, len(c.rec))]) }
func (c *replayCase[T]) short() bool {
	return c.fields[2] == "short_out" || c.fields[2] == "short_work"
}

type (
	replayReport struct {
		rows, errorRows, xRows int
		worst                  float64
	}
	replayReporter interface {
		Helper()
		Errorf(string, ...any)
	}
	replaySink struct{ messages []string }
)

func (*replaySink) Helper() {}
func (s *replaySink) Errorf(f string, a ...any) {
	s.messages = append(s.messages, fmt.Sprintf(f, a...))
}

func readReplay[T Float]() []replayCase[T] {
	recs := map[string][]float64{}
	for _, r := range must(fixture.Read("../tests/fixtures/records.tsv")).Rows {
		recs[r[0]] = must(fixture.Floats(r[1], ","))
	}
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table := must(fixture.Read("../tests/fixtures/" + name))
	if strings.Join(table.Columns, ",") != "function,method,case,args,record,index,error,o,scale,k,x" {
		panic("bad fixture columns")
	}
	cases := make([]replayCase[T], 0, len(table.Rows))
	pairs := map[string]bool{}
	for _, r := range table.Rows {
		raw := []float64{}
		if r[3] != "" {
			raw = must(fixture.Floats(r[3], ","))
		}
		c := replayCase[T]{r, raw, recs[r[4]]}
		checkReplayCase(&c)
		cases = append(cases, c)
		pairs[r[0]+" "+r[1]] = true
	}
	for _, pair := range strings.Split("sdof mks,sdof period,free_response -,harmonic_response -,resonance_peak -,step_response -,rectangular_pulse_response -,ramp_step_response -,newmark average,newmark linear,central_difference -,piecewise_exact -,piecewise_peak -,response_spectrum -,rayleigh_coefficients -,rayleigh_ratio -,zeta_from_decay -,zeta_from_half_power -,modes -,participation -,srss -,cqc_correlation -,cqc -", ",") {
		if !pairs[pair] {
			panic("no rows of " + pair)
		}
	}
	return cases
}

func checkReplayCase[T Float](c *replayCase[T]) {
	r := c.fields
	index := number(r[5])
	if index < 0 || index != math.Trunc(index) || index >= float64(int(^uint(0)>>1)) || math.IsNaN(index) {
		panic("bad fixture index")
	}
	if r[4] != "-" && len(c.rec) == 0 {
		panic("no record " + r[4])
	}
	o, scale, k := number(r[7]), number(r[8]), number(r[9])
	_ = number(r[10])
	if r[6] == "-" {
		if !(k >= 16 && scale > 0 && isFinite(o)) {
			panic("bad fixture bound")
		}
	} else if !math.IsNaN(o) || !math.IsNaN(k) || r[10] != "-" {
		panic("bad fixture error row")
	}
	_ = c.arg(0)
	_ = c.args(1)
	_ = c.record(c.count(0))
	_ = c.short()
}

func errorMatches(want string, e error) bool {
	if strings.HasPrefix(want, "InvalidInput:") {
		var v *InvalidInputError
		return errors.As(e, &v) && v.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	sentinel, ok := map[string]error{"Unstable": ErrUnstable, "NotPositiveDefinite": ErrNotPositiveDefinite, "NotConverged": ErrNotConverged}[want]
	return ok && errors.Is(e, sentinel)
}

// replay preserves O: |y-o| <= k*eps*scale and X: |y-x| <= bound+|x-o|.
// Closures return whole vectors; one diagnostic collects every failed row/check.
func replay[T Float](t replayReporter, function, method string, f func(*replayCase[T]) ([]T, error)) replayReport {
	t.Helper()
	var report replayReport
	var failures []string
	eps := float64(epsilon[T]())
	for _, c := range readReplay[T]() {
		r := c.fields
		if r[0] != function || r[1] != method {
			continue
		}
		report.rows++
		fail := func(message string) {
			failures = append(failures, strings.Join(r[:3], " ")+" record="+r[4]+" index="+r[5]+": "+message)
		}
		values, e := f(&c)
		if r[6] != "-" {
			report.errorRows++
			if !errorMatches(r[6], e) {
				fail(fmt.Sprintf("want %s, got %v", r[6], e))
			}
			continue
		}
		index := int(number(r[5]))
		if e != nil || index >= len(values) {
			fail(fmt.Sprintf("missing value or error %v", e))
			continue
		}
		y, o, scale, k := float64(values[index]), number(r[7]), number(r[8]), number(r[9])
		bound := k * eps * scale
		delta := math.Abs(y - o)
		report.worst = math.Max(report.worst, delta/(eps*scale))
		if delta > bound || math.IsNaN(y) {
			fail(fmt.Sprintf("route O got %g oracle %g error %g bound %g", y, o, delta, bound))
		}
		if r[10] != "-" {
			report.xRows++
			x := number(r[10])
			if math.Abs(y-x) > bound+math.Abs(x-o) {
				fail(fmt.Sprintf("route X got %g x %g", y, x))
			}
		}
	}
	if report.rows == 0 {
		failures = append(failures, "no rows of "+function+" "+method)
	}
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return report
}

func freeCase[T Float](f func(*Sdof[T], T, T, T) ([3]T, error)) func(*replayCase[T]) ([]T, error) {
	return func(c *replayCase[T]) ([]T, error) {
		s, e := NewSdof(c.arg(0), c.arg(1))
		if e != nil {
			return nil, e
		}
		out, e := f(s, c.arg(2), c.arg(3), c.arg(4))
		return out[:], e
	}
}

func centralCase[T Float](f func(*Sdof[T], T, []T, [2]T, [][3]T) error) func(*replayCase[T]) ([]T, error) {
	return func(c *replayCase[T]) ([]T, error) {
		s, e := NewSdof(c.arg(0), c.arg(1))
		if e != nil {
			return nil, e
		}
		n := c.count(5)
		rows := n
		if c.short() && rows > 0 {
			rows--
		}
		out := make([][3]T, rows)
		e = f(s, c.arg(2), c.record(n), [2]T{c.arg(3), c.arg(4)}, out)
		flat := make([]T, 0, 3*rows)
		for _, row := range out {
			flat = append(flat, row[:]...)
		}
		return flat, e
	}
}
