package dynamics

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

func modalReplay[T Float](t *testing.T) {
	t.Helper()
	cases := []struct {
		name       string
		rows, errs int
		f          func(*replayCase[T]) ([]T, error)
	}{
		{"participation", 24, 2, func(c *replayCase[T]) ([]T, error) {
			n, a := c.count(0), c.args(1)
			v, e := Participation(a[:n*n], n, a[n*n:n*n+n], a[n*n+n:])
			return v[:], e
		}},
		{"srss", 8, 2, func(c *replayCase[T]) ([]T, error) { v, e := Srss(c.args(0)); return []T{v}, e }},
		{"cqc_correlation", 20, 2, func(c *replayCase[T]) ([]T, error) { v, e := CqcCorrelation(c.arg(0), c.arg(1)); return []T{v}, e }},
		{"cqc", 7, 3, func(c *replayCase[T]) ([]T, error) {
			n, a := c.count(1), c.args(2)
			v, e := Cqc(a[:n], a[n:], c.arg(0))
			return []T{v}, e
		}},
	}
	for _, c := range cases {
		r := replay[T](t.Errorf, c.name, "-", c.f)
		t.Logf("%s: %+v", c.name, r)
		require(t, r.rows == c.rows && r.errorRows == c.errs, r)
	}
}

func TestParticipationSrssCqcCorrelationCqcReplayAllModalRows(t *testing.T) {
	modalReplay[float64](t)
	modalReplay[float32](t)
}

func modalFrfRow[T Float](f []string) ([]T, error) {
	a := convert[T](must(fixture.Floats(f[3], ",")))
	n := int(number(strings.Split(f[3], ",")[0]))
	m := max(n, 1)
	e, phi, g, force := a[3:3+m], a[3+m:3+m+m*m], a[3+m+m*m:3+2*m+m*m], a[3+2*m+m*m:]
	if f[2] == "short_e" {
		e = e[:0]
	}
	if f[2] == "short_phi" {
		phi = phi[:0]
	}
	if f[2] == "short_load" {
		force = force[:0]
	}
	out := make([][2]T, selectValue(0, n+1, f[2] == "short_out"))
	for i := range out {
		out[i] = [2]T{1, 1}
	}
	var err error
	if f[0] == "modal_force_frf" {
		err = ModalForceFrf(e, phi, n, a[1], force, a[2], out)
	} else {
		err = ModalGroundFrf(ModalBasis[T]{e, phi, n, g}, a[1], a[2], out)
	}
	if err != nil {
		for _, v := range out {
			demand(v == [2]T{1, 1}, "error changed output")
		}
		return nil, err
	}
	demand(out[n] == [2]T{1, 1}, "FRF output tail")
	flat := make([]T, 2*n)
	for i := 0; i < n; i++ {
		copy(flat[2*i:], out[i][:])
	}
	return flat, nil
}

func modalHistoryRow[T Float](f []string) ([]T, error) {
	raw := must(fixture.Floats(f[3], ","))
	a := convert[T](raw)
	n, dof, samples := int(raw[0]), int(raw[1]), int(raw[4])
	m := 1
	for m*(m+2) != len(a)-5 {
		m++
	}
	cut := func(name string, n int) int { return n - selectValue(1, 0, f[2] == "short_"+name) }
	e, phi, g := a[5:5+m], a[5+m:5+m+m*m], a[5+m+m*m:]
	b := ModalBasis[T]{e[:cut("omega2", m)], phi[:cut("phi", m*m)], n, g[:cut("gamma", m)]}
	var ag []T
	for _, r := range must(fixture.Read("../tests/fixtures/records.tsv")).Rows {
		if r[0] == f[4] {
			ag = convert[T](must(fixture.Floats(r[1], ",")))
		}
	}
	ag = ag[:samples]
	if f[2] == "nan_ag" {
		ag[1] = T(math.NaN())
	}
	work := make([][3]T, cut("work", max(samples, 1)))
	out := make([]T, cut("out", max(samples, 1)))
	err := ModalTimeHistory(b, a[2], ag, a[3], dof, work, out)
	return out, err
}

func modalDataReplay[T Float](t *testing.T, stem string, rows, errs int, run func([]string) ([]T, error)) {
	t.Helper()
	name := stem + selectValue("_f32.tsv", ".tsv", is32[T]())
	table := must(fixture.Read("../tests/data/" + name))
	report := replayReport{}
	for _, f := range table.Rows {
		report.rows++
		v, e := run(f)
		if f[6] != "-" {
			report.errorRows++
			require(t, errorMatches(f[6], e), f, e)
			continue
		}
		require(t, e == nil, f, e)
		y, o, scale, k := float64(v[int(number(f[5]))]), number(f[7]), number(f[8]), number(f[9])
		bound := k * float64(epsilon[T]()) * scale
		require(t, math.Abs(y-o) <= bound, f, y, o, bound)
		report.worst = math.Max(report.worst, math.Abs(y-o)/(float64(epsilon[T]())*scale))
		if f[10] != "-" {
			report.xRows++
			x := number(f[10])
			require(t, math.Abs(y-x) <= bound+math.Abs(x-o), f, y, x)
		}
	}
	t.Logf("%s: %+v", name, report)
	require(t, report.rows == rows && report.errorRows == errs, report)
}

func TestModalForceFrfModalGroundFrfOracleRows(t *testing.T) {
	modalDataReplay[float64](t, "modal_frf", 21, 12, modalFrfRow[float64])
	modalDataReplay[float32](t, "modal_frf", 21, 12, modalFrfRow[float32])
	modalFrfProperties[float64](t)
	modalFrfProperties[float32](t)
}

func TestModalBasisModalTimeHistoryOracleRows(t *testing.T) {
	modalDataReplay[float64](t, "modal_history", 137, 17, modalHistoryRow[float64])
	modalDataReplay[float32](t, "modal_history", 137, 17, modalHistoryRow[float32])
}

func modalFrfProperties[T Float](t *testing.T) {
	t.Helper()
	for _, z := range []T{0, 0.02, 0.5} {
		for _, w := range []T{0, 1, 1.999, 2, 3} {
			if z == 0 && w == 2 {
				continue
			}
			force, ground := make([][2]T, 2), make([][2]T, 2)
			b := ModalBasis[T]{[]T{4}, []T{1}, 1, []T{1}}
			require(t, ModalForceFrf(b.Omega2, b.Phi, 1, z, []T{1}, w, force) == nil, "force")
			require(t, ModalGroundFrf(b, z, w, ground) == nil, "ground")
			h := must(HarmonicResponse(z, w/2))
			re, im := force[0][0], force[0][1]
			tol := 32 * epsilon[T]()
			require(t, abs(4*hypot(re, im)-h[0]) <= tol*h[0], force, h)
			require(t, im <= 0 && abs(abs(atan2(im, re))-h[1]) <= tol, force, h)
			require(t, ground[0] == [2]T{-re, -im} && force[1] == [2]T{} && ground[1] == [2]T{}, force, ground)
			if w == 0 {
				require(t, im == 0, im)
			}
		}
	}
}

func TestParticipationEffectiveMassesSumToTotalMass(t *testing.T) {
	var a []float64
	for _, c := range readReplay[float64]() {
		if c.fields[0] == "modes" && c.fields[2] == "shear3" {
			a = c.raw
			break
		}
	}
	require(t, len(a) == 19, "shear3 fixture")
	k, m := a[1:10], a[10:19]
	var mat, v [3][3]float64
	for i := 0; i < 3; i++ {
		v[i][i] = 1
		for j := 0; j < 3; j++ {
			mat[i][j] = k[3*i+j] / math.Sqrt(m[4*i]*m[4*j])
		}
	}
	// Independent Jacobi rotations keep the mass sum check separate from Modes.
	for sweep := 0; sweep < 12; sweep++ {
		modalTestRotate(&mat, &v)
	}
	sum, total := 0.0, 0.0
	for j := 0; j < 3; j++ {
		phi := make([]float64, 3)
		for i := range phi {
			phi[i] = v[i][j] / math.Sqrt(m[4*i])
		}
		sum += must(Participation(m, 3, phi, []float64{1, 1, 1}))[1]
	}
	for _, x := range m {
		total += x
	}
	require(t, math.Abs(sum-total) < 1e-9*total, sum, total)
}

func modalTestRotate(a, v *[3][3]float64) {
	for p := 0; p < 3; p++ {
		for q := p + 1; q < 3; q++ {
			angle := 0.5 * math.Atan2(2*a[p][q], a[q][q]-a[p][p])
			s, c := math.Sincos(angle)
			for i := range a {
				x, y := a[i][p], a[i][q]
				a[i][p] = c*x - s*y
				a[i][q] = s*x + c*y
			}
			ap, aq := a[p], a[q]
			for j := 0; j < 3; j++ {
				a[p][j] = c*ap[j] - s*aq[j]
				a[q][j] = s*ap[j] + c*aq[j]
			}
			for i := range v {
				x, y := v[i][p], v[i][q]
				v[i][p] = c*x - s*y
				v[i][q] = s*x + c*y
			}
		}
	}
}

func TestCqcCorrelationIdentityAndReciprocity(t *testing.T) {
	for _, z := range []float64{0.02, 0.2} {
		require(t, math.Float64bits(must(CqcCorrelation(1.0, z))) == math.Float64bits(1), z)
		for _, b := range []float64{0.01, 0.5, 0.99, 2, 10} {
			require(t, math.Abs(must(CqcCorrelation(b, z))-must(CqcCorrelation(1/b, z))) < 1e-14, b, z)
		}
	}
}

func TestSrssCqcSeparatedModesAndScaledResponses(t *testing.T) {
	r := []float64{3, -4}
	root := must(Srss(r))
	require(t, math.Abs(must(Cqc(r, []float64{1, 10}, 0.02))-root) < 1e-3, root)
	require(t, isFinite(must(Srss([]float32{1e20, 1e20}))), "large SRSS")
	require(t, isFinite(must(Cqc([]float32{1e20, 1e20}, []float32{1, 2}, 0.05))), "large CQC")
	require(t, must(Srss([]float32{1e-25, 1e-25})) > 0, "tiny SRSS")
	require(t, math.Float64bits(must(Srss([]float64{0, 0}))) == 0, "zero SRSS")
	require(t, math.Float64bits(must(Cqc([]float64{0, 0}, []float64{1, 2}, 0.05))) == 0, "zero CQC")
	require(t, math.Float64bits(must(Cqc([]float64{1, -1}, []float64{2, 2}, 0.05))) == 0, "cancellation")
}

func TestParticipationSrssCqcInputErrorsAndValidationOrder(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, e := Srss([]float64{bad})
		namedError(t, e, "r")
		_, e = Cqc([]float64{bad}, []float64{0}, 0)
		namedError(t, e, "r")
		_, e = CqcCorrelation(bad, 0)
		namedError(t, e, "beta")
		_, e = CqcCorrelation(1, bad)
		namedError(t, e, "zeta")
		_, e = Cqc([]float64{0}, []float64{bad}, 0)
		namedError(t, e, "omega")
		_, e = Participation([]float64{bad}, 1, []float64{0}, []float64{0})
		namedError(t, e, "m")
		_, e = Participation([]float64{1}, 1, []float64{bad}, []float64{0})
		namedError(t, e, "phi")
		_, e = Participation([]float64{1}, 1, []float64{1}, []float64{bad})
		namedError(t, e, "iota")
	}
	for _, c := range []struct {
		n       int
		m, p, i []float64
		name    string
	}{
		{0, nil, nil, nil, "n"},
		{-1, nil, nil, nil, "n"},
		{int(^uint(0) >> 1), nil, nil, nil, "m"},
		{1, nil, nil, nil, "m"},
		{1, []float64{1}, nil, nil, "phi"},
		{1, []float64{1}, []float64{1}, nil, "iota"},
		{1, []float64{-1}, []float64{1}, []float64{1}, "phi"},
	} {
		_, e := Participation(c.m, c.n, c.p, c.i)
		namedError(t, e, c.name)
	}
	_, e := Srss[float64](nil)
	namedError(t, e, "r")
	for _, w := range [][]float64{nil, {1, 2}} {
		_, e = Cqc([]float64{0}, w, 0)
		namedError(t, e, "omega")
	}
	for _, bad := range []float64{0, -1} {
		_, e = CqcCorrelation(bad, 0)
		namedError(t, e, "beta")
		_, e = CqcCorrelation(1, bad)
		namedError(t, e, "zeta")
		_, e = Cqc([]float64{0}, []float64{bad}, 0)
		namedError(t, e, "omega")
		_, e = Cqc([]float64{0}, []float64{1}, bad)
		namedError(t, e, "zeta")
	}
}

func modalHistoryProperties[T Float](t *testing.T) {
	t.Helper()
	b := ModalBasis[T]{[]T{30, 210}, []T{0.6, 1, 1, -0.6}, 2, []T{1.2, 0.3}}
	ag := make([]T, 60)
	for i := range ag {
		ag[i] = T(math.Sin(float64(i) * 0.1))
	}
	work, out := make([][3]T, len(ag)+1), make([]T, len(ag)+1)
	work[len(ag)] = [3]T{7, 8, 9}
	out[len(ag)] = 11
	scaled := make([]T, len(ag))
	doubled := make([]T, len(ag))
	for i, v := range ag {
		doubled[i] = 2 * v
	}
	for dof := 0; dof < 2; dof++ {
		require(t, ModalTimeHistory(b, T(0.02), ag, T(0.01), dof, work, out) == nil, "history")
		require(t, ModalTimeHistory(b, T(0.02), doubled, T(0.01), dof, work, scaled) == nil, "scaled history")
		peak, sum := T(0), T(0)
		for i, y := range out[:len(ag)] {
			peak = fmax(peak, abs(y))
			require(t, abs(2*y-scaled[i]) <= 64*epsilon[T]()*abs(scaled[i]), y, scaled[i])
		}
		for j := 0; j < 2; j++ {
			sys := must(NewSdof(sqrt(b.Omega2[j]), T(0.02)))
			sum += abs(b.Phi[j*2+dof]*b.Gamma[j]) * must(PiecewisePeak(sys, T(0.01), ag))
		}
		require(t, peak > 0 && peak <= sum*(1+64*epsilon[T]()), peak, sum)
		require(t, out[len(ag)] == 11 && work[len(ag)] == [3]T{7, 8, 9}, "history tails")
	}
	b = ModalBasis[T]{[]T{30, T(math.NaN())}, []T{0.5, T(math.NaN())}, 1, []T{2.5, T(math.NaN())}}
	require(t, ModalTimeHistory(b, T(0.05), ag, T(0.01), 0, work, out) == nil, "one mode")
	sys := must(NewSdof(sqrt(T(30)), T(0.05)))
	require(t, PiecewiseExact(sys, T(0.01), ag, [2]T{}, work) == nil, "one oscillator")
	for i, y := range out[:len(ag)] {
		require(t, abs(y+T(1.25*work[i][0])) <= 8*epsilon[T]()*abs(y), y, work[i])
	}
}

func TestModalBasisModalTimeHistorySuperpositionAndTails(t *testing.T) {
	modalHistoryProperties[float64](t)
	modalHistoryProperties[float32](t)
}

func TestModalBasisModalTimeHistoryModalForceFrfValidationOrder(t *testing.T) {
	b := ModalBasis[float64]{[]float64{4}, []float64{1}, 1, []float64{1}}
	work, out := [][3]float64{{7, 8, 9}}, []float64{11}
	for _, c := range []struct {
		name string
		edit func(*ModalBasis[float64])
	}{
		{"n", func(b *ModalBasis[float64]) { b.N = 0 }},
		{"omega2", func(b *ModalBasis[float64]) { b.Omega2 = nil }},
		{"phi", func(b *ModalBasis[float64]) { b.Phi = nil }},
		{"gamma", func(b *ModalBasis[float64]) { b.Gamma = nil }},
	} {
		bad := b
		c.edit(&bad)
		namedError(t, ModalTimeHistory(bad, -1, nil, 0, 2, nil, nil), c.name)
	}
	namedError(t, ModalTimeHistory(b, -1, nil, 0, 2, nil, nil), "ag")
	namedError(t, ModalTimeHistory(b, -1, []float64{math.NaN()}, 0, 2, nil, nil), "work")
	namedError(t, ModalTimeHistory(b, -1, []float64{math.NaN()}, 0, 2, work, nil), "out")
	bad := b
	bad.Omega2 = []float64{0}
	namedError(t, ModalTimeHistory(bad, -1, []float64{math.NaN()}, 0, 2, work, out), "omega2")
	namedError(t, ModalTimeHistory(b, -1, []float64{math.NaN()}, 0, 2, work, out), "dof")
	namedError(t, ModalTimeHistory(b, -1, []float64{math.NaN()}, 0, 0, work, out), "zeta")
	namedError(t, ModalTimeHistory(b, 0, []float64{math.NaN()}, 0, 0, work, out), "ag")
	namedError(t, ModalTimeHistory(b, 0, []float64{0}, 0, 0, work, out), "dt")
	require(t, out[0] == 11 && work[0] == [3]float64{7, 8, 9}, "errors preserve history buffers")
	frf := [][2]float64{{13, 17}, {19, 23}}
	bad = b
	bad.N = int(^uint(0) >> 1)
	namedError(t, ModalForceFrf(bad.Omega2, bad.Phi, bad.N, -1, nil, -1, frf), "phi")
	namedError(t, ModalTimeHistory(bad, -1, nil, 0, 0, nil, nil), "omega2")
	namedError(t, ModalForceFrf(b.Omega2, b.Phi, 1, -1, nil, -1, frf), "force")
	namedError(t, ModalGroundFrf(b, 0, 2, frf), "w")
	require(t, frf[0] == [2]float64{13, 17} && frf[1] == [2]float64{19, 23}, "FRF error preserves buffer")
	b.Omega2 = append(b.Omega2, math.NaN())
	b.Phi = append(b.Phi, math.NaN())
	b.Gamma = append(b.Gamma, math.NaN())
	require(t, ModalForceFrf(b.Omega2, b.Phi, 1, 0, b.Gamma, 0, frf) == nil, "FRF finite prefixes")
	require(t, frf[0] == [2]float64{0.25, 0} && frf[1] == [2]float64{19, 23}, "FRF tail")
	p := must(Participation([]float64{2, math.NaN()}, 1, []float64{1, math.NaN()}, []float64{1, math.NaN()}))
	require(t, p == [2]float64{1, 2}, p)
}
