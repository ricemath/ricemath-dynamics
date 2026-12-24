package dynamics

import "math"

// seam is a place where the formula changes: q is the quantity that decides the
// branch (zero at the seam), thr the value of the time input there.
type seam struct {
	q    dual
	thr  float64
	name string
}

type evalFunc func(x []dual, sd sides) []dual

func stdOf(d dual, p prepared) float64 {
	g := d.g
	if g == nil {
		g = make([]float64, len(p.u))
	}
	return math.Sqrt(math.Max(variance(g, p.u, p.r), 0))
}

// shiftBox moves each input by 0, +2 u, -2 u or an alternating sign.
func shiftBox(x []dual, u []float64, pattern int) []dual {
	xs := make([]dual, len(x))
	copy(xs, x)
	for i := range xs {
		alt := 1.0
		if i%2 != 0 {
			alt = -1
		}
		sign := [5]float64{0, 1, -1, alt, -alt}[pattern]
		xs[i].v += sign * 2 * u[i]
	}
	return xs
}

func (s *seam) isNear(p prepared) bool {
	if s == nil {
		return false
	}
	sd := stdOf(s.q, p)
	return sd > 0 && math.Abs(s.q.v) <= 2*sd
}

// seamSteps gives the step of each output across the seams that are near.
func seamSteps(x []dual, tIdx int, seams [2]*seam, near [2]bool, eval evalFunc, k int) []float64 {
	steps := make([]float64, k)
	for n, s := range seams {
		if s == nil || !near[n] {
			continue
		}
		x2 := make([]dual, len(x))
		copy(x2, x)
		x2[tIdx].v = s.thr
		side := func(m int) sides { return selectValue(sides{a: m}, sides{b: m}, n == 0) }
		lo, hi := eval(x2, side(-1)), eval(x2, side(1))
		for i := range steps {
			steps[i] += math.Abs(lo[i].v - hi[i].v)
		}
	}
	return steps
}

// runSeams is the propagation of an output with seams: gradients by dual numbers
// and, near a seam, the corner and jump rules.
func runSeams[T Float](x []dual, plain []T, p prepared, tIdx int, seams [2]*seam, warn *Warning, eval evalFunc) (Propagated[T], error) {
	near2 := [2]bool{seams[0].isNear(p), seams[1].isNear(p)}
	auto := eval(x, sides{})
	k := len(plain)
	out := Propagated[T]{Outputs: make([]Uncertain[T], k), Gradients: make([][]T, k)}
	if !near2[0] && !near2[1] {
		for j := range plain {
			out.Outputs[j], out.Gradients[j] = field(plain[j], auto[j].g, p, warn)
		}
		return finishMany(out)
	}
	opt := func(n bool) [2]int { return selectValue([2]int{-1, 1}, [2]int{}, n) }
	a, b := opt(near2[0]), opt(near2[1])
	combos := [4]sides{{a[0], b[0]}, {a[0], b[1]}, {a[1], b[0]}, {a[1], b[1]}}
	steps := seamSteps(x, tIdx, seams, near2, eval, k)
	name := "t"
	for n, s := range seams {
		if s != nil && near2[n] {
			name = s.name
			break
		}
	}
	var all [20][]dual
	for i := range all {
		all[i] = eval(shiftBox(x, p.u, i%5), combos[i/5])
	}
	for j := range plain {
		out.Outputs[j], out.Gradients[j] = seamOutput(plain[j], auto[j], steps[j], j, all[:], p, first(warn, near(name)))
	}
	return finishMany(out)
}

// seamOutput applies the corner and jump rules to output j.
func seamOutput[T Float](plain T, auto dual, step float64, j int, all [][]dual, p prepared, warn *Warning) (out Uncertain[T], gradT []T) {
	best, big := dual{}, -1.0
	for _, combo := range all {
		if sd := stdOf(combo[j], p); sd > big {
			big, best = sd, combo[j]
		}
	}
	if step <= 1e-12*(1+math.Abs(auto.v)) {
		step = 0
	}
	if step > 0.01*big {
		return unavailable[T]("the output jumps across a seam within 2 std_dev of the nominal point"), make([]T, len(p.u))
	}
	scale := 1.0
	if big > 0 {
		scale = (big + step) / big
	}
	g := lin(scale, best.g, 0, nil)
	if g == nil {
		g = make([]float64, len(p.u))
	}
	return field(plain, g, p, warn)
}

func finishMany[T Float](out Propagated[T]) (Propagated[T], error) {
	for _, o := range out.Outputs {
		if o.Err == nil {
			return out, nil
		}
	}
	return Propagated[T]{}, &UnavailableError{"no output is available at this point"}
}
