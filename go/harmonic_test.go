package dynamics

import (
	"math"
	"testing"
)

func harmonicReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t.Errorf, "harmonic_response", "-", func(c *replayCase[T]) ([]T, error) { v, e := HarmonicResponse(c.arg(0), c.arg(1)); return v[:], e })
	t.Logf("HarmonicResponse: %+v", r)
	if r.rows != 279 || r.errorRows != 4 {
		t.Fatal(r)
	}
	r = replay[T](t.Errorf, "resonance_peak", "-", func(c *replayCase[T]) ([]T, error) { v, e := ResonancePeak(c.arg(0)); return v[:], e })
	t.Logf("ResonancePeak: %+v", r)
	if r.rows != 15 || r.errorRows != 1 {
		t.Fatal(r)
	}
}

func TestHarmonicResponseRows(t *testing.T) { harmonicReplay[float64](t); harmonicReplay[float32](t) }

func harmonicProperties[T Float](t *testing.T) {
	t.Helper()
	for _, z := range []T{0, 0.05, 0.3, 1, 2, 10, 50} {
		v := must(HarmonicResponse(z, T(0)))
		if v != [5]T{1, 0, 0, 0, 1} || math.Signbit(float64(v[1])) {
			t.Fatal(v)
		}
		v = must(HarmonicResponse(z, sqrt(T(2))))
		if abs(v[4]-1) > 64*epsilon[T]() {
			t.Fatal(v)
		}
	}
	v := must(HarmonicResponse(T(0.05), T(1e6)))
	if abs(v[3]-1) > fmax(T(1e-9), 8*epsilon[T]()) {
		t.Fatal(v)
	}
	peak := must(ResonancePeak(T(0.05)))
	at := must(HarmonicResponse(T(0.05), peak[0]))
	for _, r := range []T{peak[0] * 0.999, peak[0] * 1.001} {
		if at[0] <= must(HarmonicResponse(T(0.05), r))[0] {
			t.Fatal("peak")
		}
	}
	_, e := HarmonicResponse(T(0), T(1))
	namedError(t, e, "r")
	_, e = ResonancePeak(T(0))
	namedError(t, e, "zeta")
	if must(ResonancePeak(T(0.8))) != [2]T{0, 1} {
		t.Fatal("peak limit")
	}
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1)), -1} {
		_, e = HarmonicResponse(bad, bad)
		namedError(t, e, "zeta")
		_, e = HarmonicResponse(T(0), bad)
		namedError(t, e, "r")
		_, e = ResonancePeak(bad)
		namedError(t, e, "zeta")
	}
}

func TestHarmonicResponsePropertiesAndResonancePeak(t *testing.T) {
	harmonicProperties[float64](t)
	harmonicProperties[float32](t)
}
