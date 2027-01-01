package dynamics

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func closeTo(a, b, tol float64) bool {
	return math.Abs(a-b) <= tol*math.Max(math.Max(math.Abs(a), math.Abs(b)), 1e-12)
}

func nums(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, x := range parts {
		v, e := strconv.ParseFloat(x, 64)
		if e != nil {
			t.Fatal(e)
		}
		out = append(out, v)
	}
	return out
}

// exactOutputs gives the Propagate result of a reference function with exact inputs.
func exactOutputs(t *testing.T, name string, x []float64) Propagated[float64] {
	t.Helper()
	z := make([]float64, len(x))
	var p Propagated[float64]
	var e error
	switch name {
	case "rayleigh_coefficients":
		p, e = RayleighCoefficientsPropagate(x, z, nil)
	case "rayleigh_ratio":
		p, e = RayleighRatioPropagate(x, z, nil)
	case "zeta_from_decay_3":
		p, e = ZetaFromDecayPropagate(x, z, 3, nil)
	case "zeta_from_half_power":
		p, e = ZetaFromHalfPowerPropagate(x, z, nil)
	case "harmonic_response":
		p, e = HarmonicResponsePropagate(x, z, nil)
	case "resonance_peak":
		p, e = ResonancePeakPropagate(x, z, nil)
	case "cqc_correlation":
		p, e = CqcCorrelationPropagate(x, z, nil)
	case "sdof_new":
		p, e = NewSdofPropagate(x, z, nil)
	case "sdof_from_period":
		p, e = SdofFromPeriodPropagate(x, z, nil)
	case "sdof_from_mass_stiffness":
		p, e = SdofFromMassStiffnessPropagate(x, z, nil)
	case "sdof_period":
		p, e = SdofPeriodPropagate(x, z, nil)
	case "sdof_damped_omega":
		p, e = SdofDampedOmegaPropagate(x, z, nil)
	default:
		t.Fatalf("unknown function %s", name)
	}
	if e != nil {
		t.Fatal(e)
	}
	return p
}

func TestReferenceTableCopyIsEqual(t *testing.T) {
	a, e1 := os.ReadFile("testdata/uncertain_reference.tsv")
	b, e2 := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if e1 != nil || e2 != nil {
		t.Skip("the repository table is not here")
	}
	if !bytes.Equal(a, b) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func TestUncertainAgreesWithReferenceTable(t *testing.T) {
	data, e := os.ReadFile("testdata/uncertain_reference.tsv")
	if e != nil {
		t.Fatal(e)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		k, e := strconv.Atoi(f[1])
		if e != nil {
			t.Fatal(e)
		}
		value, e := strconv.ParseFloat(f[3], 64)
		if e != nil {
			t.Fatal(e)
		}
		grad := nums(t, f[4])
		p := exactOutputs(t, f[0], nums(t, f[2]))
		if !closeTo(p.Outputs[k].Value, value, 1e-9) {
			t.Errorf("%s: value %v want %v", line, p.Outputs[k].Value, value)
		}
		for i, g := range p.Gradients[k] {
			if !closeTo(g, grad[i], 1e-9) && !(math.Abs(g) < 1e-13 && math.Abs(grad[i]) < 1e-13) {
				t.Errorf("%s: gradient %d %v want %v", line, i, g, grad[i])
			}
		}
		rows++
	}
	if rows <= 40 {
		t.Fatalf("only %d rows", rows)
	}
}

func TestUncertainValueHasPlainBitsAndExactGivesZero(t *testing.T) {
	m := Exact[float64]
	z, e := RayleighRatioU(m(0.5), m(0.002), m(10))
	plain, pe := RayleighRatio(0.5, 0.002, 10)
	if pe != nil {
		t.Fatal(pe)
	}
	if e != nil || math.Float64bits(z.Value) != math.Float64bits(plain) || z.StdDev != 0 {
		t.Fatalf("%v %v", z, e)
	}
	q, e := CqcCorrelationU(Exact(float32(1.2)), Measured[float32]{0.05, 0.001})
	pq, pe := CqcCorrelation(float32(1.2), 0.05)
	if pe != nil {
		t.Fatal(pe)
	}
	if e != nil || math.Float32bits(q.Value) != math.Float32bits(pq) || q.StdDev <= 0 {
		t.Fatalf("%v %v", q, e)
	}
	h, e := HarmonicResponseU(m(0.05), m(0.5))
	hp, pe := HarmonicResponse(0.05, 0.5)
	if pe != nil {
		t.Fatal(pe)
	}
	if e != nil || math.Float64bits(h.Tr.Value) != math.Float64bits(hp[4]) || h.Phase.StdDev != 0 {
		t.Fatalf("%v %v", h, e)
	}
}

func TestUncertainVarianceWithCorrelation(t *testing.T) {
	v, s := []float64{0.5, 0.002, 10}, []float64{0.01, 0.0001, 0.2}
	g, ge := RayleighRatioPropagate(v, []float64{0, 0, 0}, nil)
	if ge != nil {
		t.Fatal(ge)
	}
	sum := 0.0
	for i := range s {
		sum += (g.Gradients[0][i] * s[i]) * (g.Gradients[0][i] * s[i])
	}
	indep, ie := RayleighRatioPropagate(v, s, nil)
	if ie != nil {
		t.Fatal(ie)
	}
	if !closeTo(float64(indep.Outputs[0].StdDev), math.Sqrt(sum), 1e-12) {
		t.Fatal("independent")
	}
	r := [][]float64{{1, 0.6, 0}, {0.6, 1, 0}, {0, 0, 1}}
	linked, le := RayleighRatioPropagate(v, s, r)
	if le != nil {
		t.Fatal(le)
	}
	want := sum + 2*0.6*g.Gradients[0][0]*g.Gradients[0][1]*s[0]*s[1]
	if !closeTo(linked.Outputs[0].StdDev, math.Sqrt(want), 1e-12) {
		t.Fatal("linked")
	}
}

func TestUncertainErrors(t *testing.T) {
	for _, s := range []float64{-1, math.NaN(), math.Inf(1)} {
		var bad *BadStdDevError
		if _, e := NewMeasured(1.0, s); !errors.As(e, &bad) || bad.Input != "" {
			t.Fatalf("%v", e)
		}
	}
	v := []float64{0.5, 0.002, 10}
	var bad *BadStdDevError
	_, e := RayleighRatioPropagate(v, []float64{0, -1, 0}, nil)
	if !errors.As(e, &bad) || bad.Input != "a1" || !strings.Contains(e.Error(), "`a1`") {
		t.Fatalf("%v", e)
	}
	for _, r := range [][][]float64{
		{{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}},
		{{2, 0, 0}, {0, 1, 0}, {0, 0, 1}},
		{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}},
	} {
		var bc *BadCorrelationError
		if _, e := RayleighRatioPropagate(v, []float64{0.1, 0.1, 0.1}, r); !errors.As(e, &bc) {
			t.Fatalf("%v", e)
		}
	}
	var plain *InvalidInputError
	if _, e := RayleighRatioPropagate([]float64{0.5, 0.002, -1}, []float64{0.1, 0.1, 0.1}, nil); !errors.As(e, &plain) {
		t.Fatalf("%v", e)
	}
}

func warnInput(u Uncertain[float64]) string {
	if u.Warning == nil {
		return ""
	}
	return u.Warning.Input
}

func TestUncertainNearLimitNamesTheInput(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	cases := []struct {
		got  func() (Uncertain[float64], error)
		want string
	}{
		{func() (Uncertain[float64], error) { return RayleighRatioU(m(0.5, 0), m(0.002, 0), m(1, 0.6)) }, "omega"},
		{func() (Uncertain[float64], error) { return RayleighRatioU(m(0.5, 0), m(0.002, 0), m(1, 0.4)) }, ""},
		{func() (Uncertain[float64], error) { return CqcCorrelationU(m(1, 0.6), m(0.05, 0)) }, "beta"},
		{func() (Uncertain[float64], error) { return CqcCorrelationU(m(1, 0), m(0.05, 0.03)) }, "zeta"},
		{func() (Uncertain[float64], error) { return ZetaFromDecayU(m(1, 0), m(0.98, 0.02), 1) }, "u_last"},
		{func() (Uncertain[float64], error) { return ZetaFromHalfPowerU(m(9, 0), m(9.5, 0.5)) }, "f2"},
	}
	for i, c := range cases {
		u, e := c.got()
		if e != nil || warnInput(u) != c.want {
			t.Errorf("case %d: %v %v", i, u, e)
		}
	}
	h, e := HarmonicResponseU(m(0.05, 0.03), m(0.5, 0))
	if e != nil || !strings.Contains(h.Rd.String(), "(warning: near_limit: zeta)") {
		t.Fatalf("%v %v", h.Rd, e)
	}
}

func TestUncertainPolesAreUnavailable(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	var un *UnavailableError
	if _, e := HarmonicResponseU(m(0.01, 0.01), m(1.01, 0.01)); !errors.As(e, &un) {
		t.Fatalf("%v", e)
	}
	if _, e := HarmonicResponseU(m(0.01, 0.01), m(1.5, 0.01)); e != nil {
		t.Fatal(e)
	}
	if _, e := RayleighCoefficientsU(m(6, 0.3), m(6.4, 0.3), m(0.05, 0), m(0.05, 0)); !errors.As(e, &un) {
		t.Fatalf("%v", e)
	}
	if _, e := RayleighCoefficientsU(m(6, 0), m(6.4, 0), m(0.05, 0.01), m(0.05, 0)); e != nil {
		t.Fatal(e)
	}
}

func TestUncertainResonancePeakSeam(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	seam := math.Sqrt(0.5)
	p, e := ResonancePeakU(m(seam-0.01, 0.01))
	if e != nil || warnInput(p.Amplification) != "zeta" || warnInput(p.Ratio) != "zeta" {
		t.Fatalf("%v %v", p, e)
	}
	p, e = ResonancePeakU(m(seam+0.01, 0.01))
	if e != nil || p.Ratio.Err == nil || !math.IsNaN(p.Ratio.Value) || p.Amplification.Warning == nil {
		t.Fatalf("%v %v", p, e)
	}
	p, e = ResonancePeakU(m(0.9, 0.01))
	if e != nil || p.Ratio.Value != 0 || p.Ratio.StdDev != 0 || p.Amplification.Value != 1 {
		t.Fatalf("%v %v", p, e)
	}
}

func TestStandardDeviationOverflowFallback(t *testing.T) {
	if got := standardDeviation([]float64{1e200, 1}, []float64{0, 1}, nil); got != 1 {
		t.Fatalf("zero deviation term: got %g, want 1", got)
	}
	corr := [][]float64{{1, -0.5}, {-0.5, 1}}
	if got := standardDeviation([]float64{1e200, 1e200}, []float64{1, 1}, corr); got != 1e200 {
		t.Fatalf("negative correlation: got %g, want 1e200", got)
	}
	if got := standardDeviation([]float64{3, 4}, []float64{2, 1}, nil); math.Abs(got-math.Sqrt(52)) > 1e-14 {
		t.Fatalf("ordinary case: got %g, want 10", got)
	}
}
