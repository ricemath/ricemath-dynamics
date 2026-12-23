package dynamics

import "math"

// dual is a value with its gradient against the inputs of a call. A nil
// gradient is a constant (all zeros).
type dual struct {
	v float64
	g []float64
}

func lin(a float64, x []float64, b float64, y []float64) []float64 {
	n := max(len(x), len(y))
	if n == 0 {
		return nil
	}
	o := make([]float64, n)
	for i := range o {
		if i < len(x) {
			o[i] += a * x[i]
		}
		if i < len(y) {
			o[i] += b * y[i]
		}
	}
	return o
}

func cst(v float64) dual { return dual{v: v} }

func (a dual) unary(v, slope float64) dual { return dual{v, lin(slope, a.g, 0, nil)} }
func (a dual) add(o dual) dual             { return dual{a.v + o.v, lin(1, a.g, 1, o.g)} }
func (a dual) sub(o dual) dual             { return dual{a.v - o.v, lin(1, a.g, -1, o.g)} }
func (a dual) mul(o dual) dual             { return dual{a.v * o.v, lin(o.v, a.g, a.v, o.g)} }
func (a dual) neg() dual                   { return dual{-a.v, lin(-1, a.g, 0, nil)} }
func (a dual) exp() dual                   { e := math.Exp(a.v); return a.unary(e, e) }
func (a dual) sin() dual                   { return a.unary(math.Sin(a.v), math.Cos(a.v)) }
func (a dual) cos() dual                   { return a.unary(math.Cos(a.v), -math.Sin(a.v)) }
func (a dual) sqrt() dual                  { s := math.Sqrt(a.v); return a.unary(s, 0.5/s) }
func (a dual) abs() dual {
	if a.v < 0 {
		return a.neg()
	}
	return a
}

func (a dual) div(o dual) dual {
	v := a.v / o.v
	return dual{v, lin(1/o.v, a.g, -v/o.v, o.g)}
}

// atan2 is atan2(a, x) with a as the y argument.
func (a dual) atan2(x dual) dual {
	den := x.v*x.v + a.v*a.v
	return dual{math.Atan2(a.v, x.v), lin(x.v/den, a.g, -a.v/den, x.g)}
}

func dualInputs(vals []float64) []dual {
	out := make([]dual, len(vals))
	for i, v := range vals {
		g := make([]float64, len(vals))
		g[i] = 1
		out[i] = dual{v, g}
	}
	return out
}

// sides picks the side of the seams: -1 below, 1 above, 0 by the nominal value.
type sides struct{ a, b int }

func le(side int, x, y float64) bool {
	if side == 0 {
		return x <= y
	}
	return side < 0
}

var (
	cSeries = []float64{2, 12, 30, 56, 90, 132, 182}
	sSeries = []float64{6, 20, 42, 72, 110, 156, 210}
)

func seriesSum(y dual, coef []float64) dual {
	acc := cst(1)
	for i := len(coef) - 1; i >= 0; i-- {
		acc = cst(1).add(y.div(cst(coef[i])).mul(acc))
	}
	return acc
}

// freeD is free_response with gradients: [u, v, a]. side 0 chooses the series
// or the closed form by the nominal value, -1 the series, 1 the closed form.
func freeD(w, z, u0, v0, t dual, side int) [3]dual {
	s := z.mul(w)
	b2 := w.mul(w).mul(cst(1).sub(z).mul(cst(1).add(z)))
	var series bool
	switch {
	case side == 0:
		series = math.Abs(b2.v)*t.v*t.v < 0.0625
	case side < 0:
		series = true
	default:
		series = b2.v == 0
	}
	var ec, es dual
	switch {
	case series:
		e := s.mul(t).neg().exp()
		y := b2.mul(t).mul(t).neg()
		ec, es = e.mul(seriesSum(y, cSeries)), e.mul(t.mul(seriesSum(y, sSeries)))
	case b2.v > 0:
		b := b2.sqrt()
		e := s.mul(t).neg().exp()
		ec, es = e.mul(b.mul(t).cos()), e.mul(b.mul(t).sin().div(b))
	default:
		b := w.mul(z.sub(cst(1)).mul(z.add(cst(1))).sqrt())
		slow := w.mul(w).div(s.add(b))
		eslow := slow.mul(t).neg().exp()
		ef := s.add(b).mul(t).neg().exp()
		ec, es = eslow.add(ef).div(cst(2)), eslow.sub(ef).div(cst(2).mul(b))
	}
	u := ec.mul(u0).add(es.mul(v0.add(s.mul(u0))))
	v := ec.mul(v0).sub(es.mul(s.mul(v0).add(w.mul(w).mul(u0))))
	a := cst(2).mul(s).mul(v).neg().sub(w.mul(w).mul(u))
	return [3]dual{u, v, a}
}

func stepD(w, z, t dual) [2]dual {
	f := freeD(w, z, cst(-1), cst(0), t, 0)
	return [2]dual{cst(1).add(f[0]), f[1]}
}

func rectD(w, z, td, t dual, sd sides) [2]dual {
	if le(sd.a, t.v, td.v) {
		return stepD(w, z, t)
	}
	s1 := stepD(w, z, td)
	f := freeD(w, z, s1[0], s1[1], t.sub(td), 0)
	return [2]dual{f[0], f[1]}
}

func rampD(w, z, tr, t dual, a int) [2]dual {
	if le(a, t.v, tr.v) {
		f := freeD(w, z, cst(2).mul(z).div(w.mul(tr)), cst(1).div(tr).neg(), t, 0)
		return [2]dual{t.sub(cst(2).mul(z).div(w)).div(tr).add(f[0]), cst(1).div(tr).add(f[1])}
	}
	r1 := rampD(w, z, tr, tr, -1)
	f := freeD(w, z, r1[0].sub(cst(1)), r1[1], t.sub(tr), 0)
	return [2]dual{cst(1).add(f[0]), f[1]}
}

func halfSineForcedD(w, z, td, t dual) [2]dual {
	wd := cst(math.Pi).div(td)
	r := wd.div(w)
	d := cst(1).sub(r).mul(cst(1).add(r))
	q := cst(2).mul(z).mul(r)
	rd := cst(1).div(d.mul(d).add(q.mul(q)).sqrt())
	phase := q.atan2(d)
	f := freeD(w, z, rd.mul(phase.sin()), rd.mul(wd).mul(phase.cos()).neg(), t, 0)
	arg := wd.mul(t).sub(phase)
	return [2]dual{rd.mul(arg.sin()).add(f[0]), rd.mul(wd).mul(arg.cos()).add(f[1])}
}

func halfSineD(w, z, td, t dual, sd sides) [2]dual {
	below := le(sd.a, t.v, td.v)
	at := td
	if below {
		at = t
	}
	s1 := halfSineForcedD(w, z, td, at)
	if below {
		return s1
	}
	f := freeD(w, z, s1[0], s1[1], t.sub(td), 0)
	return [2]dual{f[0], f[1]}
}

func triangularD(w, z, td, t dual, sd sides) [2]dual {
	h := td.mul(cst(0.5))
	if le(sd.a, t.v, h.v) {
		return rampD(w, z, h, t, -1)
	}
	b := cst(1).div(h).neg()
	k := cst(2).mul(z).mul(b).div(w)
	r1 := rampD(w, z, h, h, -1)
	below := le(sd.b, t.v, td.v)
	end := td
	if below {
		end = t
	}
	s := end.sub(h)
	f := freeD(w, z, r1[0].sub(cst(1).sub(k)), r1[1].sub(b), s, 0)
	s2 := [2]dual{cst(1).add(b.mul(s)).sub(k).add(f[0]), b.add(f[1])}
	if below {
		return s2
	}
	g := freeD(w, z, s2[0], s2[1], t.sub(td), 0)
	return [2]dual{g[0], g[1]}
}
