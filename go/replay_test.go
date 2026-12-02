package dynamics

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

type replayCase[T Float] struct {
	function, method, label, recordName, want string
	values, rec                               []T
	raw                                       []float64
	index                                     int
	o, scale, k, x                            float64
	hasX                                      bool
}

func (c *replayCase[T]) arg(i int) T {
	if i >= len(c.values) {
		return T(math.NaN())
	}
	return c.values[i]
}

func (c *replayCase[T]) args(from int) []T {
	if from >= len(c.values) {
		return nil
	}
	return c.values[from:]
}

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

func (c *replayCase[T]) record(n int) []T {
	if n > len(c.rec) {
		n = len(c.rec)
	}
	return append([]T(nil), c.rec[:n]...)
}
func (c *replayCase[T]) short() bool { return c.label == "short_out" || c.label == "short_work" }

type replayReport struct {
	rows, errorRows, xRows int
	worst                  float64
}
type replayReporter interface {
	Helper()
	Errorf(string, ...any)
	Fatalf(string, ...any)
}
type replaySink struct{ messages []string }

func (*replaySink) Helper() {}
func (s *replaySink) Errorf(f string, a ...any) {
	s.messages = append(s.messages, fmt.Sprintf(f, a...))
}
func (s *replaySink) Fatalf(f string, a ...any) { panic(fmt.Sprintf(f, a...)) }
func numbers[T Float](t replayReporter, text string) ([]T, []float64) {
	if text == "" {
		return nil, nil
	}
	raw, e := fixture.Floats(text, ",")
	if e != nil {
		t.Fatalf("numbers: %v", e)
	}
	values := make([]T, len(raw))
	for i, v := range raw {
		values[i] = T(v)
	}
	return values, raw
}

func number(t replayReporter, text string) float64 {
	v, ok, e := fixture.Float(text)
	if e != nil {
		t.Fatalf("number: %v", e)
	}
	if !ok {
		return math.NaN()
	}
	return v
}

func readReplay[T Float](t replayReporter) []replayCase[T] {
	t.Helper()
	records, e := fixture.Read("../tests/fixtures/records.tsv")
	if e != nil {
		t.Fatalf("records: %v", e)
	}
	recs := make(map[string][]T, len(records.Rows))
	for _, r := range records.Rows {
		recs[r[0]], _ = numbers[T](t, r[1])
	}
	name := "cases.tsv"
	if is32[T]() {
		name = "cases_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + name)
	if e != nil {
		t.Fatalf("fixtures: %v", e)
	}
	if strings.Join(table.Columns, ",") != "function,method,case,args,record,index,error,o,scale,k,x" {
		t.Fatalf("bad columns: %v", table.Columns)
	}
	cases := make([]replayCase[T], 0, len(table.Rows))
	pairs := make(map[string]bool)
	for _, r := range table.Rows {
		c := replayCase[T]{function: r[0], method: r[1], label: r[2], recordName: r[4], want: r[6], o: number(t, r[7]), scale: number(t, r[8]), k: number(t, r[9]), x: number(t, r[10]), hasX: r[10] != "-"}
		c.values, c.raw = numbers[T](t, r[3])
		index := number(t, r[5])
		if index < 0 || index != math.Trunc(index) || index >= float64(int(^uint(0)>>1)) || math.IsNaN(index) {
			t.Fatalf("bad index: %s", r[5])
		}
		c.index = int(index)
		c.rec = recs[c.recordName]
		checkReplayCase(t, &c, r)
		_ = c.arg(0)
		_ = c.args(1)
		_ = c.record(c.count(0))
		_ = c.short()
		pairs[c.function+" "+c.method] = true
		cases = append(cases, c)
	}
	for _, pair := range strings.Split("sdof mks,sdof period,free_response -,harmonic_response -,resonance_peak -,step_response -,rectangular_pulse_response -,ramp_step_response -,newmark average,newmark linear,central_difference -,piecewise_exact -,piecewise_peak -,response_spectrum -,rayleigh_coefficients -,rayleigh_ratio -,zeta_from_decay -,zeta_from_half_power -,modes -,participation -,srss -,cqc_correlation -,cqc -", ",") {
		if !pairs[pair] {
			t.Fatalf("no rows of %s", pair)
		}
	}
	return cases
}

func checkReplayCase[T Float](t replayReporter, c *replayCase[T], r []string) {
	if c.recordName != "-" && len(c.rec) == 0 {
		t.Fatalf("no record %s", c.recordName)
	}
	if c.want == "-" {
		if !(c.k >= 16 && c.scale > 0 && isFinite(c.o)) {
			t.Fatalf("bad bound: %v", r)
		}
	} else if !math.IsNaN(c.o) || !math.IsNaN(c.k) || c.hasX {
		t.Fatalf("bad error row: %v", r)
	}
}

func errorMatches(want string, e error) bool {
	if strings.HasPrefix(want, "InvalidInput:") {
		var v *InvalidInputError
		return errors.As(e, &v) && v.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	variants := map[string]error{"Unstable": ErrUnstable, "NotPositiveDefinite": ErrNotPositiveDefinite, "NotConverged": ErrNotConverged}
	sentinel, ok := variants[want]
	return ok && errors.Is(e, sentinel)
}

// replay preserves Rust's O: |y-o| <= k*eps*scale and X: |y-x| <= bound+|x-o|.
// Each closure returns the whole result vector. All failures form one diagnostic.
func replay[T Float](t replayReporter, function, method string, f func(*replayCase[T]) ([]T, error)) replayReport {
	t.Helper()
	var report replayReport
	var failures []string
	eps := float64(epsilon[T]())
	for _, c := range readReplay[T](t) {
		if c.function != function || c.method != method {
			continue
		}
		report.rows++
		at := fmt.Sprintf("%s %s %s record=%s index=%d", function, method, c.label, c.recordName, c.index)
		values, e := f(&c)
		if c.want != "-" {
			report.errorRows++
			if !errorMatches(c.want, e) {
				failures = append(failures, fmt.Sprintf("%s: want %s, got %v", at, c.want, e))
			}
			continue
		}
		if e != nil || c.index >= len(values) {
			failures = append(failures, fmt.Sprintf("%s: missing value or error %v", at, e))
			continue
		}
		y := float64(values[c.index])
		bound := c.k * eps * c.scale
		delta := math.Abs(y - c.o)
		report.worst = math.Max(report.worst, delta/(eps*c.scale))
		if delta > bound || math.IsNaN(y) {
			failures = append(failures, fmt.Sprintf("%s: route O got %g oracle %g error %g bound %g", at, y, c.o, delta, bound))
		}
		if c.hasX {
			report.xRows++
			if math.Abs(y-c.x) > bound+math.Abs(c.x-c.o) {
				failures = append(failures, fmt.Sprintf("%s: route X got %g x %g", at, y, c.x))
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

var _ replayReporter = (*testing.T)(nil)
