package dynamics

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-dynamics-rust/go/internal/fixture"
)

func piecewisePeakCase[T Float](c *replayCase[T]) ([]T, error) {
	s, e := NewSdof(c.arg(0), c.arg(1))
	if e != nil {
		return nil, e
	}
	v, e := PiecewisePeak(s, c.arg(2), c.record(c.count(3)))
	return []T{v}, e
}

func TestPiecewiseExactReplay(t *testing.T) {
	for _, r := range []replayReport{replay[float64](t.Errorf, "piecewise_exact", "-", PiecewiseExact[float64]), replay[float32](t.Errorf, "piecewise_exact", "-", PiecewiseExact[float32])} {
		t.Logf("exact: %+v", r)
		require(t, r.rows == 165 && r.errorRows == 3, r)
	}
}

func TestPiecewisePeakReplay(t *testing.T) {
	for _, r := range []replayReport{replay[float64](t.Errorf, "piecewise_peak", "-", piecewisePeakCase[float64]), replay[float32](t.Errorf, "piecewise_peak", "-", piecewisePeakCase[float32])} {
		t.Logf("peak: %+v", r)
		require(t, r.rows == 6 && r.errorRows == 1, r)
	}
}

func piecewiseRecords[T Float]() map[string][]T {
	records := map[string][]T{}
	for _, row := range must(fixture.Read("../tests/fixtures/records.tsv")).Rows {
		records[row[0]] = convert[T](must(fixture.Floats(row[1], ",")))
	}
	return records
}

func energyCase[T Float](r []string, records map[string][]T) ([]T, error) {
	a := convert[T](must(fixture.Floats(r[2], ",")))
	nIndex := selectValue(3, 2, r[0] == "energy_history")
	n := int(a[nIndex])
	ag := append([]T{}, records[r[3]][:n]...)
	if r[1] == "nan_ag" {
		ag[1] = T(math.NaN())
	}
	short := selectValue(1, 0, r[1] == "short_out")
	if r[0] == "energy_history" {
		s, e := NewSdof(a[0], a[1])
		if e != nil {
			return nil, e
		}
		out := make([][4]T, max(0, n-short))
		e = EnergyHistory(s, a[2], ag, out)
		flat := make([]T, 0, 4*len(out))
		for _, row := range out {
			flat = append(flat, row[:]...)
		}
		return flat, e
	}
	out := make([][2]T, max(0, len(a)-3-short))
	e := InputEnergySpectrum(ag, a[1], a[0], a[3:], out)
	flat := make([]T, 0, 2*len(out))
	for _, row := range out {
		flat = append(flat, row[:]...)
	}
	return flat, e
}

func replayEnergy[T Float](t *testing.T) {
	t.Helper()
	records := piecewiseRecords[T]()
	require(t, len(records) == 4, len(records))
	name := selectValue("energy_f32.tsv", "energy.tsv", is32[T]())
	table := must(fixture.Read("../tests/data/" + name))
	require(t, strings.Join(table.Columns, ",") == "function,case,args,record,index,error,o,scale,k,x", table.Columns)
	report := replayReport{}
	for _, r := range table.Rows {
		report.rows++
		values, e := energyCase(r, records)
		if r[5] != "-" {
			report.errorRows++
			require(t, errorMatches(r[5], e), []any{r[:6], e})
			continue
		}
		require(t, e == nil, e)
		y, o := float64(values[int(number(r[4]))]), number(r[6])
		unit := float64(epsilon[T]()) * number(r[7])
		bound := number(r[8]) * unit
		report.worst = math.Max(report.worst, math.Abs(y-o)/unit)
		require(t, math.Abs(y-o) <= bound, []any{r[:6], y, o, bound})
		if r[9] != "-" {
			report.xRows++
			x := number(r[9])
			require(t, math.Abs(y-x) <= bound+math.Abs(x-o), []any{r[:6], y, x})
		}
	}
	require(t, report.rows == 157 && report.errorRows >= 20 && report.xRows >= 50, report)
	t.Logf("%s: %+v; records: %d", name, report, len(records))
}

func TestEnergyHistoryInputEnergySpectrumReplayAllRows(t *testing.T) {
	replayEnergy[float64](t)
	replayEnergy[float32](t)
}

func TestPiecewiseExactConstantLoadMatchesStepResponse(t *testing.T) {
	for _, c := range [][3]float64{{4, .05, 80}, {10, 1.5, 400}} {
		s := must(NewSdof(c[0], c[1]))
		p := make([]float64, int(c[2]))
		for i := range p {
			p[i] = c[0] * c[0]
		}
		out := make([][3]float64, len(p))
		require(t, PiecewiseExact(s, .01, p, [2]float64{}, out) == nil, "exact")
		previous, time := 0.0, 0.0
		for _, row := range out {
			free := must(FreeResponse(s, -1, 0, time))
			require(t, math.Abs(row[0]-(1+free[0])) < 1e-13, row)
			if c[1] > 1 {
				require(t, row[0]+1e-12 >= previous && row[0] <= 1+1e-12, row)
			}
			previous, time = row[0], time+.01
		}
		if c[1] > 1 {
			require(t, previous > .99, previous)
		}
	}
}

func peakNegation[T Float](t *testing.T) {
	t.Helper()
	for _, z := range []T{0, .05, 1.5} {
		s := must(NewSdof[T](6, z))
		for _, raw := range [][]float64{{0, .4, 1.2, -.3, .8, .1, -1.5, .2}, {1, -2, .5, .5, -.25, 3}, {0, .4, -1.5, .2}} {
			p := convert[T](raw)
			neg := make([]T, len(p))
			for i, x := range p {
				neg[i] = -x
			}
			a, b := must(PiecewisePeak(s, .02, p)), must(PiecewisePeak(s, .02, neg))
			require(t, math.Float64bits(float64(a)) == math.Float64bits(float64(b)), []T{a, b})
		}
	}
}

func TestPiecewisePeakNegatedLoadMatchesBitForBit(t *testing.T) {
	peakNegation[float64](t)
	peakNegation[float32](t)
}

func piecewiseErrors[T Float](t *testing.T) {
	t.Helper()
	s := must(NewSdof[T](2, .05))
	p := []T{1, 2, 3}
	for _, dt := range []T{0, -1, T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		namedError(t, PiecewiseExact(s, dt, p, [2]T{}, make([][3]T, 3)), "dt")
		_, e := PiecewisePeak(s, dt, p)
		namedError(t, e, "dt")
	}
	for _, bad := range [][]T{nil, {1, T(math.NaN()), 1}, {1, T(math.Inf(1))}, {1, T(math.Inf(-1))}} {
		namedError(t, PiecewiseExact(s, 1, bad, [2]T{T(math.NaN()), 0}, nil), "p")
		_, e := PiecewisePeak(s, 1, bad)
		namedError(t, e, "p")
	}
	for _, c := range []struct {
		dt   T
		p    []T
		init [2]T
		name string
	}{
		{0, nil, [2]T{T(math.NaN()), 0}, "dt"},
		{1, p, [2]T{T(math.NaN()), 0}, "u0"},
		{1, p, [2]T{0, T(math.Inf(1))}, "v0"},
		{1, p, [2]T{}, "out"},
	} {
		out := [][3]T{{7, 7, 7}, {7, 7, 7}}
		namedError(t, PiecewiseExact(s, c.dt, c.p, c.init, out), c.name)
		require(t, out[0] == [3]T{7, 7, 7} && out[1] == [3]T{7, 7, 7}, out)
	}
}

func TestPiecewiseExactInputErrorsNameDtPAndOut(t *testing.T) {
	piecewiseErrors[float64](t)
	piecewiseErrors[float32](t)
}

func TestPiecewiseExactOneSampleKeepsInitialState(t *testing.T) {
	s := must(NewSdof(3.0, .2))
	out := [][3]float64{{}, {9, 9, 9}}
	require(t, PiecewiseExact(s, .05, []float64{1.25}, [2]float64{.4, -.1}, out) == nil, "exact")
	require(t, out[0][0] == .4 && out[0][1] == -.1 && math.Abs(out[0][2]-(1.25-2*.6*-.1-9*.4)) < 1e-12, out)
	require(t, out[1] == [3]float64{9, 9, 9}, out)
	require(t, math.Float64bits(must(PiecewisePeak(s, .05, []float64{1.25}))) == 0, "peak")
}

func energyHistory(t *testing.T, zeta, dt float64, ag []float64) [][4]float64 {
	t.Helper()
	out := make([][4]float64, len(ag))
	require(t, EnergyHistory(must(NewSdof(12.0, zeta)), dt, ag, out) == nil, "history")
	return out
}

func TestEnergyHistoryUndampedHasNoDampingEnergyAndZeroFirstRow(t *testing.T) {
	rows := energyHistory(t, 0, .01, piecewiseRecords[float64]()["quake"])
	require(t, rows[0] == [4]float64{}, rows[0])
	nonzero := false
	for _, row := range rows {
		require(t, row[1] == 0, row)
		nonzero = nonzero || row[3] != 0
	}
	require(t, nonzero, "input energy")
}

func TestEnergyHistoryBalanceErrorShrinksFourTimes(t *testing.T) {
	errorAt := func(dt float64, n int) float64 {
		ag := make([]float64, n+1)
		for i := range ag {
			ag[i] = math.Sin(2 * math.Pi * 1.3 * dt * float64(i))
		}
		peak := 0.0
		for _, r := range energyHistory(t, .05, dt, ag) {
			peak = math.Max(peak, math.Abs(r[3]-(r[0]+r[1]+r[2])))
		}
		return peak
	}
	coarse, fine := errorAt(.01, 60), errorAt(.005, 120)
	require(t, coarse > 0 && fine > 0 && coarse/fine >= 3 && coarse/fine < 5.5, []float64{coarse, fine})
}

func TestEnergyHistoryInputEnergyFourTimesForDoubleRecord(t *testing.T) {
	ag := piecewiseRecords[float64]()["sine"]
	double := make([]float64, len(ag))
	for i, x := range ag {
		double[i] = 2 * x
	}
	a, b := energyHistory(t, .02, .01, ag), energyHistory(t, .02, .01, double)
	for i, x := range a {
		require(t, math.Abs(b[i][3]-4*x[3]) <= 1e-12*(1+math.Abs(x[3])), b[i])
	}
}

func TestEnergyHistoryVelocityAndDisplacementMatchPiecewiseExact(t *testing.T) {
	ag := piecewiseRecords[float64]()["quake"]
	p := make([]float64, len(ag))
	for i, x := range ag {
		p[i] = -x
	}
	out := make([][3]float64, len(p))
	require(t, PiecewiseExact(must(NewSdof(12.0, .05)), .01, p, [2]float64{}, out) == nil, "exact")
	for i, r := range energyHistory(t, .05, .01, ag) {
		require(t, r[0] == out[i][1]*out[i][1]/2 && r[2] == 144*out[i][0]*out[i][0]/2, r)
	}
}

func TestInputEnergySpectrumPeakIsHistoryPeakAndVelocityFollows(t *testing.T) {
	ag := piecewiseRecords[float64]()["quake"]
	out := [][2]float64{{}, {9, 9}}
	require(t, InputEnergySpectrum(ag, .01, .05, []float64{.5}, out) == nil, "spectrum")
	rows := make([][4]float64, len(ag)+1)
	rows[len(ag)] = [4]float64{9, 9, 9, 9}
	require(t, EnergyHistory(must(SdofFromPeriod(.5, .05)), .01, ag, rows) == nil, "history")
	peak := 0.0
	for _, r := range rows[:len(ag)] {
		peak = math.Max(peak, r[3])
	}
	require(t, out[0] == [2]float64{peak, math.Sqrt(2 * peak)}, out)
	require(t, out[1] == [2]float64{9, 9} && rows[len(ag)] == [4]float64{9, 9, 9, 9}, "tail")
}

func TestEnergyHistoryInputEnergySpectrumOutUnchangedOnError(t *testing.T) {
	s := must(NewSdof(12.0, .05))
	out := [][4]float64{{7, 7, 7, 7}}
	namedError(t, EnergyHistory(s, 0, []float64{1}, out), "dt")
	require(t, out[0] == [4]float64{7, 7, 7, 7}, out)
	spec := [][2]float64{{7, 7}}
	namedError(t, InputEnergySpectrum([]float64{1}, .01, -1, []float64{.5}, spec), "zeta")
	require(t, spec[0] == [2]float64{7, 7}, spec)
}

func energyValidation[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, c := range []struct {
		ag       []T
		dt, zeta T
		periods  []T
		name     string
	}{
		{nil, 0, -1, nil, "ag"},
		{[]T{0, nan}, 0, -1, nil, "ag"},
		{[]T{inf}, 0, -1, nil, "ag"},
		{[]T{0}, 0, -1, nil, "dt"},
		{[]T{0}, 1, nan, nil, "zeta"},
		{[]T{0}, 1, 0, nil, "periods"},
		{[]T{0}, 1, 0, []T{1, 0}, "periods"},
		{[]T{0}, 1, 0, []T{nan}, "periods"},
		{[]T{0}, 1, 0, []T{inf}, "periods"},
		{[]T{0}, 1, 0, []T{1, 2}, "out"},
	} {
		out := [][2]T{{7, 7}}
		namedError(t, InputEnergySpectrum(c.ag, c.dt, c.zeta, c.periods, out), c.name)
		require(t, out[0] == [2]T{7, 7}, out)
	}
	tiny := T(math.SmallestNonzeroFloat64)
	if is32[T]() {
		tiny = T(math.SmallestNonzeroFloat32)
	}
	out := [][2]T{{7, 7}, {7, 7}}
	namedError(t, InputEnergySpectrum([]T{0}, 1, 0, []T{1, tiny}, out), "omega")
	require(t, out[0] == [2]T{} && out[1] == [2]T{7, 7}, out)
	for _, c := range []struct {
		dt   T
		ag   []T
		name string
	}{
		{0, nil, "dt"}, {1, nil, "ag"}, {1, []T{nan}, "ag"}, {1, []T{inf}, "ag"}, {1, []T{0, 0}, "out"},
	} {
		rows := [][4]T{{7, 7, 7, 7}}
		namedError(t, EnergyHistory(must(NewSdof[T](2, 0)), c.dt, c.ag, rows), c.name)
		require(t, rows[0] == [4]T{7, 7, 7, 7}, rows)
	}
}

func TestEnergyHistoryInputEnergySpectrumValidationOrderAndFrequencyOverflow(t *testing.T) {
	energyValidation[float64](t)
	energyValidation[float32](t)
}
