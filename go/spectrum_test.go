package dynamics

import (
	"math"
	"regexp"
	"strings"
	"testing"

	"ricemath.com/dynamics/internal/fixture"
)

func spectrumCase[T Float](c *replayCase[T]) ([]T, error) {
	ag := c.record(c.count(2))
	out := make([][3]T, selectValue(0, 1, c.short()))
	e := ResponseSpectrum(ag, c.arg(0), c.arg(1), []T{c.arg(3)}, out)
	var flat []T
	for _, row := range out {
		flat = append(flat, row[:]...)
	}
	return flat, e
}

func TestResponseSpectrumRowsF64AndF32(t *testing.T) {
	for _, r := range []replayReport{replay[float64](t.Errorf, "response_spectrum", "-", spectrumCase[float64]), replay[float32](t.Errorf, "response_spectrum", "-", spectrumCase[float32])} {
		t.Logf("response_spectrum: %+v", r)
		require(t, r.rows == 53 && r.errorRows == 5, r)
	}
}

// ulp1 reports whether got is want or one of its neighbors.
func ulp1[T Float](got, want T) bool {
	if is32[T]() {
		w := float32(want)
		return got == want || got == T(math.Nextafter32(w, float32(math.Inf(1)))) || got == T(math.Nextafter32(w, float32(math.Inf(-1))))
	}
	return got == want || got == T(math.Nextafter(float64(want), math.Inf(1))) || got == T(math.Nextafter(float64(want), math.Inf(-1)))
}

func severalPeriods[T Float](t *testing.T) {
	ag, dt := piecewiseRecords[T]()["quake"], T(0.01)
	require(t, len(ag) == 600)
	periods := []T{0.02, 0.1, 0.3, 0.5, 1, 2, 5, 10}
	for _, zeta := range []T{0.02, 0.05} {
		together := make([][3]T, len(periods))
		require(t, ResponseSpectrum(ag, dt, zeta, periods, together) == nil)
		for i, p := range periods {
			one := make([][3]T, 1)
			require(t, ResponseSpectrum(ag, dt, zeta, []T{p}, one) == nil)
			require(t, one[0] == together[i], zeta, p)
			omega := fromF64[T](2*math.Pi) / p
			row := together[i]
			require(t, ulp1(row[1], omega*row[0]) && ulp1(row[2], omega*row[1]), row)
		}
	}
}

func TestSeveralPeriodsMatchOnePeriodCalls(t *testing.T) {
	severalPeriods[float64](t)
	severalPeriods[float32](t)
}

func TestShortPeriodPsaNearPeakGroundAcceleration(t *testing.T) {
	ag, pga := piecewiseRecords[float64]()["quake"], 0.0
	for _, v := range ag {
		pga = math.Max(pga, math.Abs(v))
	}
	out := make([][3]float64, 1)
	require(t, ResponseSpectrum(ag, 0.01, 0.05, []float64{0.001}, out) == nil)
	require(t, math.Abs(out[0][2]-pga)/pga <= 0.02, out, pga)
}

func spectrumInputErrors[T Float](t *testing.T) {
	dt, zeta, ag, periods := T(0.01), T(0.05), []T{0, 1, -1}, []T{1, 2}
	nan, inf := T(math.NaN()), T(math.Inf(1))
	out := make([][3]T, 2)
	check := func(name string, e error) { t.Helper(); namedError(t, e, name) }
	check("ag", ResponseSpectrum(nil, dt, zeta, periods, out))
	check("ag", ResponseSpectrum([]T{1, nan}, dt, zeta, periods, out))
	check("ag", ResponseSpectrum([]T{inf, 1}, dt, zeta, periods, out))
	check("ag", ResponseSpectrum[T](nil, 0, -1, nil, nil))
	for _, b := range []T{0, -1, nan, inf, -inf} {
		check("dt", ResponseSpectrum(ag, b, zeta, periods, out))
		check("periods", ResponseSpectrum(ag, dt, zeta, []T{b}, out))
	}
	check("dt", ResponseSpectrum(ag, nan, -1, []T{0}, nil))
	for _, b := range []T{-1, nan, inf, -inf} {
		check("zeta", ResponseSpectrum(ag, dt, b, periods, out))
	}
	check("zeta", ResponseSpectrum(ag, dt, -1, []T{0}, out))
	check("periods", ResponseSpectrum(ag, dt, zeta, nil, out))
	check("periods", ResponseSpectrum(ag, dt, zeta, []T{1, nan}, out))
	check("periods", ResponseSpectrum(ag, dt, zeta, []T{0}, nil))
	check("out", ResponseSpectrum(ag, dt, zeta, periods, out[:1]))
	check("out", ResponseSpectrum(ag, dt, zeta, periods, nil))
}

func TestInputErrorsNameAgDtZetaPeriodsAndOut(t *testing.T) {
	spectrumInputErrors[float64](t)
	spectrumInputErrors[float32](t)
}

func TestRestRecordsAndSpareRow(t *testing.T) {
	out := [][3]float64{{1, 1, 1}, {1, 1, 1}}
	require(t, ResponseSpectrum([]float64{3.5}, 0.02, 0, []float64{0.5}, out) == nil)
	require(t, out[0] == [3]float64{} && out[1] == [3]float64{1, 1, 1}, out)
	zeros := [][3]float64{{1, 1, 1}}
	require(t, ResponseSpectrum([]float64{0, 0, 0}, 0.01, 0.2, []float64{2}, zeros) == nil && zeros[0] == [3]float64{})
}

func TestNegatedRecordMatchesBitForBit(t *testing.T) {
	ag := []float64{0, 0.4, -1.2, 0.8, -0.3, 0.2}
	neg := make([]float64, len(ag))
	for i, v := range ag {
		neg[i] = -v
	}
	left, right := make([][3]float64, 2), make([][3]float64, 2)
	periods := []float64{0.2, 1.5}
	require(t, ResponseSpectrum(ag, 0.01, 0.05, periods, left) == nil && ResponseSpectrum(neg, 0.01, 0.05, periods, right) == nil)
	require(t, [2][3]float64(left) == [2][3]float64(right), left, right)
}

func TestSpectrumTotalFixtureAndUndampedAcceleration(t *testing.T) {
	spectrumTotalReplay[float64](t)
	spectrumTotalReplay[float32](t)
	ag := []float64{0, 0.5, -0.25, 0.75, 0}
	pseudo, total := make([][3]float64, 1), make([][2]float64, 1)
	require(t, ResponseSpectrum(ag, 0.01, 0, []float64{0.5}, pseudo) == nil)
	require(t, ResponseSpectrumTotal(ag, 0.01, 0, []float64{0.5}, make([][3]float64, 5), total) == nil)
	require(t, math.Abs(total[0][1]-pseudo[0][2]) < 1e-12, total, pseudo)
	namedError(t, ResponseSpectrumTotal(ag, 0.01, 0, []float64{0.5}, make([][3]float64, 4), total), "work")
	namedError(t, ResponseSpectrumTotal(ag, 0.01, 0, []float64{0.5}, make([][3]float64, 5), nil), "out")
}

func ductilityReplay[T Float](t *testing.T) {
	t.Helper()
	rows, errs, xs := 0, 0, 0
	for _, r := range dataRows[T](t, "ductility", "function,method,case,args,record,index,error,o,scale,k,x") {
		a := convert[T](must(fixture.Floats(r[3], ",")))
		ag := a[5 : len(a)-1]
		sys, work := must(NewSdof(a[0], a[1])), make([][4]T, len(ag)+1)
		var got []T
		var e error
		switch r[0] {
		case "constant_ductility_spectrum":
			out := make([][3]T, 1)
			e = ConstantDuctilitySpectrum(ag, a[4], a[1], a[2], a[3], []T{a[0]}, work, out)
			got = out[0][:]
		case "ductility_demand":
			got = make([]T, 1)
			got[0], e = DuctilityDemand(sys, a[len(a)-1], a[3], a[4], ag, work)
		default:
			got = make([]T, 1)
			got[0], e = YieldStrengthForDuctility(sys, a[2], a[3], a[4], ag, work)
		}
		rows++
		if r[6] != "-" {
			errs++
			require(t, errorMatches(r[6], e), r, e)
			continue
		}
		require(t, e == nil && work[len(ag)] == [4]T{}, r, e)
		scale, k := number(r[8]), number(r[9])
		require(t, k >= 16 && scale > 0 && withinBound(got[int(number(r[5]))], number(r[7]), scale, k), r, got)
		if r[0] == "constant_ductility_spectrum" {
			require(t, got[2] >= 1 && (a[2] != 1 || got[2] == 1), r, got)
		}
		if r[10] != "-" {
			mu := float64(must(DuctilityDemand(sys, got[0], a[3], a[4], ag, work)))
			require(t, math.Abs(mu-float64(a[2])) < 0.001 && math.Abs(mu-number(r[10])) <= 0.1*float64(a[2]), r, mu)
			xs++
		}
	}
	t.Logf("ductility: %d rows, %d error rows, %d X rows", rows, errs, xs)
	require(t, rows == 428 && errs >= 8 && xs >= 70, rows, errs, xs)
}

func TestDuctilityOracleRows(t *testing.T) { ductilityReplay[float64](t); ductilityReplay[float32](t) }

func TestDuctilityErrorsAndBuffers(t *testing.T) {
	sys := must(NewSdof(3.0, 0.05))
	filled := func() [][4]float64 {
		return [][4]float64{{123, 123, 123, 123}, {123, 123, 123, 123}, {123, 123, 123, 123}}
	}
	work := filled()
	for _, v := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		_, e := YieldStrengthForDuctility(sys, v, 0, 0.01, []float64{1}, work)
		namedError(t, e, "mu")
		_, e = DuctilityDemand(sys, v, 0, 0.01, []float64{1}, work)
		namedError(t, e, "yield_force")
		require(t, work[0] == filled()[0] && work[2] == filled()[2], work)
	}
	namedError(t, ConstantDuctilitySpectrum([]float64{0, 1}, 0.01, 0.05, 2, 0, []float64{1}, work, nil), "out")
	for _, c := range []struct{ ag, mu float64 }{{0, 1}, {1, 1000}} {
		_, e := YieldStrengthForDuctility(sys, c.mu, 1, 0.01, []float64{c.ag, c.ag, c.ag}, work)
		require(t, e != nil && errorMatches("NotConverged", e), c, e)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ported := map[string]any{
		"central_difference": CentralDifference[float64], "rayleigh_coefficients": RayleighCoefficients[float64],
		"rayleigh_ratio": RayleighRatio[float64], "zeta_from_decay": ZetaFromDecay[float64],
		"zeta_from_half_power": ZetaFromHalfPower[float64], "rayleigh_damping_matrix": RayleighDampingMatrix[float64],
		"modal_damping_matrix": ModalDampingMatrix[float64], "modal_damping_ratios": ModalDampingRatios[float64],
		"free_response": FreeResponse[float64], "harmonic_response": HarmonicResponse[float64],
		"resonance_peak": ResonancePeak[float64], "participation": Participation[float64], "srss": Srss[float64],
		"cqc_correlation": CqcCorrelation[float64], "cqc": Cqc[float64], "modal_time_history": ModalTimeHistory[float64],
		"modal_force_frf": ModalForceFrf[float64], "modal_ground_frf": ModalGroundFrf[float64],
		"modes_work_len": ModesWorkLen, "modes": Modes[float64], "newmark": Newmark[float64],
		"newmark_bilinear": NewmarkBilinear[float64], "newmark_mdof_work_len": NewmarkMdofWorkLen,
		"newmark_mdof": NewmarkMdof[float64], "piecewise_exact": PiecewiseExact[float64],
		"piecewise_peak": PiecewisePeak[float64], "energy_history": EnergyHistory[float64],
		"input_energy_spectrum": InputEnergySpectrum[float64], "step_response": StepResponse[float64],
		"rectangular_pulse_response": RectangularPulseResponse[float64], "ramp_step_response": RampStepResponse[float64],
		"half_sine_pulse_response": HalfSinePulseResponse[float64], "triangular_pulse_response": TriangularPulseResponse[float64],
		"response_spectrum": ResponseSpectrum[float64], "response_spectrum_total": ResponseSpectrumTotal[float64],
		"ductility_demand": DuctilityDemand[float64], "yield_strength_for_ductility": YieldStrengthForDuctility[float64],
		"constant_ductility_spectrum": ConstantDuctilitySpectrum[float64],
	}
	pub := regexp.MustCompile(`(?m)^pub (?:const )?fn (\w+)`)
	found := map[string]bool{}
	for _, source := range [][]byte{
		repoFile(t, "src/central.rs"), repoFile(t, "src/damping.rs"),
		repoFile(t, "src/free.rs"), repoFile(t, "src/harmonic.rs"),
		repoFile(t, "src/modal.rs"), repoFile(t, "src/modes.rs"),
		repoFile(t, "src/newmark.rs"), repoFile(t, "src/piecewise.rs"),
		repoFile(t, "src/pulse.rs"), repoFile(t, "src/spectrum.rs"),
	} {
		text := string(source)
		text, _, _ = strings.Cut(text, "#[cfg(test)]")
		for _, m := range pub.FindAllStringSubmatch(text, -1) {
			if strings.HasSuffix(m[1], "_u") || strings.HasSuffix(m[1], "_propagate") {
				continue // uncertain forms: the Go row comes later
			}
			found[m[1]] = true
			_, ok := ported[m[1]]
			require(t, ok, "no Go function for Rust "+m[1])
		}
	}
	require(t, len(found) == len(ported), len(found), len(ported))
	t.Logf("%d public Rust functions, each with a Go function", len(found))
}

// Given total-spectrum rows, evaluate both precisions against the O and X route bounds.
func spectrumTotalReplay[T Float](t *testing.T) {
	t.Helper()
	rows := dataRows[T](t, "spectrum_total", "function,method,case,args,record,index,error,o,scale,k,x")
	require(t, len(rows) > 0)
	records := piecewiseRecords[T]()
	for _, row := range rows {
		a := convert[T](must(fixture.Floats(row[3], ",")))
		ag := records[row[4]]
		out := make([][2]T, 1)
		require(t, ResponseSpectrumTotal(ag, a[0], a[1], []T{a[2]}, make([][3]T, len(ag)), out) == nil)
		got := out[0][int(number(row[5]))]
		require(t, withinBound(got, number(row[7]), number(row[8]), number(row[9])), row, out)
		if row[10] != "-" {
			bound := number(row[9]) * float64(epsilon[T]()) * number(row[8])
			require(t, math.Abs(float64(got)-number(row[10])) <= bound+math.Abs(number(row[10])-number(row[7])), row, out)
		}
	}
}
